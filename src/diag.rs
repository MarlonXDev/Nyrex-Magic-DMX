use std::collections::VecDeque;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    App,
    Network,
    Output,
    Input,
    File,
    Import,
    Update,
}

impl Category {
    pub fn key(self) -> &'static str {
        match self {
            Category::App => "cat.app",
            Category::Network => "cat.network",
            Category::Output => "cat.output",
            Category::Input => "cat.input",
            Category::File => "cat.file",
            Category::Import => "cat.import",
            Category::Update => "cat.update",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub time: u64,
    pub level: Level,
    pub category: Category,
    pub message: String,
    pub count: u32,
}

struct Log {
    entries: VecDeque<Entry>,
    file: Option<PathBuf>,
    revision: u64,
}

fn log() -> &'static Mutex<Log> {
    static LOG: OnceLock<Mutex<Log>> = OnceLock::new();
    LOG.get_or_init(|| Mutex::new(Log { entries: VecDeque::new(), file: None, revision: 0 }))
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn format_time(secs: u64) -> String {
    let s = secs % 86400;
    format!("{:02}:{:02}:{:02} UTC", s / 3600, (s / 60) % 60, s % 60)
}

pub fn format_date(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn set_log_file(path: PathBuf) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 2_000_000 {
            let _ = std::fs::rename(&path, path.with_extension("old.log"));
        }
    }
    if let Ok(mut l) = log().lock() {
        l.file = Some(path);
    }
}

pub fn log_file() -> Option<PathBuf> {
    log().lock().ok().and_then(|l| l.file.clone())
}

pub fn push(level: Level, category: Category, message: impl Into<String>) {
    let message = message.into();
    let time = now_secs();
    let Ok(mut l) = log().lock() else { return };
    l.revision += 1;
    if let Some(last) = l.entries.iter_mut().rev().take(20).find(|e| e.message == message && e.category == category) {
        last.count += 1;
        last.time = time;
        return;
    }
    if let Some(path) = l.file.clone() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{} {} [{:?}] [{:?}] {}", format_date(time), format_time(time), level, category, message);
        }
    }
    l.entries.push_back(Entry { time, level, category, message, count: 1 });
    while l.entries.len() > 500 {
        l.entries.pop_front();
    }
}

pub fn info(category: Category, message: impl Into<String>) {
    push(Level::Info, category, message);
}

pub fn warn(category: Category, message: impl Into<String>) {
    push(Level::Warning, category, message);
}

pub fn error(category: Category, message: impl Into<String>) {
    push(Level::Error, category, message);
}

pub fn snapshot() -> (u64, Vec<Entry>) {
    log().lock().map(|l| (l.revision, l.entries.iter().cloned().collect())).unwrap_or_default()
}

pub fn counts() -> (usize, usize) {
    log()
        .lock()
        .map(|l| {
            (l.entries.iter().filter(|e| e.level == Level::Error).count(), l.entries.iter().filter(|e| e.level == Level::Warning).count())
        })
        .unwrap_or((0, 0))
}

pub fn clear() {
    if let Ok(mut l) = log().lock() {
        l.entries.clear();
        l.revision += 1;
    }
}

pub fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = format!("crash: {info}");
        push(Level::Error, Category::App, msg);
        prev(info);
    }));
}
