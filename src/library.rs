use crate::diag::{self, Category};
use crate::fixtures::{builtin_library, FixtureDef};
use crate::settings;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Builtin(usize),
    User(usize),
    Qlc(PathBuf),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub manufacturer: String,
    pub model: String,
    pub source: Source,
}

pub struct Library {
    pub builtin: Vec<FixtureDef>,
    pub user: Vec<FixtureDef>,
    pub qlc: Arc<Mutex<Option<Vec<(String, String, PathBuf)>>>>,
    cache: HashMap<PathBuf, FixtureDef>,
}

impl Library {
    fn read_user() -> Vec<FixtureDef> {
        let mut user: Vec<FixtureDef> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(settings::fixtures_dir()) {
            for e in rd.flatten() {
                let p = e.path();
                let ext = p.extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase());
                let def = match ext.as_deref() {
                    Some("json") | Some(crate::fixtures::FIXTURE_EXT) => {
                        std::fs::read_to_string(&p).ok().and_then(|t| crate::fixtures::fixture_from_text(&t).ok())
                    }
                    Some("qxf") => std::fs::read_to_string(&p).ok().and_then(|t| crate::qlc::parse_qxf(&t, "folder").ok()),
                    _ => continue,
                };
                match def {
                    Some(d) => {
                        if !user.iter().any(|u| u.manufacturer == d.manufacturer && u.model == d.model) {
                            user.push(d);
                        }
                    }
                    None => diag::warn(Category::File, format!("fixture file {} could not be read", p.display())),
                }
            }
        }
        user.sort_by(|a, b| a.key().to_lowercase().cmp(&b.key().to_lowercase()));
        user
    }

    pub fn load() -> Self {
        Self { builtin: builtin_library(), user: Self::read_user(), qlc: Arc::new(Mutex::new(None)), cache: HashMap::new() }
    }

    pub fn reload_user(&mut self) {
        self.user = Self::read_user();
    }

    pub fn open_folder() {
        let d = settings::fixtures_dir();
        let _ = std::fs::create_dir_all(&d);
        let _ = open::that(d);
    }

    pub fn scan_qlc(&self) {
        let slot = self.qlc.clone();
        std::thread::spawn(move || {
            let found = crate::qlc::scan_qxf_dirs(&settings::qlc_fixture_dirs());
            if !found.is_empty() {
                diag::info(Category::File, format!("{} QLC+ fixture definitions found", found.len()));
            }
            if let Ok(mut s) = slot.lock() {
                *s = Some(found);
            }
        });
    }

    pub fn qlc_count(&self) -> Option<usize> {
        self.qlc.lock().ok().and_then(|s| s.as_ref().map(|v| v.len()))
    }

    pub fn entries(&self) -> Vec<Entry> {
        let mut v: Vec<Entry> = self
            .user
            .iter()
            .enumerate()
            .map(|(i, d)| Entry { manufacturer: d.manufacturer.clone(), model: d.model.clone(), source: Source::User(i) })
            .collect();
        v.extend(self.builtin.iter().enumerate().map(|(i, d)| Entry {
            manufacturer: d.manufacturer.clone(),
            model: d.model.clone(),
            source: Source::Builtin(i),
        }));
        if let Ok(q) = self.qlc.lock() {
            if let Some(list) = q.as_ref() {
                for (m, mo, p) in list {
                    if !v.iter().any(|e| e.manufacturer == *m && e.model == *mo) {
                        v.push(Entry { manufacturer: m.clone(), model: mo.clone(), source: Source::Qlc(p.clone()) });
                    }
                }
            }
        }
        v
    }

    pub fn get(&mut self, e: &Entry) -> Option<FixtureDef> {
        match &e.source {
            Source::Builtin(i) => self.builtin.get(*i).cloned(),
            Source::User(i) => self.user.get(*i).cloned(),
            Source::Qlc(p) => {
                if let Some(d) = self.cache.get(p) {
                    return Some(d.clone());
                }
                let text = std::fs::read_to_string(p).ok()?;
                match crate::qlc::parse_qxf(&text, "QLC+") {
                    Ok(d) => {
                        self.cache.insert(p.clone(), d.clone());
                        Some(d)
                    }
                    Err(err) => {
                        diag::warn(Category::Import, format!("{}: {err}", p.display()));
                        None
                    }
                }
            }
        }
    }

    pub fn lookup(&mut self, manufacturer: &str, model: &str) -> Option<FixtureDef> {
        let m = manufacturer.trim().to_lowercase();
        let mo = model.trim().to_lowercase();
        let e = self.entries().into_iter().find(|e| e.manufacturer.trim().to_lowercase() == m && e.model.trim().to_lowercase() == mo)?;
        self.get(&e)
    }

    pub fn import_qxf(&mut self, path: &std::path::Path) -> Result<FixtureDef, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
        let def = if ext == "qxf" { crate::qlc::parse_qxf(&text, "QLC+ import")? } else { crate::fixtures::fixture_from_text(&text)? };
        self.save_user(def.clone())?;
        Ok(def)
    }

    pub fn save_user(&mut self, def: FixtureDef) -> Result<(), String> {
        let dir = settings::fixtures_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name: String =
            format!("{}-{}", def.manufacturer, def.model).chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
        let text = crate::fixtures::fixture_to_text(&def)?;
        std::fs::write(dir.join(format!("{name}.{}", crate::fixtures::FIXTURE_EXT)), text).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(dir.join(format!("{name}.json")));
        self.user.retain(|d| !(d.manufacturer == def.manufacturer && d.model == def.model));
        self.user.push(def);
        self.user.sort_by(|a, b| a.key().to_lowercase().cmp(&b.key().to_lowercase()));
        Ok(())
    }
}
