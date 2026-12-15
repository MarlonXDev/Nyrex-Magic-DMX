#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod changelog;
mod conflicts;
mod diag;
mod effects;
mod engine;
mod fixtures;
mod i18n;
mod io;
mod library;
mod model;
mod qlc;
mod settings;
mod ui;
mod update;

use std::path::PathBuf;

#[cfg(windows)]
fn single_instance() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let name: Vec<u16> = "Local\\NyrexMagicDMX.Instance\0".encode_utf16().collect();
    for _ in 0..40 {
        unsafe {
            let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if !h.is_null() {
                if GetLastError() != ERROR_ALREADY_EXISTS {
                    return true;
                }
                CloseHandle(h);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    false
}

#[cfg(windows)]
fn already_running() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
    let text: Vec<u16> = "Nyrex Magic DMX is already running.\0".encode_utf16().collect();
    let title: Vec<u16> = "Nyrex Magic DMX\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    if !single_instance() {
        already_running();
        return Ok(());
    }
    diag::set_log_file(settings::log_path());
    diag::install_panic_hook();
    i18n::load_extra(&settings::lang_dirs());
    let open = std::env::args_os().skip(1).map(PathBuf::from).find(|p| p.exists());
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Nyrex Magic DMX")
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([980.0, 620.0])
        .with_app_id("nyrex-magic-dmx");
    if let Some(i) = icon {
        viewport = viewport.with_icon(std::sync::Arc::new(i));
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Nyrex Magic DMX", options, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, open)))))
}
