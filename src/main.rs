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

fn main() -> eframe::Result<()> {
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
