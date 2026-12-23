#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod changelog;
mod conflicts;
mod crash;
mod diag;
mod effects;
mod engine;
mod fixtures;
mod history;
mod i18n;
mod io;
mod lang_files;
mod library;
mod midi;
mod model;
mod patch;
mod perf;
mod pixelmap;
mod qlc;
mod rtl;
mod scene3d;
mod session;
mod settings;
mod templates;
mod ui;
mod unity;
mod update;
mod versions;
mod web;

use std::path::PathBuf;

#[cfg(windows)]
fn mutex_free() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let name: Vec<u16> = "Local\\NyrexMagicDMX.Instance\0".encode_utf16().collect();
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if h.is_null() {
            return true;
        }
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        CloseHandle(h);
    }
    false
}

#[cfg(windows)]
fn focus_running() -> bool {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> BOOL {
        let mut buf = [0u16; 256];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        let title = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        if IsWindowVisible(hwnd) != 0 && title.starts_with("Nyrex Magic DMX") {
            *(found as *mut HWND) = hwnd;
            return 0;
        }
        1
    }
    let mut found: HWND = std::ptr::null_mut();
    unsafe {
        EnumWindows(Some(each), &mut found as *mut HWND as LPARAM);
        if found.is_null() {
            return false;
        }
        if IsIconic(found) != 0 {
            ShowWindow(found, SW_RESTORE);
        }
        SetForegroundWindow(found);
    }
    true
}

#[cfg(windows)]
fn single_instance(open: Option<&std::path::Path>) -> bool {
    for i in 0..40 {
        if mutex_free() {
            return true;
        }
        if focus_running() {
            if let Some(p) = open {
                let _ = std::fs::create_dir_all(settings::data_dir());
                let _ = std::fs::write(settings::open_request_path(), p.to_string_lossy().as_bytes());
            }
            return false;
        }
        if i < 39 {
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }
    false
}

fn main() -> eframe::Result<()> {
    let open = std::env::args_os().skip(1).map(PathBuf::from).find(|p| p.exists());
    #[cfg(windows)]
    if !single_instance(open.as_deref()) {
        return Ok(());
    }
    diag::set_log_file(settings::log_path());
    crash::install();
    i18n::load_extra(&settings::lang_dirs());
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Nyrex Magic DMX")
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([980.0, 620.0])
        .with_app_id("nyrex-magic-dmx");
    if let Some(i) = icon {
        viewport = viewport.with_icon(std::sync::Arc::new(i));
    }
    let options = eframe::NativeOptions { viewport, depth_buffer: 24, ..Default::default() };
    eframe::run_native("Nyrex Magic DMX", options, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, open)))))
}
