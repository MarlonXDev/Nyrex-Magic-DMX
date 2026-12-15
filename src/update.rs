use crate::diag::{self, Category};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const REPO: &str = "MarlonXDev/Nyrex-Magic-DMX";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const AGENT: &str = concat!("NyrexMagicDMX/", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub body: String,
    pub page: String,
    pub setup_url: String,
    pub setup_name: String,
    pub setup_size: u64,
    pub sums_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading { release: Release, done: u64, total: u64 },
    Ready { release: Release, path: PathBuf },
    Installing,
    Failed(String),
}

#[derive(Clone)]
pub struct Updater {
    pub state: Arc<Mutex<State>>,
    etag: Arc<Mutex<Option<String>>>,
}

pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let core = v.split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((it.next()??, it.next().flatten().unwrap_or(0), it.next().flatten().unwrap_or(0)))
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    match (parse_version(remote), parse_version(local)) {
        (Some(r), Some(l)) => r > l,
        _ => false,
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).timeout_read(Duration::from_secs(30)).build()
}

pub fn release_from_json(v: &serde_json::Value) -> Option<Release> {
    let tag = v.get("tag_name")?.as_str()?;
    let assets = v.get("assets")?.as_array()?;
    let setup = assets.iter().find(|a| {
        let n = a.get("name").and_then(|n| n.as_str()).unwrap_or("").to_ascii_lowercase();
        n.ends_with(".exe") && n.contains("setup")
    })?;
    let sums =
        assets.iter().find(|a| a.get("name").and_then(|n| n.as_str()).map(|n| n.eq_ignore_ascii_case("SHA256SUMS.txt")).unwrap_or(false));
    Some(Release {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        body: v.get("body").and_then(|b| b.as_str()).unwrap_or("").to_string(),
        page: v.get("html_url").and_then(|b| b.as_str()).unwrap_or("").to_string(),
        setup_url: setup.get("browser_download_url")?.as_str()?.to_string(),
        setup_name: setup.get("name")?.as_str()?.to_string(),
        setup_size: setup.get("size").and_then(|s| s.as_u64()).unwrap_or(0),
        sums_url: sums.and_then(|s| s.get("browser_download_url")).and_then(|u| u.as_str()).map(|s| s.to_string()),
    })
}

