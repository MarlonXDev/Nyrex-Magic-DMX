mod console;
mod desk;
mod fixtures_tab;
mod functions_tab;
mod handbook;
mod io_tab;
mod monitor;
mod settings_tab;
pub mod theme;

use crate::changelog;
use crate::conflicts::{self, Conflict};
use crate::diag::{self, Category};
use crate::engine::Engine;
use crate::i18n::{t, tf};
use crate::io::{self, ControlEvent, NetIf};
use crate::library::Library;
use crate::model::*;
use crate::qlc::ImportReport;
use crate::settings::{self, Settings};
use crate::update::{self, Updater};
use egui::{Align2, Color32, RichText};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Fixtures,
    Functions,
    Console,
    Desk,
    Io,
    Monitor,
    Handbook,
    Settings,
}

impl Tab {
    const ALL: [Tab; 8] = [Tab::Fixtures, Tab::Functions, Tab::Console, Tab::Desk, Tab::Io, Tab::Monitor, Tab::Handbook, Tab::Settings];
    fn key(self) -> &'static str {
        match self {
            Tab::Fixtures => "tab.fixtures",
            Tab::Functions => "tab.functions",
            Tab::Console => "tab.console",
            Tab::Desk => "tab.desk",
            Tab::Io => "tab.io",
            Tab::Monitor => "tab.monitor",
            Tab::Handbook => "tab.handbook",
            Tab::Settings => "tab.settings",
        }
    }
}

pub enum Pending {
    New,
    Open(Option<PathBuf>),
    Quit,
    Import,
}

