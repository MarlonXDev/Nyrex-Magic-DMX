use crate::diag::{self, Category, Level};
use std::cell::Cell;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const VERSION: &str = env!("CARGO_PKG_VERSION");

thread_local! {
    static GUARDED: Cell<bool> = const { Cell::new(false) };
}

fn context() -> &'static Mutex<String> {
    static C: OnceLock<Mutex<String>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(String::new()))
}

fn started() -> Instant {
    static S: OnceLock<Instant> = OnceLock::new();
    *S.get_or_init(Instant::now)
}

fn written() -> &'static Mutex<Vec<String>> {
    static W: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    W.get_or_init(|| Mutex::new(Vec::new()))
}

fn recovered() -> &'static Mutex<Option<String>> {
    static R: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(None))
}

pub fn set_context(text: String) {
    if let Ok(mut c) = context().lock() {
        if *c != text {
            *c = text;
        }
    }
}

pub fn dir() -> PathBuf {
    crate::settings::data_dir().join("crashes")
}

fn secret_words() -> Vec<(String, &'static str)> {
    let mut v = Vec::new();
    if let Some(h) = dirs::home_dir() {
        let h = h.to_string_lossy().to_string();
        if h.len() > 3 {
            v.push((h.replace('\\', "/"), "~"));
            v.push((h.replace('/', "\\"), "~"));
        }
    }
    for (var, tag) in [
        ("USERNAME", "<user>"),
        ("USER", "<user>"),
        ("LOGNAME", "<user>"),
        ("COMPUTERNAME", "<pc>"),
        ("HOSTNAME", "<pc>"),
        ("USERDOMAIN", "<pc>"),
        ("USERDNSDOMAIN", "<pc>"),
    ] {
        if let Ok(val) = std::env::var(var) {
            if val.chars().count() >= 3 {
                v.push((val, tag));
            }
        }
    }
    v.sort_by_key(|(w, _)| std::cmp::Reverse(w.len()));
    v
}

