use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

static CTX: OnceLock<egui::Context> = OnceLock::new();
static VRCHAT: AtomicBool = AtomicBool::new(false);
static FPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(30);
static INPUTS: AtomicBool = AtomicBool::new(false);
static LAST_WAKE: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

pub fn attach(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
    let _ = std::thread::Builder::new().name("process-watch".into()).spawn(|| loop {
        VRCHAT.store(vrchat_process(), Ordering::Relaxed);
        std::thread::sleep(Duration::from_secs(5));
    });
}

pub fn wake() {
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

pub fn wake_soon(ms: u64) {
    let Some(c) = CTX.get() else { return };
    let now = std::time::Instant::now();
    let mut l = LAST_WAKE.lock().unwrap_or_else(|e| e.into_inner());
    if l.map(|t| t > now).unwrap_or(false) {
        return;
    }
    *l = Some(now + Duration::from_millis(ms));
    c.request_repaint_after(Duration::from_millis(ms));
}

pub fn set_fps(fps: f32) {
    FPS.store(fps.clamp(10.0, 120.0) as u32, Ordering::Relaxed);
}

pub fn animate(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().focused.unwrap_or(true)) {
        ctx.request_repaint_after(Duration::from_secs_f32(1.0 / FPS.load(Ordering::Relaxed) as f32));
    }
}

pub fn watch_inputs(on: bool) {
    INPUTS.store(on, Ordering::Relaxed);
}

pub fn input_changed() {
    if INPUTS.load(Ordering::Relaxed) {
        wake_soon(12);
    }
}

pub fn vrchat_running() -> bool {
    VRCHAT.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Situation {
    pub focused: bool,
    pub minimized: bool,
    pub game: bool,
    pub moving: bool,
    pub remote: bool,
    pub fps: f32,
}

pub fn frame_delay(s: Situation) -> Duration {
    let ms = match (s.minimized, s.focused, s.game) {
        (true, _, _) => 500.0,
        (_, true, _) => {
            if s.moving {
                1000.0 / s.fps.clamp(10.0, 120.0)
            } else {
                250.0
            }
        }
        (_, false, true) => 1000.0,
        (_, false, false) => {
            if s.moving {
                125.0
            } else {
                500.0
            }
        }
    };
    Duration::from_secs_f32(if s.remote { ms.min(100.0) } else { ms } / 1000.0)
}

pub fn stage_delay(focused: bool, game: bool, fps: f32) -> Duration {
    let f = fps.clamp(10.0, 120.0);
    Duration::from_secs_f32(
        1.0 / if game {
            f.min(10.0)
        } else if focused {
            f
        } else {
            f.min(30.0)
        },
    )
}

#[cfg(windows)]
fn vrchat_process() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        let mut ok = Process32FirstW(snap, &mut e) != 0;
        while ok && !found {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            found = String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case("VRChat.exe");
            ok = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
        found
    }
}

#[cfg(target_os = "linux")]
fn vrchat_process() -> bool {
    let Ok(dir) = std::fs::read_dir("/proc") else { return false };
    dir.flatten()
        .filter(|d| d.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()))
        .any(|d| std::fs::read_to_string(d.path().join("comm")).map(|c| c.trim().eq_ignore_ascii_case("VRChat.exe")).unwrap_or(false))
}

#[cfg(not(any(windows, target_os = "linux")))]
fn vrchat_process() -> bool {
    false
}

#[cfg(windows)]
pub fn boost_thread() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentThread, ProcessPowerThrottling, SetProcessInformation, SetThreadPriority,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION, PROCESS_POWER_THROTTLING_STATE, THREAD_PRIORITY_HIGHEST,
    };
    unsafe {
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
            StateMask: 0,
        };
        SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            &state as *const _ as *const _,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    }
}

#[cfg(not(windows))]
pub fn boost_thread() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_draws_rarely() {
        let s = Situation { fps: 30.0, moving: true, ..Default::default() };
        let ms = |s| frame_delay(s).as_millis();
        assert_eq!(ms(Situation { focused: true, ..s }), 33);
        assert_eq!(ms(Situation { focused: true, moving: false, ..s }), 250);
        assert_eq!(ms(Situation { game: true, ..s }), 1000);
        assert_eq!(ms(Situation { minimized: true, ..s }), 500);
        assert_eq!(ms(Situation { game: true, remote: true, ..s }), 100);
        assert!(stage_delay(false, true, 60.0) > stage_delay(true, false, 60.0));
    }
}