pub struct App {
    pub project: Project,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    rev: u64,
    pushed_rev: u64,
    pub engine: Engine,
    control_rx: Receiver<ControlEvent>,
    pub settings: Settings,
    pub tab: Tab,
    pub library: Library,
    pub netifs: Vec<NetIf>,
    pub updater: Updater,
    update_hidden: bool,
    changelog: Option<Vec<changelog::Version>>,
    pub report: Option<(String, ImportReport)>,
    pub message: Option<(String, String)>,
    pending: Option<Pending>,
    allow_close: bool,
    pub conflicts: Vec<Conflict>,
    logo: Option<egui::TextureHandle>,
    pub capture_hotkey: Option<HotkeyTarget>,
    pub learn: Option<u32>,
    last_input: Vec<[u8; 512]>,
    pub held: HashSet<u32>,
    pub fx: fixtures_tab::State,
    pub fns: functions_tab::State,
    pub vc: console::State,
    pub desk: desk::State,
    pub io_ui: io_tab::State,
    pub mon: monitor::State,
    pub hb: handbook::State,
    pub st: settings_tab::State,
    applied_scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HotkeyTarget {
    Widget(u32),
    Global(usize),
}

impl App {
    pub fn new(cc: &eframe::CreationContext, open: Option<PathBuf>) -> Self {
        let mut settings = Settings::load();
        crate::i18n::set_language(&settings.language);
        theme::apply(&cc.egui_ctx, settings.ui_scale);
        let logo = image::load_from_memory(include_bytes!("../../assets/logo-128.png")).ok().map(|img| {
            let img = img.to_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            cc.egui_ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), egui::TextureOptions::LINEAR)
        });
        let project = Project::default();
        let (engine, control_rx) = Engine::start(Arc::new(project.clone()));
        let library = Library::load();
        if settings.load_qlc_fixtures {
            library.scan_qlc();
        }
        let mut app = App {
            project,
            path: None,
            dirty: false,
            rev: 1,
            pushed_rev: 0,
            engine,
            control_rx,
            settings: settings.clone(),
            tab: Tab::Console,
            library,
            netifs: io::interfaces(),
            updater: Updater::new(),
            update_hidden: false,
            changelog: None,
            report: None,
            message: None,
            pending: None,
            allow_close: false,
            conflicts: Vec::new(),
            logo,
            capture_hotkey: None,
            learn: None,
            last_input: Vec::new(),
            held: HashSet::new(),
            fx: Default::default(),
            fns: Default::default(),
            vc: Default::default(),
            desk: Default::default(),
            io_ui: Default::default(),
            mon: Default::default(),
            hb: Default::default(),
            st: Default::default(),
            applied_scale: settings.ui_scale,
        };
        match settings.last_seen_version.clone() {
            Some(last) if update::is_newer(update::VERSION, &last) => {
                let list = changelog::since(&settings.language, &last);
                if !list.is_empty() {
                    app.changelog = Some(list);
                }
            }
            Some(_) => {}
            None => {
                settings.last_seen_version = Some(update::VERSION.to_string());
                app.settings.last_seen_version = settings.last_seen_version.clone();
                app.settings.save();
            }
        }
        let reopen = app.settings.reopen_after_update.take();
        if reopen.is_some() {
            app.settings.save();
        }
        let target = open.or_else(|| reopen.map(PathBuf::from)).or_else(|| {
            if app.settings.open_last {
                app.settings.recent.first().map(PathBuf::from).filter(|p| p.exists())
            } else {
                None
            }
        });
        if let Some(p) = target {
            app.open_path(&p);
            if p == settings::recovery_path() {
                app.path = None;
                app.dirty = true;
                let _ = std::fs::remove_file(&p);
            }
        }
        if app.settings.auto_update {
            app.updater.check();
        }
        app.sync_engine_settings();
        diag::info(Category::App, format!("Nyrex Magic DMX {} started", update::VERSION));
        app
    }

    pub fn touch(&mut self) {
        self.dirty = true;
        self.rev += 1;
    }

    pub fn sync_engine_settings(&mut self) {
        let port = self.settings.osc_control.then_some(self.settings.osc_control_port);
        let rate = self.settings.engine_rate;
        self.engine.with(|s| {
            s.osc_control_port = port;
            s.rate = rate;
        });
    }

    fn push_project(&mut self) {
        if self.rev != self.pushed_rev {
            self.pushed_rev = self.rev;
            self.engine.set_project(Arc::new(self.project.clone()));
            self.conflicts = conflicts::check(&self.project);
        }
    }

    pub fn set_project(&mut self, p: Project, path: Option<PathBuf>) {
        self.engine.with(|s| {
            s.stop_all();
            s.clear_programmer(None);
            s.bpm = p.bpm;
        });
        self.project = p;
        self.path = path;
        self.dirty = false;
        self.vc.page = 0;
        self.fns.selected = None;
        self.fx.selected = None;
        self.rev += 1;
        self.push_project();
        self.engine.with(|s| s.stop_all());
    }

    pub fn open_path(&mut self, path: &std::path::Path) {
        match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| Project::from_json(&t)) {
            Ok(p) => {
                self.set_project(p, Some(path.to_path_buf()));
                let s = path.to_string_lossy().to_string();
                if path != settings::recovery_path() {
                    self.settings.push_recent(&s);
                    self.settings.save();
                }
                diag::info(Category::File, format!("opened {s}"));
            }
            Err(e) => {
                diag::error(Category::File, format!("{}: {e}", path.display()));
                self.message = Some((t("msg.open_failed"), format!("{}\n\n{e}", path.display())));
            }
        }
    }

    pub fn save(&mut self, force_dialog: bool) -> bool {
        let path = if force_dialog || self.path.is_none() {
            let name = format!("{}.{FILE_EXT}", if self.project.name.is_empty() { "show" } else { &self.project.name });
            match rfd::FileDialog::new().add_filter("Nyrex Magic DMX", &[FILE_EXT]).set_file_name(name).save_file() {
                Some(mut p) => {
                    if p.extension().is_none() {
                        p.set_extension(FILE_EXT);
                    }
                    p
                }
                None => return false,
            }
        } else {
            self.path.clone().unwrap()
        };
        self.project.bpm = self.engine.with(|s| s.bpm);
        if self.project.name == "Untitled" || self.project.name.is_empty() || self.project.name == "Imported from QLC+" {
            if let Some(stem) = path.file_stem() {
                self.project.name = stem.to_string_lossy().to_string();
            }
        }
        match self.project.to_json().and_then(|j| {
            let tmp = path.with_extension("nmdx.tmp");
            std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
        }) {
            Ok(()) => {
                self.path = Some(path.clone());
                self.dirty = false;
                self.settings.push_recent(&path.to_string_lossy());
                self.settings.save();
                diag::info(Category::File, format!("saved {}", path.display()));
                true
            }
            Err(e) => {
                diag::error(Category::File, format!("{}: {e}", path.display()));
                self.message = Some((t("msg.save_failed"), format!("{}\n\n{e}", path.display())));
                false
            }
        }
    }

    fn request(&mut self, p: Pending) {
        if self.dirty {
            self.pending = Some(p);
        } else {
            self.run_pending(p);
        }
    }

    fn run_pending(&mut self, p: Pending) {
        match p {
            Pending::New => self.set_project(Project::default(), None),
            Pending::Open(Some(path)) => self.open_path(&path),
            Pending::Open(None) => {
                if let Some(path) = rfd::FileDialog::new().add_filter("Nyrex Magic DMX", &[FILE_EXT]).pick_file() {
                    self.open_path(&path);
                }
            }
            Pending::Import => self.import_qlc(),
            Pending::Quit => {
                self.allow_close = true;
            }
        }
    }

    pub fn import_qlc(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("QLC+ Workspace", &["qxw"]).pick_file() else { return };
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                self.message = Some((t("msg.import_failed"), e.to_string()));
                return;
            }
        };
        if self.library.qlc_count().is_none() {
            let found = crate::qlc::scan_qxf_dirs(&settings::qlc_fixture_dirs());
            if let Ok(mut s) = self.library.qlc.lock() {
                *s = Some(found);
            }
        }
        let lib = std::cell::RefCell::new(&mut self.library);
        let lookup = |m: &str, mo: &str| lib.borrow_mut().lookup(m, mo);
        match crate::qlc::import_workspace(&text, &lookup) {
            Ok((mut p, rep)) => {
                if let Some(stem) = path.file_stem() {
                    p.name = stem.to_string_lossy().to_string();
                }
                for w in &rep.warnings {
                    diag::warn(Category::Import, w.clone());
                }
                diag::info(Category::Import, format!("imported {}", path.display()));
                self.set_project(p, None);
                self.dirty = true;
                self.report = Some((path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(), rep));
            }
            Err(e) => {
                diag::error(Category::Import, format!("{}: {e}", path.display()));
                self.message = Some((t("msg.import_failed"), e));
            }
        }
    }

    pub fn function_name(&self, id: Option<u32>) -> String {
        id.and_then(|i| self.project.function(i)).map(|f| f.name.clone()).unwrap_or_else(|| t("common.none"))
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.events.clone());
        if let Some(target) = self.capture_hotkey {
            for e in &events {
                if let egui::Event::Key { key, pressed: true, modifiers, .. } = e {
                    if *key == egui::Key::Escape && !modifiers.any() {
                        self.capture_hotkey = None;
                        return;
                    }
                    if matches!(key, egui::Key::Backspace | egui::Key::Delete) && !modifiers.any() {
                        self.set_hotkey(target, None);
                    } else {
                        let h = Hotkey {
                            key: key.name().to_string(),
                            ctrl: modifiers.ctrl || modifiers.command,
                            shift: modifiers.shift,
                            alt: modifiers.alt,
                        };
                        self.set_hotkey(target, Some(h));
                    }
                    self.capture_hotkey = None;
                    return;
                }
            }
            return;
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        for e in &events {
            let egui::Event::Key { key, pressed, modifiers, repeat, .. } = e else { continue };
            if *repeat {
                continue;
            }
            let h = Hotkey {
                key: key.name().to_string(),
                ctrl: modifiers.ctrl || modifiers.command,
                shift: modifiers.shift,
                alt: modifiers.alt,
            };
            if *pressed {
                if let Some(g) = self.project.hotkeys.iter().find(|g| g.hotkey == h).map(|g| g.action) {
                    self.global_action(g);
                    continue;
                }
            }
            let mut hits = Vec::new();
            for (pi, page) in self.project.console.pages.iter().enumerate() {
                for w in &page.widgets {
                    let matches = match &w.hotkey {
                        Some(k) if *pressed => *k == h,
                        Some(k) => k.key == h.key,
                        None => false,
                    };
                    if matches {
                        hits.push((pi, w.id));
                    }
                }
            }
            for (_, id) in hits {
                console::trigger(self, id, *pressed, None);
            }
        }
    }

    pub fn set_hotkey(&mut self, target: HotkeyTarget, h: Option<Hotkey>) {
        match target {
            HotkeyTarget::Widget(id) => {
                for p in self.project.console.pages.iter_mut() {
                    for w in p.widgets.iter_mut() {
                        if w.id == id {
                            w.hotkey = h.clone();
                        }
                    }
                }
            }
            HotkeyTarget::Global(i) => {
                if let Some(h) = h {
                    if let Some(g) = self.project.hotkeys.get_mut(i) {
                        g.hotkey = h;
                    }
                } else if i < self.project.hotkeys.len() {
                    self.project.hotkeys.remove(i);
                }
            }
        }
        self.touch();
    }

    pub fn global_action(&mut self, a: GlobalAction) {
        match a {
            GlobalAction::Blackout => self.engine.with(|s| s.blackout = !s.blackout),
            GlobalAction::StopAll => self.engine.with(|s| s.stop_all()),
            GlobalAction::TapTempo => self.engine.with(|s| s.tap()),
            GlobalAction::NextPage => {
                let n = self.project.console.pages.len().max(1);
                self.vc.page = (self.vc.page + 1) % n;
            }
            GlobalAction::PrevPage => {
                let n = self.project.console.pages.len().max(1);
                self.vc.page = (self.vc.page + n - 1) % n;
            }
            GlobalAction::GrandMasterUp => self.engine.with(|s| s.grand_master = (s.grand_master + 0.05).min(1.0)),
            GlobalAction::GrandMasterDown => self.engine.with(|s| s.grand_master = (s.grand_master - 0.05).max(0.0)),
        }
    }

    fn handle_inputs(&mut self) {
        while let Ok(ev) = self.control_rx.try_recv() {
            let ControlEvent::Osc { path, value } = ev;
            if let Some(id) = self.learn.take() {
                console::set_input(self, id, Some(ExtInput::Osc(path.clone())));
                continue;
            }
            let ids: Vec<u32> = self
                .project
                .console
                .pages
                .iter()
                .flat_map(|p| p.widgets.iter())
                .filter(|w| w.input == Some(ExtInput::Osc(path.clone())))
                .map(|w| w.id)
                .collect();
            for id in ids {
                console::trigger(self, id, value > 0.5, Some(value.clamp(0.0, 1.0)));
            }
        }
        let data = self.engine.input.lock().map(|s| s.data.clone()).unwrap_or_default();
        if self.last_input.len() != data.len() {
            self.last_input = data;
            return;
        }
        let mut changes = Vec::new();
        for (u, (new, old)) in data.iter().zip(self.last_input.iter()).enumerate() {
            for c in 0..512 {
                if new[c] != old[c] {
                    changes.push((u, c as u16 + 1, new[c]));
                }
            }
        }
        self.last_input = data;
        for (u, c, v) in changes {
            if let Some(id) = self.learn.take() {
                console::set_input(self, id, Some(ExtInput::Dmx { universe: u, channel: c }));
                continue;
            }
            let ids: Vec<u32> = self
                .project
                .console
                .pages
                .iter()
                .flat_map(|p| p.widgets.iter())
                .filter(|w| w.input == Some(ExtInput::Dmx { universe: u, channel: c }))
                .map(|w| w.id)
                .collect();
            for id in ids {
                console::trigger(self, id, v > 127, Some(v as f32 / 255.0));
            }
        }
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu")
            .exact_height(26.0)
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin::symmetric(8, 2)))
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    if let Some(l) = &self.logo {
                        ui.add(egui::Image::new(l).fit_to_exact_size(egui::vec2(16.0, 16.0)));
                    }
                    ui.label(RichText::new("Nyrex Magic DMX").strong().size(12.5));
                    ui.add_space(8.0);
                    self.file_menu(ui);
                    self.help_menu(ui);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let update::State::Available(_) | update::State::Downloading { .. } | update::State::Ready { .. } =
                            self.updater.get()
                        {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(t("update.badge")).color(Color32::BLACK).size(12.0))
                                        .fill(theme::ACCENT),
                                )
                                .clicked()
                            {
                                self.update_hidden = false;
                            }
                        }
                    });
                });
            });
        egui::TopBottomPanel::top("tabs")
            .exact_height(32.0)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for tab in Tab::ALL {
                        let sel = self.tab == tab;
                        let label = t(tab.key());
                        let galley = ui.painter().layout_no_wrap(label.clone(), egui::FontId::proportional(13.0), theme::TEXT);
                        let (rect, r) = ui.allocate_exact_size(egui::vec2(galley.size().x + 28.0, 32.0), egui::Sense::click());
                        let p = ui.painter();
                        if sel {
                            p.rect_filled(rect, egui::CornerRadius::ZERO, theme::CARD);
                            p.rect_filled(
                                egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - 2.0), rect.right_bottom()),
                                egui::CornerRadius::ZERO,
                                theme::ACCENT,
                            );
                        } else if r.hovered() {
                            p.rect_filled(rect, egui::CornerRadius::ZERO, theme::CARD.gamma_multiply(0.6));
                        }
                        p.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            label,
                            egui::FontId::proportional(13.0),
                            if sel { Color32::WHITE } else { theme::DIM.lerp_to_gamma(theme::TEXT, 0.5) },
                        );
                        if r.clicked() {
                            self.tab = tab;
                        }
                    }
                });
            });
        egui::TopBottomPanel::top("masters")
            .exact_height(36.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .stroke(egui::Stroke::new(1.0_f32, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| self.master_controls(ui));
            });
    }

    fn help_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(t("menu.help"), |ui| {
            ui.set_min_width(220.0);
            if ui.button(t("menu.handbook")).clicked() {
                ui.close_menu();
                self.tab = Tab::Handbook;
            }
            if ui.button(t("settings.diagnostics")).clicked() {
                ui.close_menu();
                self.tab = Tab::Settings;
                self.st.page = settings_tab::Page::Diagnostics;
            }
            if ui.button(t("updates.check")).clicked() {
                ui.close_menu();
                self.update_hidden = false;
                self.updater.check();
                self.tab = Tab::Settings;
                self.st.page = settings_tab::Page::Updates;
            }
            ui.separator();
            if ui.button(t("settings.about")).clicked() {
                ui.close_menu();
                self.tab = Tab::Settings;
                self.st.page = settings_tab::Page::About;
            }
        });
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(t("menu.file"), |ui| {
            ui.set_min_width(240.0);
            if ui.button(t("menu.new")).clicked() {
                ui.close_menu();
                self.request(Pending::New);
            }
            if ui.button(t("menu.open")).clicked() {
                ui.close_menu();
                self.request(Pending::Open(None));
            }
            ui.menu_button(t("menu.recent"), |ui| {
                let recent = self.settings.recent.clone();
                if recent.is_empty() {
                    ui.label(RichText::new(t("common.none")).color(theme::DIM));
                }
                for r in recent {
                    if ui.button(&r).clicked() {
                        ui.close_menu();
                        self.request(Pending::Open(Some(PathBuf::from(r))));
                    }
                }
            });
            ui.separator();
            if ui.add(egui::Button::new(t("menu.save")).shortcut_text("Ctrl+S")).clicked() {
                ui.close_menu();
                self.save(false);
            }
            if ui.button(t("menu.save_as")).clicked() {
                ui.close_menu();
                self.save(true);
            }
            ui.separator();
            if ui.button(t("menu.import_qxw")).clicked() {
                ui.close_menu();
                self.request(Pending::Import);
            }
            if ui.button(t("menu.import_qxf")).clicked() {
                ui.close_menu();
                fixtures_tab::import_qxf(self);
            }
            ui.separator();
            if ui.button(t("menu.quit")).clicked() {
                ui.close_menu();
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    fn master_controls(&mut self, ui: &mut egui::Ui) {
        let (blackout, mut gm, bpm, beat, running) =
            self.engine.with(|s| (s.blackout, s.grand_master, s.bpm, s.beat_phase(), s.running().iter().filter(|r| !r.releasing).count()));
        let mono = |s: String| RichText::new(s).monospace();
        ui.label(RichText::new("BPM").size(11.0).color(theme::DIM).strong());
        let mut b = bpm;
        if ui.add(egui::DragValue::new(&mut b).range(30.0..=300.0).speed(0.5).fixed_decimals(1)).changed() {
            self.engine.with(|s| s.bpm = b);
            self.project.bpm = b;
        }
        let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
        theme::led(ui.painter(), rect.center(), beat.fract() < 0.15, theme::ACCENT);
        if ui.add(egui::Button::new(t("master.tap")).min_size(egui::vec2(48.0, 24.0))).on_hover_text(t("master.tap_hint")).clicked() {
            self.engine.with(|s| s.tap());
        }
        ui.separator();
        ui.label(RichText::new("GM").size(11.0).color(theme::DIM).strong()).on_hover_text(t("master.gm_hint"));
        let mut g = gm * 100.0;
        ui.spacing_mut().slider_width = 200.0;
        if ui.add(egui::Slider::new(&mut g, 0.0..=100.0).show_value(false)).on_hover_text(t("master.gm_hint")).changed() {
            gm = g / 100.0;
            self.engine.with(|s| s.grand_master = gm);
        }
        ui.label(mono(format!("{:>3.0}%", gm * 100.0)).color(if gm < 0.999 { theme::YELLOW } else { theme::TEXT }));
        ui.separator();
        ui.label(RichText::new(t("master.active")).size(11.0).color(theme::DIM).strong());
        ui.label(mono(format!("{running:>3}")).color(if running > 0 { theme::GREEN } else { theme::DIM }));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new(RichText::new(t("master.stop_all")).strong()).min_size(egui::vec2(92.0, 26.0)))
                .on_hover_text(t("master.stop_all_hint"))
                .clicked()
            {
                self.engine.with(|s| s.stop_all());
            }
            let bo =
                egui::Button::new(RichText::new(t("master.blackout")).strong().color(if blackout { Color32::WHITE } else { theme::TEXT }))
                    .fill(if blackout { theme::RED } else { theme::CARD_HI })
                    .min_size(egui::vec2(92.0, 26.0));
            if ui.add(bo).clicked() {
                self.engine.with(|s| s.blackout = !s.blackout);
            }
        });
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .exact_height(22.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .stroke(egui::Stroke::new(1.0_f32, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (fps, outs, sent, inp) = self.engine.with(|s| (s.fps, s.active_outputs, s.sent_packets, s.input_packets));
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    theme::led(ui.painter(), rect.center(), outs > 0, theme::GREEN);
                    ui.label(
                        RichText::new(tf("status.outputs", &[("n", outs.to_string()), ("p", sent.to_string())]))
                            .size(12.0)
                            .color(theme::DIM),
                    );
                    ui.label(RichText::new(format!("{} {:.0} Hz", t("status.engine"), fps)).size(12.0).color(theme::DIM));
                    if inp > 0 {
                        ui.label(RichText::new(tf("status.inputs", &[("p", inp.to_string())])).size(12.0).color(theme::DIM));
                    }
                    let (errs, warns) = diag::counts();
                    let issues = self.conflicts.iter().filter(|c| c.level != diag::Level::Info).count();
                    if errs + warns + issues > 0 {
                        let txt = tf("status.problems", &[("e", errs.to_string()), ("w", (warns + issues).to_string())]);
                        let col = if errs > 0 { theme::RED } else { theme::YELLOW };
                        if ui
                            .add(egui::Label::new(RichText::new(txt).size(12.0).color(col)).sense(egui::Sense::click()))
                            .on_hover_text(t("status.problems_hint"))
                            .clicked()
                        {
                            self.tab = Tab::Settings;
                            self.st.page = settings_tab::Page::Diagnostics;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("v{}", update::VERSION)).size(12.0).color(theme::DIM));
                        let name = self
                            .path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| t("status.unsaved"));
                        ui.label(RichText::new(format!("{}{}", name, if self.dirty { " •" } else { "" })).size(12.0));
                    });
                });
            });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(p) = self.pending.take() {
            let mut choice = None;
            egui::Modal::new(egui::Id::new("unsaved")).show(ctx, |ui| {
                ui.set_width(380.0);
                ui.heading(t("dlg.unsaved_title"));
                ui.label(t("dlg.unsaved_text"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::primary(t("dlg.save"))).clicked() {
                        choice = Some(0);
                    }
                    if ui.button(t("dlg.discard")).clicked() {
                        choice = Some(1);
                    }
                    if ui.button(t("dlg.cancel")).clicked() {
                        choice = Some(2);
                    }
                });
            });
            match choice {
                Some(0) => {
                    if self.save(false) {
                        self.after_pending(ctx, p);
                    }
                }
                Some(1) => {
                    self.dirty = false;
                    self.after_pending(ctx, p);
                }
                Some(_) => {}
                None => self.pending = Some(p),
            }
        }
        if let Some((title, text)) = self.message.clone() {
            let r = egui::Modal::new(egui::Id::new("msg")).show(ctx, |ui| {
                ui.set_width(420.0);
                ui.heading(title);
                ui.label(text);
                ui.add_space(6.0);
                ui.button(t("dlg.ok")).clicked()
            });
            if r.inner || r.should_close() {
                self.message = None;
            }
        }
        if let Some((name, rep)) = self.report.clone() {
            let r = egui::Modal::new(egui::Id::new("report")).show(ctx, |ui| {
                ui.set_width(560.0);
                ui.heading(tf("import.title", &[("file", name)]));
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for i in &rep.imported {
                        ui.label(RichText::new(i).color(theme::TEXT));
                    }
                    if !rep.warnings.is_empty() {
                        ui.add_space(6.0);
                        theme::section(ui, &t("import.notes"));
                        for w in &rep.warnings {
                            ui.label(RichText::new(w).color(theme::YELLOW));
                        }
                    }
                });
                ui.add_space(6.0);
                theme::note(ui, &t("import.save_hint"));
                ui.button(t("dlg.ok")).clicked()
            });
            if r.inner || r.should_close() {
                self.report = None;
            }
        }
        if let Some(list) = self.changelog.clone() {
            let r = egui::Modal::new(egui::Id::new("changelog")).show(ctx, |ui| {
                ui.set_width(540.0);
                ui.horizontal(|ui| {
                    if let Some(l) = &self.logo {
                        ui.add(egui::Image::new(l).fit_to_exact_size(egui::vec2(36.0, 36.0)));
                    }
                    ui.vertical(|ui| {
                        ui.heading(t("changelog.title"));
                        ui.label(RichText::new(tf("changelog.subtitle", &[("v", update::VERSION.to_string())])).color(theme::DIM));
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    for v in &list {
                        ui.label(RichText::new(format!("v{}  {}", v.version, v.date)).strong());
                        for e in &v.entries {
                            changelog_line(ui, e);
                        }
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(4.0);
                ui.add(theme::primary(t("changelog.close"))).clicked()
            });
            if r.inner || r.should_close() {
                self.changelog = None;
                self.settings.last_seen_version = Some(update::VERSION.to_string());
                self.settings.save();
            }
        }
        self.update_dialog(ctx);
    }

    fn after_pending(&mut self, ctx: &egui::Context, p: Pending) {
        if let Pending::Quit = p {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            self.run_pending(p);
        }
    }

    fn update_dialog(&mut self, ctx: &egui::Context) {
        if self.update_hidden {
            return;
        }
        let state = self.updater.get();
        let release = match &state {
            update::State::Available(r) => {
                if self.settings.skipped_version.as_deref() == Some(r.version.as_str()) {
                    return;
                }
                r.clone()
            }
            update::State::Downloading { release, .. } | update::State::Ready { release, .. } => release.clone(),
            _ => return,
        };
        let mut action = 0;
        egui::Modal::new(egui::Id::new("update")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.horizontal(|ui| {
                if let Some(l) = &self.logo {
                    ui.add(egui::Image::new(l).fit_to_exact_size(egui::vec2(40.0, 40.0)));
                }
                ui.vertical(|ui| {
                    ui.heading(t("update.title"));
                    ui.label(tf("update.text", &[("new", release.version.clone()), ("old", update::VERSION.to_string())]));
                });
            });
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(theme::BG)
                .stroke(egui::Stroke::new(1.0_f32, theme::LINE))
                .corner_radius(theme::R)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.label(RichText::new(t("update.restart_note")).color(theme::ACCENT));
                });
            ui.add_space(6.0);
            match &state {
                update::State::Downloading { done, total, .. } => {
                    let f = if *total > 0 { *done as f32 / *total as f32 } else { 0.0 };
                    ui.add(egui::ProgressBar::new(f).show_percentage().text(format!(
                        "{:.1} / {:.1} MB",
                        *done as f32 / 1e6,
                        *total as f32 / 1e6
                    )));
                    ui.label(RichText::new(t("update.downloading")).color(theme::DIM));
                }
                update::State::Ready { .. } => {
                    ui.label(t("update.installing"));
                    action = 3;
                }
                _ => {
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary(t("update.now"))).clicked() {
                            action = 1;
                        }
                        if ui.button(t("update.later")).clicked() {
                            action = 2;
                        }
                        if ui.button(t("update.skip")).clicked() {
                            action = 4;
                        }
                    });
                    if !release.page.is_empty() {
                        ui.hyperlink_to(t("update.notes"), &release.page);
                    }
                }
            }
        });
        match action {
            1 => self.updater.download(release),
            2 => self.update_hidden = true,
            4 => {
                self.settings.skipped_version = Some(release.version.clone());
                self.settings.save();
                self.update_hidden = true;
            }
            3 => {
                if let update::State::Ready { path, .. } = state {
                    self.install_update(ctx, &path);
                }
            }
            _ => {}
        }
    }

    fn install_update(&mut self, ctx: &egui::Context, path: &std::path::Path) {
        if self.dirty {
            let rec = settings::recovery_path();
            if let Some(d) = rec.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if self.project.to_json().and_then(|j| std::fs::write(&rec, j).map_err(|e| e.to_string())).is_ok() {
                self.settings.reopen_after_update = Some(rec.to_string_lossy().to_string());
            }
        } else if let Some(p) = &self.path {
            self.settings.reopen_after_update = Some(p.to_string_lossy().to_string());
        }
        self.settings.save();
        match update::launch_installer(path) {
            Ok(()) => {
                diag::info(Category::Update, "setup started, closing");
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(e) => {
                diag::error(Category::Update, e.clone());
                self.message = Some((t("update.failed"), e));
                self.updater.state.lock().map(|mut s| *s = update::State::Idle).ok();
            }
        }
    }
}