fn replace_ci(text: &str, word: &str, with: &str) -> String {
    let lw: Vec<char> = word.to_lowercase().chars().collect();
    let chars: Vec<char> = text.chars().collect();
    let lower: Vec<char> = chars.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if i + lw.len() <= chars.len() && lw.len() > 0 && lower[i..i + lw.len()] == lw[..] {
            out.push_str(with);
            i += lw.len();
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn scrub_ips(text: &str) -> String {
    let b: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == '.')) {
            let mut j = i;
            let mut parts = 0;
            let mut ok = true;
            loop {
                let s = j;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                let n: String = b[s..j].iter().collect();
                if n.is_empty() || n.len() > 3 || n.parse::<u16>().map(|v| v > 255).unwrap_or(true) {
                    ok = false;
                    break;
                }
                parts += 1;
                if parts == 4 {
                    break;
                }
                if j < b.len() && b[j] == '.' {
                    j += 1;
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && parts == 4 && !(j < b.len() && (b[j].is_ascii_digit() || b[j] == '.' && j + 1 < b.len() && b[j + 1].is_ascii_digit()))
            {
                let ip: String = b[i..j].iter().collect();
                if matches!(ip.as_str(), "127.0.0.1" | "0.0.0.0" | "255.255.255.255") {
                    out.push_str(&ip);
                } else {
                    out.push_str("<ip>");
                }
                i = j;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn scrub_paths(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let drive = i + 2 < chars.len()
            && chars[i].is_ascii_alphabetic()
            && chars[i + 1] == ':'
            && (chars[i + 2] == '\\' || chars[i + 2] == '/')
            && (i == 0 || !chars[i - 1].is_ascii_alphanumeric());
        if drive {
            let mut j = i;
            let mut last_sep = i + 2;
            while j < chars.len() && !matches!(chars[j], '\n' | '\'' | '"' | '(' | ')' | ',' | ';' | '<' | '>' | '|') {
                if chars[j] == '\\' || chars[j] == '/' {
                    last_sep = j;
                }
                if chars[j] == ' ' && j + 1 < chars.len() && !(chars[j + 1].is_alphanumeric()) {
                    break;
                }
                j += 1;
            }
            let name: String = chars[last_sep + 1..j].iter().collect();
            let name = name.trim_end_matches(['.', ':']).to_string();
            out.push_str("<path>\\");
            out.push_str(&name);
            i = last_sep + 1 + name.chars().count();
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn scrub(text: &str) -> String {
    let mut s = text.to_string();
    for (w, tag) in secret_words() {
        s = replace_ci(&s, &w, tag);
    }
    s = scrub_paths(&s);
    scrub_ips(&s)
}

fn clean_backtrace(bt: &str) -> String {
    let mut out = Vec::new();
    for line in bt.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let skip = ["std::panicking", "core::panicking", "std::sys::backtrace", "rust_begin_unwind", "__rust", "std::backtrace", "crash::"];
        if skip.iter().any(|s| l.contains(s)) {
            continue;
        }
        let l = if let Some(p) = l.find("/src/") { format!("    at src/{}", &l[p + 5..]) } else { line.to_string() };
        out.push(l);
        if out.len() >= 60 {
            break;
        }
    }
    out.join("\n")
}

pub fn build_report(kind: &str, thread: &str, what: &str, where_: &str, backtrace: &str) -> String {
    let ctx = context().lock().map(|c| c.clone()).unwrap_or_default();
    let up = started().elapsed().as_secs();
    let (_, entries) = diag::snapshot();
    let mut log = String::new();
    for e in entries.iter().rev().take(25).collect::<Vec<_>>().into_iter().rev() {
        log.push_str(&format!("{} {:?} {:?} {}\n", diag::format_time(e.time), e.level, e.category, e.message));
    }
    let report = format!(
        "## Crash report\n\n- Program: Nyrex Magic DMX {VERSION}\n- System: {} {}\n- Time: {} {}\n- Kind: {kind}\n- Thread: {thread}\n- Running for: {} min {} s\n{}\n### What happened\n\n```\n{what}\n{where_}\n```\n\n### Call stack\n\n```\n{}\n```\n\n### Last log lines\n\n```\n{log}```\n\nThis report contains no computer name, user name, folders or network addresses.\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        diag::format_date(diag::now_secs()),
        diag::format_time(diag::now_secs()),
        up / 60,
        up % 60,
        if ctx.is_empty() { String::new() } else { format!("- {ctx}\n") },
        clean_backtrace(backtrace),
    );
    scrub(&report)
}

pub fn save(report: &str) -> Option<PathBuf> {
    let d = dir();
    std::fs::create_dir_all(&d).ok()?;
    let secs = diag::now_secs();
    let date: String = diag::format_date(secs).chars().filter(|c| c.is_ascii_digit()).collect();
    let time: String = diag::format_time(secs).chars().filter(|c| c.is_ascii_digit()).collect();
    let name = format!("crash-{date}-{time}.md");
    let mut path = d.join(&name);
    let mut k = 2;
    while path.exists() {
        path = d.join(name.replace(".md", &format!("-{k}.md")));
        k += 1;
    }
    std::fs::write(&path, report).ok()?;
    Some(path)
}

pub fn install() {
    started();
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let guarded = GUARDED.with(|g| g.get());
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown error".into());
        let where_ = info.location().map(|l| format!("at {}:{}", l.file(), l.line())).unwrap_or_default();
        let key = format!("{what}|{where_}");
        let first = written().lock().map(|mut w| {
            if w.contains(&key) {
                false
            } else {
                w.push(key.clone());
                true
            }
        });
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        diag::push(
            Level::Error,
            Category::App,
            scrub(&format!("{} in thread {thread}: {what} {where_}", if guarded { "Caught error" } else { "Crash" })),
        );
        if first.unwrap_or(true) {
            let bt = std::backtrace::Backtrace::force_capture().to_string();
            let kind = if guarded { "caught, the program kept running" } else { "crash, the program or this part of it stopped" };
            let report = build_report(kind, &thread, &what, &where_, &bt);
            let path = save(&report);
            if guarded {
                if let Ok(mut r) = recovered().lock() {
                    *r = Some(report);
                }
            }
            if let Some(p) = path {
                diag::push(Level::Error, Category::App, format!("Crash report saved: {}", scrub(&p.to_string_lossy())));
            }
        }
        if !guarded {
            prev(info);
        }
    }));
    #[cfg(windows)]
    native::install();
}

pub fn guard<R>(f: impl FnOnce() -> R) -> Option<R> {
    let was = GUARDED.with(|g| g.replace(true));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    GUARDED.with(|g| g.set(was));
    r.ok()
}

pub fn take_recovered() -> Option<String> {
    recovered().lock().ok().and_then(|mut r| r.take())
}

fn seen_file() -> PathBuf {
    dir().join("seen.txt")
}

pub fn unseen() -> Option<(PathBuf, String)> {
    let seen = std::fs::read_to_string(seen_file()).unwrap_or_default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir())
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|e| e == "md").unwrap_or(false))
        .filter(|p| p.file_name().map(|n| !seen.lines().any(|l| l == n.to_string_lossy())).unwrap_or(false))
        .collect();
    files.sort();
    let last = files.pop()?;
    let text = std::fs::read_to_string(&last).ok()?;
    if !text.contains("Kind: crash") {
        mark_seen(&last);
        return unseen();
    }
    Some((last, text))
}

