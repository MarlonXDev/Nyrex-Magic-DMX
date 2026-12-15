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

pub fn open_request_path() -> PathBuf {
    data_dir().join("open-request.txt")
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

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum UpdateCheck {
    #[default]
    EveryStart,
    Daily,
    Weekly,
    Never,
}

impl UpdateCheck {
    pub const ALL: [UpdateCheck; 4] = [UpdateCheck::EveryStart, UpdateCheck::Daily, UpdateCheck::Weekly, UpdateCheck::Never];
    pub fn key(self) -> &'static str {
        match self {
            UpdateCheck::EveryStart => "updates.check_start",
            UpdateCheck::Daily => "updates.check_daily",
            UpdateCheck::Weekly => "updates.check_weekly",
            UpdateCheck::Never => "updates.check_never",
        }
    }
    pub fn due(self, last: u64, now: u64) -> bool {
        match self {
            UpdateCheck::EveryStart => true,
            UpdateCheck::Daily => now.saturating_sub(last) >= 86_400,
            UpdateCheck::Weekly => now.saturating_sub(last) >= 7 * 86_400,
            UpdateCheck::Never => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
    Midnight,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Midnight];
    pub fn key(self) -> &'static str {
        match self {
            ThemeMode::Light => "theme.light",
            ThemeMode::Dark => "theme.dark",
            ThemeMode::Midnight => "theme.midnight",
        }
    }
    pub fn index(self) -> u8 {
        match self {
            ThemeMode::Light => 0,
            ThemeMode::Dark => 1,
            ThemeMode::Midnight => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum UpdateAction {
    #[default]
    Ask,
    Badge,
    OnClose,
}

impl UpdateAction {
    pub const ALL: [UpdateAction; 3] = [UpdateAction::Ask, UpdateAction::Badge, UpdateAction::OnClose];
    pub fn key(self) -> &'static str {
        match self {
            UpdateAction::Ask => "updates.action_ask",
            UpdateAction::Badge => "updates.action_bar",
            UpdateAction::OnClose => "updates.action_close",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: String,
    pub last_seen_version: Option<String>,
    pub update_check: UpdateCheck,
    pub update_action: UpdateAction,
    pub show_whats_new: bool,
    pub last_update_check: u64,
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
    pub favorite_fixtures: Vec<String>,
    pub show_addresses: bool,
    pub check_while_running: bool,
    pub midi_inputs: Vec<String>,
    pub midi_feedback: bool,
    pub seen_preset_help: bool,
    pub theme: ThemeMode,
    pub desk_percent: bool,
    #[serde(default)]
    pub stage_passwords: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub web_enabled: bool,
    #[serde(default = "web_port")]
    pub web_port: u16,
    #[serde(default)]
    pub web_pin: String,
}

fn web_port() -> u16 {
    8787
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            last_seen_version: None,
            update_check: UpdateCheck::EveryStart,
            update_action: UpdateAction::Ask,
            show_whats_new: true,
            last_update_check: 0,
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
            favorite_fixtures: Vec::new(),
            show_addresses: false,
            check_while_running: true,
            midi_inputs: Vec::new(),
            midi_feedback: true,
            seen_preset_help: false,
            theme: ThemeMode::Dark,
            desk_percent: false,
            stage_passwords: Default::default(),
            web_enabled: false,
            web_port: 8787,
            web_pin: String::new(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_schedule() {
        assert!(UpdateCheck::EveryStart.due(100, 100));
        assert!(!UpdateCheck::Daily.due(100, 100 + 3600));
        assert!(UpdateCheck::Daily.due(100, 100 + 86_400));
        assert!(!UpdateCheck::Weekly.due(0, 6 * 86_400));
        assert!(!UpdateCheck::Never.due(0, u64::MAX));
    }

    #[test]
    fn old_settings_still_load() {
        let s: Settings = serde_json::from_str(r#"{"language":"de","auto_update":true}"#).unwrap();
        assert_eq!(s.language, "de");
        assert_eq!(s.update_check, UpdateCheck::EveryStart);
        assert!(s.show_whats_new);
    }
}
