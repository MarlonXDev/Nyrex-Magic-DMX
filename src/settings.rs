use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const APP_DIR: &str = "NyrexMagicDMX";

pub fn data_dir() -> PathBuf {
    dirs::data_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from(".")).join(APP_DIR)
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn log_path() -> PathBuf {
    data_dir().join("logs").join("nyrex-magic-dmx.log")
}

pub fn fixtures_dir() -> PathBuf {
    data_dir().join("fixtures")
}

pub fn lang_dirs() -> Vec<PathBuf> {
    let mut v = vec![data_dir().join("lang")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("lang"));
        }
    }
    v
}

pub fn recovery_path() -> PathBuf {
    data_dir().join("recovery.nmdx")
}

pub fn qlc_fixture_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(home) = dirs::home_dir() {
        v.push(home.join("QLC+").join("Fixtures"));
        v.push(home.join(".qlcplus").join("Fixtures"));
    }
    for base in ["C:\\QLC+", "C:\\Program Files\\QLC+", "C:\\Program Files (x86)\\QLC+"] {
        v.push(PathBuf::from(base).join("Fixtures"));
    }
    v.push(PathBuf::from("/usr/share/qlcplus/fixtures"));
    v.push(PathBuf::from("/Applications/QLC+.app/Contents/Resources/Fixtures"));
    v
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: String,
    pub last_seen_version: Option<String>,
    pub auto_update: bool,
    pub recent: Vec<String>,
    pub engine_rate: f32,
    pub osc_control: bool,
    pub osc_control_port: u16,
    pub reopen_after_update: Option<String>,
    pub open_last: bool,
    pub ui_scale: f32,
    pub load_qlc_fixtures: bool,
    pub confirm_delete: bool,
    pub skipped_version: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            last_seen_version: None,
            auto_update: true,
            recent: Vec::new(),
            engine_rate: 44.0,
            osc_control: false,
            osc_control_port: 7701,
            reopen_after_update: None,
            open_last: true,
            ui_scale: 1.0,
            load_qlc_fixtures: true,
            confirm_delete: true,
            skipped_version: None,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(settings_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let p = settings_path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }

    pub fn push_recent(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(10);
    }
}