pub fn mark_seen(path: &std::path::Path) {
    if let Some(n) = path.file_name() {
        let mut seen = std::fs::read_to_string(seen_file()).unwrap_or_default();
        seen.push_str(&n.to_string_lossy());
        seen.push('\n');
        let _ = std::fs::create_dir_all(dir());
        let _ = std::fs::write(seen_file(), seen);
    }
}

#[cfg(windows)]
mod native {
    use windows_sys::Win32::System::Diagnostics::Debug::{SetUnhandledExceptionFilter, EXCEPTION_POINTERS};

    unsafe extern "system" fn filter(info: *const EXCEPTION_POINTERS) -> i32 {
        let code = if info.is_null() || (*info).ExceptionRecord.is_null() { 0 } else { (*(*info).ExceptionRecord).ExceptionCode as u32 };
        let what = match code {
            0xC0000005 => "access violation (0xC0000005)".to_string(),
            0xC00000FD => "stack overflow (0xC00000FD)".to_string(),
            0xC0000409 => "stack buffer overrun (0xC0000409)".to_string(),
            0xC000001D => "illegal instruction (0xC000001D)".to_string(),
            c => format!("system error 0x{c:08X}"),
        };
        let report = super::build_report("crash, stopped by Windows", "unknown", &what, "", "");
        let _ = super::save(&report);
        0
    }

    pub fn install() {
        unsafe {
            SetUnhandledExceptionFilter(Some(filter));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubs_private_data() {
        let s = scrub_ips("send to 192.168.1.50:6454 and 10.0.0.255, keep 127.0.0.1, 0.0.0.0, version 0.4.1 and 1.2.3.4.5");
        assert!(s.contains("<ip>:6454"));
        assert!(!s.contains("192.168"));
        assert!(!s.contains("10.0.0.255"));
        assert!(s.contains("127.0.0.1") && s.contains("0.0.0.0") && s.contains("0.4.1") && s.contains("1.2.3.4.5"));
        let p = scrub_paths("Opened C:\\Users\\Marlon\\Desktop\\Party show.nmdx now");
        assert!(!p.contains("Marlon"), "{p}");
        assert!(p.contains("Party show.nmdx"), "{p}");
        assert_eq!(replace_ci("Hello MARLON-PC", "marlon-pc", "<pc>"), "Hello <pc>");
        let r = build_report("crash", "main", "boom", "at src/x.rs:1", "");
        assert!(r.contains("Nyrex Magic DMX") && r.contains("boom"));
    }

    #[test]
    fn guard_catches() {
        let r = guard(|| -> u32 { panic!("test") });
        assert!(r.is_none());
        assert_eq!(guard(|| 5), Some(5));
    }
}