impl Updater {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(State::Idle)), etag: Arc::new(Mutex::new(None)) }
    }

    pub fn get(&self) -> State {
        self.state.lock().map(|s| s.clone()).unwrap_or(State::Idle)
    }

    fn set(&self, s: State) {
        if let Ok(mut g) = self.state.lock() {
            *g = s;
        }
    }

    pub fn begin_install(&self) -> Option<PathBuf> {
        let mut g = self.state.lock().ok()?;
        match std::mem::replace(&mut *g, State::Installing) {
            State::Ready { path, .. } => Some(path),
            other => {
                *g = other;
                None
            }
        }
    }

    pub fn check(&self) {
        self.check_inner(false);
    }

    pub fn check_quiet(&self) {
        self.check_inner(true);
    }

    fn check_inner(&self, quiet: bool) {
        let before = self.get();
        if matches!(before, State::Checking | State::Downloading { .. } | State::Ready { .. } | State::Installing) {
            return;
        }
        if quiet && matches!(before, State::Available(_)) {
            return;
        }
        if !quiet {
            self.set(State::Checking);
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
            let mut req = agent().get(&url).set("User-Agent", AGENT).set("Accept", "application/vnd.github+json");
            let tag = me.etag.lock().ok().and_then(|e| e.clone());
            if let Some(tag) = &tag {
                req = req.set("If-None-Match", tag);
            }
            let res = req.call();
            if let Ok(r) = &res {
                if r.status() == 304 {
                    if !matches!(me.get(), State::Available(_)) {
                        me.set(State::UpToDate);
                    }
                    return;
                }
                if let Some(e) = r.header("ETag") {
                    if let Ok(mut g) = me.etag.lock() {
                        *g = Some(e.to_string());
                    }
                }
            }
            match res {
                Err(ureq::Error::Status(304, _)) => {
                    if !matches!(me.get(), State::Available(_)) {
                        me.set(State::UpToDate);
                    }
                }
                Err(e) if quiet => diag::info(Category::Update, format!("background update check failed: {e}")),
                Ok(r) => match r.into_json::<serde_json::Value>() {
                    Ok(v) => match release_from_json(&v) {
                        Some(rel) if is_newer(&rel.version, VERSION) => {
                            diag::info(Category::Update, format!("update {} available", rel.version));
                            me.set(State::Available(rel));
                        }
                        Some(_) => me.set(State::UpToDate),
                        None => me.set(State::UpToDate),
                    },
                    Err(e) => me.fail(format!("update answer could not be read: {e}")),
                },
                Err(ureq::Error::Status(404, _)) => me.set(State::UpToDate),
                Err(e) => me.fail(format!("update check failed: {e}")),
            }
        });
    }

    fn fail(&self, msg: String) {
        diag::warn(Category::Update, msg.clone());
        self.set(State::Failed(msg));
    }

    pub fn download(&self, release: Release) {
        if matches!(self.get(), State::Downloading { .. } | State::Ready { .. } | State::Installing) {
            return;
        }
        self.set(State::Downloading { release: release.clone(), done: 0, total: release.setup_size });
        let me = self.clone();
        std::thread::spawn(move || match me.download_inner(&release) {
            Ok(path) => {
                diag::info(Category::Update, format!("update {} downloaded", release.version));
                me.set(State::Ready { release, path });
            }
            Err(e) => me.fail(e),
        });
    }

    fn download_inner(&self, release: &Release) -> Result<PathBuf, String> {
        let dir = std::env::temp_dir().join("NyrexMagicDMX-update");
        std::fs::create_dir_all(&dir).map_err(|e| format!("temp folder: {e}"))?;
        let name: String = release.setup_name.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')).collect();
        let path = dir.join(if name.is_empty() { "NyrexMagicDMX-Setup.exe".into() } else { name });
        let expected = match &release.sums_url {
            Some(u) => {
                let text = agent()
                    .get(u)
                    .set("User-Agent", AGENT)
                    .call()
                    .map_err(|e| format!("checksum download failed: {e}"))?
                    .into_string()
                    .map_err(|e| e.to_string())?;
                text.lines().find_map(|l| {
                    let mut it = l.split_whitespace();
                    let h = it.next()?;
                    let f = it.next()?.trim_start_matches('*');
                    (f == release.setup_name).then(|| h.to_ascii_lowercase())
                })
            }
            None => None,
        };
        let resp = agent().get(&release.setup_url).set("User-Agent", AGENT).call().map_err(|e| format!("download failed: {e}"))?;
        let total = resp.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(release.setup_size);
        let mut reader = resp.into_reader();
        let tmp = path.with_extension("part");
        let mut file = std::fs::File::create(&tmp).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        let mut first = Vec::new();
        loop {
            let n = reader.read(&mut buf).map_err(|e| format!("download interrupted: {e}"))?;
            if n == 0 {
                break;
            }
            if first.len() < 2 {
                first.extend_from_slice(&buf[..n.min(2)]);
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| format!("could not write update: {e}"))?;
            done += n as u64;
            self.set(State::Downloading { release: release.clone(), done, total });
        }
        drop(file);
        if !first.starts_with(b"MZ") {
            let _ = std::fs::remove_file(&tmp);
            return Err("downloaded file is not a Windows program".into());
        }
        let hash: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if let Some(exp) = expected {
            if exp != hash {
                let _ = std::fs::remove_file(&tmp);
                return Err("checksum of the download does not match, update stopped".into());
            }
        } else if release.sums_url.is_some() {
            return Err("SHA256SUMS.txt has no entry for the setup file".into());
        }
        let _ = std::fs::remove_file(&path);
        std::fs::rename(&tmp, &path).map_err(|e| format!("could not finish download: {e}"))?;
        Ok(path)
    }
}

pub fn launch_installer(path: &std::path::Path, relaunch: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new(path);
        cmd.args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/NOCANCEL"]);
        if !relaunch {
            cmd.arg("/norelaunch=1");
        }
        cmd.spawn().map(|_| ()).map_err(|e| format!("setup could not be started: {e}"))
    }
    #[cfg(not(windows))]
    {
        let _ = (path, relaunch);
        open::that(format!("https://github.com/{REPO}/releases/latest")).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.1.10", "0.1.9"));
        assert_eq!(parse_version("v1.2.3-beta"), Some((1, 2, 3)));
    }

    #[test]
    fn install_starts_only_once() {
        let u = Updater::new();
        let rel = Release {
            version: "9.9.9".into(),
            body: String::new(),
            page: String::new(),
            setup_url: String::new(),
            setup_name: String::new(),
            setup_size: 0,
            sums_url: None,
        };
        *u.state.lock().unwrap() = State::Ready { release: rel, path: PathBuf::from("setup.exe") };
        assert_eq!(u.begin_install(), Some(PathBuf::from("setup.exe")));
        assert_eq!(u.begin_install(), None);
        assert_eq!(u.get(), State::Installing);
    }

    #[test]
    fn release_json() {
        let v = serde_json::json!({
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/x/y/releases/tag/v0.2.0",
            "body": "notes",
            "assets": [
                {"name": "NyrexMagicDMX-Setup-0.2.0.exe", "size": 1234, "browser_download_url": "https://e/setup.exe"},
                {"name": "SHA256SUMS.txt", "size": 10, "browser_download_url": "https://e/sums"}
            ]
        });
        let r = release_from_json(&v).unwrap();
        assert_eq!(r.version, "0.2.0");
        assert_eq!(r.setup_size, 1234);
        assert_eq!(r.sums_url.as_deref(), Some("https://e/sums"));
    }
}