pub fn changelog_line(ui: &mut egui::Ui, e: &changelog::Entry) {
    let (key, col) = match e.label {
        changelog::Label::New => ("label.new", theme::GREEN),
        changelog::Label::Changed => ("label.changed", theme::BLUE),
        changelog::Label::Fixed => ("label.fixed", theme::ORANGE),
        changelog::Label::Removed => ("label.removed", theme::RED),
    };
    ui.horizontal_top(|ui| {
        let txt = t(key).to_uppercase();
        let galley = ui.painter().layout_no_wrap(txt.clone(), egui::FontId::proportional(11.0), Color32::BLACK);
        let w = galley.size().x + 12.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(w.max(78.0), 17.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, theme::R, col);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, txt, egui::FontId::proportional(11.0), Color32::BLACK);
        ui.add(egui::Label::new(&e.text).wrap());
    });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if (self.applied_scale - self.settings.ui_scale).abs() > 0.001 {
            self.applied_scale = self.settings.ui_scale;
            theme::apply(ctx, self.settings.ui_scale);
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.dirty {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save(false);
        }
        self.handle_keys(ctx);
        self.handle_inputs();
        let title = format!(
            "Nyrex Magic DMX – {}{}",
            self.path
                .as_ref()
                .and_then(|p| p.file_stem())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| self.project.name.clone()),
            if self.dirty { " *" } else { "" }
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        self.top_bar(ctx);
        self.status_bar(ctx);
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::same(8))).show(ctx, |ui| {
            match self.tab {
                Tab::Fixtures => fixtures_tab::show(self, ui),
                Tab::Functions => functions_tab::show(self, ui),
                Tab::Console => console::show(self, ui),
                Tab::Desk => desk::show(self, ui),
                Tab::Io => io_tab::show(self, ui),
                Tab::Monitor => monitor::show(self, ui),
                Tab::Handbook => handbook::show(self, ui),
                Tab::Settings => settings_tab::show(self, ui),
            }
        });
        self.dialogs(ctx);
        self.push_project();
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.settings.save();
    }
}
