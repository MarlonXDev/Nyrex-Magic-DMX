use crate::model::Project;
use chrono::{Local, NaiveDateTime, TimeZone};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Auto,
    Saved,
    Before,
}

impl Kind {
    fn tag(self) -> &'static str {
        match self {
            Kind::Auto => "auto",
            Kind::Saved => "saved",
            Kind::Before => "before",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Kind::Auto => "ver.auto",
            Kind::Saved => "ver.saved",
            Kind::Before => "ver.before",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    pub file: PathBuf,
    pub time: i64,
    pub kind: Kind,
    pub fixtures: usize,
    pub functions: usize,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Marker {
    pub path: Option<String>,
    pub file: String,
    pub time: i64,
}

enum Job {
    Write { project: Arc<Project>, path: Option<PathBuf>, kind: Kind, mark: bool },
    Clean,
    Stop(Sender<()>),
}

pub struct Store {
    tx: Sender<Job>,
    pub done: Receiver<Result<PathBuf, String>>,
}

const STAMP: &str = "%Y-%m-%d_%H-%M-%S";

pub fn root() -> PathBuf {
    crate::settings::data_dir().join("versions")
}

fn marker_path() -> PathBuf {
    crate::settings::data_dir().join("unsaved.json")
}

pub fn folder(path: Option<&Path>) -> PathBuf {
    match path {
        None => root().join("unsaved"),
        Some(p) => {
            let name: String = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default()
                .chars()
                .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { '_' })
                .take(40)
                .collect();
            let hash = Sha256::digest(p.to_string_lossy().to_lowercase().as_bytes());
            root().join(format!("{}-{:02x}{:02x}{:02x}{:02x}", name.trim(), hash[0], hash[1], hash[2], hash[3]))
        }
    }
}

fn parse(file: &Path) -> Option<Version> {
    if file.extension()?.to_str()? != crate::model::FILE_EXT {
        return None;
    }
    let stem = file.file_stem()?.to_str()?;
    let time = Local.from_local_datetime(&NaiveDateTime::parse_from_str(stem.get(..19)?, STAMP).ok()?).earliest()?.timestamp();
    let mut kind = Kind::Auto;
    let (mut fixtures, mut functions) = (0, 0);
    for part in stem.get(20..)?.split('_') {
        match part {
            "auto" => kind = Kind::Auto,
            "saved" => kind = Kind::Saved,
            "before" => kind = Kind::Before,
            p if p.starts_with('f') => fixtures = p[1..].parse().unwrap_or(0),
            p if p.starts_with('n') => functions = p[1..].parse().unwrap_or(0),
            _ => {}
        }
    }
    let size = std::fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    Some(Version { file: file.to_path_buf(), time, kind, fixtures, functions, size })
}

pub fn list(dir: &Path) -> Vec<Version> {
    let mut v: Vec<Version> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| parse(&e.path())).collect();
    v.sort_by(|a, b| b.time.cmp(&a.time).then_with(|| b.file.cmp(&a.file)));
    v
}

pub fn keep(times: &[i64], now: i64) -> Vec<bool> {
    let mut last_hour = i64::MIN;
    let mut last_day = i64::MIN;
    times
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let age = now - t;
            let (hour, day) = (t.div_euclid(3600), t.div_euclid(86_400));
            let fresh_hour = hour != last_hour;
            let fresh_day = day != last_day;
            last_hour = hour;
            last_day = day;
            i < 30 || (age < 3 * 86_400 && fresh_hour) || (age < 60 * 86_400 && fresh_day)
        })
        .collect()
}

fn write(project: &Project, path: Option<&Path>, kind: Kind, mark: bool) -> Result<PathBuf, String> {
    let dir = folder(path);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = project.to_json()?;
    let now = Local::now();
    let file = dir.join(format!(
        "{}_{}_f{}_n{}.{}",
        now.format(STAMP),
        kind.tag(),
        project.fixtures.len(),
        project.functions.len(),
        crate::model::FILE_EXT
    ));
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &file).map_err(|e| e.to_string())?;
    if mark {
        let m =
            Marker { path: path.map(|p| p.to_string_lossy().to_string()), file: file.to_string_lossy().to_string(), time: now.timestamp() };
        if let Ok(t) = serde_json::to_string(&m) {
            let _ = std::fs::write(marker_path(), t);
        }
    }
    let all = list(&dir);
    let times: Vec<i64> = all.iter().map(|v| v.time).collect();
    for (v, k) in all.iter().zip(keep(&times, now.timestamp())) {
        if !k {
            let _ = std::fs::remove_file(&v.file);
        }
    }
    Ok(file)
}

pub fn take_marker() -> Option<Marker> {
    let text = std::fs::read_to_string(marker_path()).ok()?;
    let m: Marker = serde_json::from_str(&text).ok()?;
    Path::new(&m.file).exists().then_some(m)
}

pub fn clear_marker() {
    let _ = std::fs::remove_file(marker_path());
}

impl Store {
    pub fn start() -> Store {
        let (tx, rx) = channel::<Job>();
        let (dtx, done) = channel();
        let _ = std::thread::Builder::new().name("versions".into()).spawn(move || {
            for job in rx {
                match job {
                    Job::Write { project, path, kind, mark } => {
                        let r = write(&project, path.as_deref(), kind, mark);
                        let _ = dtx.send(r);
                        crate::perf::wake_soon(200);
                    }
                    Job::Clean => clear_marker(),
                    Job::Stop(ack) => {
                        let _ = ack.send(());
                        return;
                    }
                }
            }
        });
        Store { tx, done }
    }

    pub fn save(&self, project: Arc<Project>, path: Option<PathBuf>, kind: Kind) {
        let _ = self.tx.send(Job::Write { project, path, kind, mark: kind == Kind::Auto });
    }

    pub fn clean(&self) {
        let _ = self.tx.send(Job::Clean);
    }

    pub fn finish(&self) {
        let (ack, done) = channel();
        if self.tx.send(Job::Stop(ack)).is_ok() {
            let _ = done.recv_timeout(std::time::Duration::from_secs(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_versions_thin_out() {
        let now = 1_800_000_000;
        let times: Vec<i64> = (0..60 * 24 * 90).map(|m| now - m * 60).collect();
        let k = keep(&times, now);
        let left = k.iter().filter(|x| **x).count();
        assert!(k[..30].iter().all(|x| *x));
        assert!((100..180).contains(&left), "{left}");
        let oldest = times.iter().zip(&k).filter(|(_, k)| **k).map(|(t, _)| now - t).max().unwrap();
        assert!(oldest > 55 * 86_400 && oldest <= 60 * 86_400);
    }

    #[test]
    fn file_names_carry_the_details() {
        let v = parse(Path::new("/x/2026-12-23_05-49-10_saved_f14_n32.nmdx")).unwrap();
        assert_eq!((v.kind, v.fixtures, v.functions), (Kind::Saved, 14, 32));
        assert!(parse(Path::new("/x/readme.txt")).is_none());
        assert_ne!(folder(Some(Path::new("/a/show.nmdx"))), folder(Some(Path::new("/b/show.nmdx"))));
    }
}
