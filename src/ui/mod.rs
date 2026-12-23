mod blind;
mod console;
mod controllers;
mod desk;
mod fixtures_tab;
mod functions_tab;
mod handbook;
mod history;
pub mod icons;
mod io_tab;
mod monitor;
mod palettes;
mod remote;
#[cfg(test)]
pub use remote::effective_pin as remote_pin;
mod render3d;
mod session;
mod session_page;
mod settings_tab;
mod show_tab;
mod stage_tab;
pub mod theme;
mod unity;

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
    Show,
    Stage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Settings,
    Handbook,
    About,
    Versions,
    History,
    Unity,
}

impl Tab {
    pub const ALL: [Tab; 8] = [Tab::Fixtures, Tab::Functions, Tab::Console, Tab::Desk, Tab::Io, Tab::Monitor, Tab::Show, Tab::Stage];
    fn key(self) -> &'static str {
        match self {
            Tab::Fixtures => "tab.fixtures",
            Tab::Functions => "tab.functions",
            Tab::Console => "tab.console",
            Tab::Desk => "tab.desk",
            Tab::Io => "tab.io",
            Tab::Monitor => "tab.monitor",
            Tab::Show => "tab.show",
            Tab::Stage => "tab.stage",
        }
    }
    fn tip(self) -> &'static str {
        match self {
            Tab::Fixtures => "tab.fixtures_tip",
            Tab::Functions => "tab.functions_tip",
            Tab::Console => "tab.console_tip",
            Tab::Desk => "tab.desk_tip",
            Tab::Io => "tab.io_tip",
            Tab::Monitor => "tab.monitor_tip",
            Tab::Show => "tab.show_tip",
            Tab::Stage => "tab.stage_tip",
        }
    }
}

pub enum Pending {
    New,
    Open(Option<PathBuf>),
    Quit,
    Import,
    Restore(PathBuf),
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
    pub overlay: Option<Overlay>,
    pub library: Library,
    pub netifs: Vec<NetIf>,
    pub updater: Updater,
    update_hidden: bool,
    changelog: Option<Vec<changelog::Version>>,
    pub report: Option<(String, ImportReport)>,
    pub message: Option<(String, String)>,
    crash_toast: Option<String>,
    crash_dialog: Option<(Option<std::path::PathBuf>, String)>,
    test_crash: bool,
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
    pub pal_ui: palettes::State,
    pub remote: remote::State,
    pub io_ui: io_tab::State,
    pub mon: monitor::State,
    pub hb: handbook::State,
    pub st: settings_tab::State,
    pub show_ui: show_tab::State,
    pub stage_ui: stage_tab::State,
    pub audio_lib: crate::audio::Library,
    pub player: crate::audio::Player,
    applied_scale: f32,
    last_poll: f64,
    fullscreen: bool,
    applied_fullscreen: bool,
    bar_hidden: bool,
    last_bg_check: f64,
    pub midi: crate::midi::Midi,
    midi_edge: std::collections::HashMap<(u8, u8), bool>,
    midi_leds: std::collections::HashMap<(u8, u8), u8>,
    title: String,
    pub base: Arc<Project>,
    committed_rev: u64,
    last_commit: std::time::Instant,
    press: u64,
    pressing: bool,
    pub history: crate::history::History,
    pub hist_ui: history::State,
    versions: crate::versions::Store,
    saved_rev: u64,
    last_autosave: std::time::Instant,
    pub recover: Option<crate::versions::Marker>,
    pub blind: Option<Box<blind::Blind>>,
    pub ses: session::State,
    pub unity_ui: unity::State,
    notices: Vec<(String, std::time::Instant)>,
    last_moving: std::time::Instant,
    last_look: u64,
    want_blind: bool,
    behind: bool,
    drop_blind: bool,
    blind_fade: f32,
    blind_ask: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HotkeyTarget {
    Widget(u32),
    Global(usize),
}

impl App {
    pub fn new(cc: &eframe::CreationContext, open: Option<PathBuf>) -> Self {
        crate::perf::attach(&cc.egui_ctx);
        let mut settings = Settings::load();
        crate::i18n::set_language(&settings.language);
        theme::set_mode(settings.theme.index());
        theme::apply(&cc.egui_ctx, settings.ui_scale);
        theme::setup_fonts(&cc.egui_ctx, &settings.language);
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
            overlay: None,
            library,
            netifs: io::interfaces(),
            updater: Updater::new(),
            update_hidden: settings.update_action != crate::settings::UpdateAction::Ask,
            changelog: None,
            report: None,
            message: None,
            crash_toast: None,
            crash_dialog: crate::crash::unseen().map(|(p, t)| (Some(p), t)),
            test_crash: std::env::var("NMDX_TEST_CRASH").is_ok(),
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
            pal_ui: Default::default(),
            remote: Default::default(),
            io_ui: Default::default(),
            mon: Default::default(),
            hb: Default::default(),
            st: Default::default(),
            show_ui: Default::default(),
            stage_ui: Default::default(),
            audio_lib: Default::default(),
            player: Default::default(),
            applied_scale: settings.ui_scale,
            last_poll: 0.0,
            fullscreen: false,
            applied_fullscreen: false,
            bar_hidden: false,
            last_bg_check: 0.0,
            midi: crate::midi::Midi::new(),
            midi_edge: Default::default(),
            midi_leds: Default::default(),
            title: String::new(),
            base: Arc::new(Project::default()),
            committed_rev: 0,
            last_commit: std::time::Instant::now(),
            press: 0,
            pressing: false,
            history: Default::default(),
            hist_ui: Default::default(),
            versions: crate::versions::Store::start(),
            saved_rev: 0,
            last_autosave: std::time::Instant::now(),
            recover: crate::versions::take_marker(),
            blind: None,
            ses: Default::default(),
            unity_ui: Default::default(),
            notices: Vec::new(),
            last_moving: std::time::Instant::now(),
            last_look: 0,
            want_blind: false,
            behind: false,
            drop_blind: false,
            blind_fade: 2.0,
            blind_ask: false,
        };
        let names = app.settings.midi_inputs.clone();
        if !names.is_empty() {
            app.midi.connect(&names, app.settings.midi_feedback);
        }
        match settings.last_seen_version.clone() {
            Some(last) if update::is_newer(update::VERSION, &last) => {
                let list = changelog::since(&settings.language, &last);
                if !list.is_empty() && settings.show_whats_new {
                    app.changelog = Some(list);
                } else {
                    app.settings.last_seen_version = Some(update::VERSION.to_string());
                    app.settings.save();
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
                app.recover = None;
                let _ = std::fs::remove_file(&p);
            }
        }
        let now = diag::now_secs();
        if app.settings.update_check.due(app.settings.last_update_check, now) {
            app.settings.last_update_check = now;
            app.settings.save();
            app.updater.check();
        }
        #[cfg(debug_assertions)]
        if let Ok(v) = std::env::var("NMDX_FAKE_UPDATE") {
            app.updater
                .state
                .lock()
                .map(|mut s| {
                    *s = update::State::Available(update::Release {
                        version: v,
                        body: String::new(),
                        page: "https://github.com/MarlonXDev/Nyrex-Magic-DMX/releases".into(),
                        setup_url: String::new(),
                        setup_name: String::new(),
                        setup_size: 0,
                        sums_url: None,
                    })
                })
                .ok();
        }
        app.sync_engine_settings();
        session::resume(&mut app);
        diag::info(Category::App, format!("Nyrex Magic DMX {} started", update::VERSION));
        app
    }

    pub fn touch(&mut self) {
        self.dirty = true;
        self.rev += 1;
    }

    pub fn notice(&mut self, text: String) {
        self.notices.retain(|n| n.0 != text);
        self.notices.push((text, std::time::Instant::now()));
    }

    pub fn author(&self) -> crate::history::Author {
        let (id, name, color) = self.ses.me(&self.settings);
        crate::history::Author { id, name, color }
    }

    fn commit(&mut self, force: bool) {
        if self.rev == self.committed_rev || (!force && self.last_commit.elapsed().as_millis() < 80) {
            return;
        }
        self.last_commit = std::time::Instant::now();
        self.committed_rev = self.rev;
        if crate::patch::soft_values(&self.base) != crate::patch::soft_values(&self.project) {
            crate::patch::copy_soft(&self.project, Arc::make_mut(&mut self.base));
        }
        let fwd = crate::patch::diff_project(&self.base, &self.project);
        if fwd.is_empty() {
            return;
        }
        if let Some(allowed) = session::filter_own(self, &fwd) {
            let mut p = (*self.base).clone();
            crate::patch::apply_project(&mut p, &allowed);
            p.next_id = self.project.next_id;
            self.project = p;
            self.rev += 1;
            self.committed_rev = self.rev;
            self.notice(t("ses.not_allowed"));
            if allowed.is_empty() {
                self.fix_selection();
                return;
            }
            return self.record(allowed);
        }
        self.record(fwd);
    }

    fn record(&mut self, fwd: Vec<crate::patch::Op>) {
        let back = crate::patch::diff_project(&self.project, &self.base);
        let me = self.author();
        self.history.record(me, &self.base, &self.project, fwd.clone(), back, if self.pressing { self.press } else { 0 });
        self.base = Arc::new(self.project.clone());
        session::share_ops(self, 0, fwd);
    }

    pub fn commit_now(&mut self) {
        self.commit(true);
    }

    pub fn adopt(&mut self) {
        self.fix_selection();
        let fwd = crate::patch::diff_project(&self.base, &self.project);
        self.base = Arc::new(self.project.clone());
        self.dirty = true;
        self.rev += 1;
        self.committed_rev = self.rev;
        session::share_ops(self, 0, fwd);
    }

    pub fn undo(&mut self, redo: bool) {
        self.commit_now();
        let me = self.author().id;
        let ok = if redo { self.history.redo(me, &mut self.project) } else { self.history.undo(me, &mut self.project) };
        if ok {
            self.adopt();
        }
    }

    pub fn can_undo(&self, redo: bool) -> bool {
        let me = self.ses.me_id();
        if redo {
            self.history.can_redo(me)
        } else {
            self.history.can_undo(me) || self.rev != self.committed_rev
        }
    }

    pub fn fix_selection(&mut self) {
        self.vc.page = self.vc.page.min(self.project.console.pages.len().saturating_sub(1));
        console::after_change(self);
        show_tab::after_change(self);
        if let Some(id) = self.fns.selected {
            if self.project.function(id).is_none() {
                self.fns.selected = None;
            }
        }
        if let Some(id) = self.fx.selected {
            if self.project.fixture(id).is_none() {
                self.fx.selected = None;
            }
        }
    }

    fn autosave(&mut self) {
        while let Ok(r) = self.versions.done.try_recv() {
            if let Err(e) = r {
                diag::error(Category::File, format!("autosave: {e}"));
            }
            self.hist_ui.refresh();
        }
        let every = self.settings.autosave_minutes;
        if every == 0 || self.ses.is_guest() || !self.dirty || self.rev == self.saved_rev {
            return;
        }
        if self.last_autosave.elapsed().as_secs() < every as u64 * 60 {
            return;
        }
        self.write_version(crate::versions::Kind::Auto);
    }

    pub fn write_version(&mut self, kind: crate::versions::Kind) {
        if self.ses.is_guest() {
            return;
        }
        self.saved_rev = self.rev;
        self.last_autosave = std::time::Instant::now();
        self.versions.save(Arc::new(self.project.clone()), self.path.clone(), kind);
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
            self.conflicts = if self.ses.is_guest() { Vec::new() } else { conflicts::check(&self.project) };
            crate::perf::watch_inputs(
                self.learn.is_some()
                    || self
                        .project
                        .console
                        .pages
                        .iter()
                        .flat_map(|p| p.widgets.iter())
                        .any(|w| matches!(w.input, Some(ExtInput::Dmx { .. }))),
            );
        }
    }

    pub fn set_project(&mut self, p: Project, path: Option<PathBuf>) {
        blind::discard(self);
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
        self.show_ui.reset();
        self.stage_ui.selected = None;
        self.rev += 1;
        self.push_project();
        self.engine.with(|s| s.stop_all());
        self.history.clear();
        self.base = Arc::new(self.project.clone());
        self.committed_rev = self.rev;
        self.saved_rev = self.rev;
        self.last_autosave = std::time::Instant::now();
        session::project_replaced(self);
    }

    pub fn open_path(&mut self, path: &std::path::Path) {
        let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
        if ext == crate::fixtures::FIXTURE_EXT || ext == "qxf" {
            let msg = match self.library.import_qxf(path) {
                Ok(d) => tf("fixtures.imported", &[("list", d.key())]),
                Err(e) => format!("{}\n\n{e}", path.display()),
            };
            self.message = Some((t("fixtures.import_file"), msg));
            self.tab = Tab::Fixtures;
            return;
        }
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
        if self.ses.is_guest() {
            self.notice(t("ses.host_saves"));
            return false;
        }
        if self.blind.is_some() {
            return self.with_live(|a| a.save(force_dialog));
        }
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
                self.write_version(crate::versions::Kind::Saved);
                self.versions.clean();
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

    pub fn request(&mut self, p: Pending) {
        if self.ses.is_guest() && !matches!(p, Pending::Quit) {
            self.notice(t("ses.leave_first"));
            return;
        }
        let dirty = self.with_live(|a| a.dirty) || self.blind.is_some();
        if dirty && !self.ses.is_guest() {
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
            Pending::Restore(file) => self.restore_version(&file),
            Pending::Quit => {
                self.allow_close = true;
            }
        }
    }

    pub fn restore_version(&mut self, file: &std::path::Path) {
        match std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|t| Project::from_json(&t)) {
            Ok(p) => {
                self.write_version(crate::versions::Kind::Before);
                let path = self.path.clone();
                self.set_project(p, path);
                self.dirty = true;
                self.overlay = None;
                diag::info(Category::File, "an earlier version was restored");
            }
            Err(e) => self.message = Some((t("msg.open_failed"), e)),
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
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.overlay = if self.overlay == Some(Overlay::Handbook) { None } else { Some(Overlay::Handbook) };
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
            self.overlay = Some(Overlay::Settings);
        }
        if self.overlay.is_some() || ctx.wants_keyboard_input() {
            return;
        }
        let cmd = egui::Modifiers::COMMAND;
        if ctx.input_mut(|i| i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::Z) || i.consume_key(cmd, egui::Key::Y)) {
            self.undo(true);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Z)) {
            self.undo(false);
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
        let live = matches!(
            a,
            GlobalAction::Blackout
                | GlobalAction::StopAll
                | GlobalAction::GrandMasterUp
                | GlobalAction::GrandMasterDown
                | GlobalAction::GrandMasterFull
                | GlobalAction::GrandMasterOff
        );
        if live && self.blind.is_some() {
            return self.with_live(|x| x.global_action(a));
        }
        match a {
            GlobalAction::Blackout => self.engine.with(|s| s.blackout = !s.blackout),
            GlobalAction::StopAll => {
                self.engine.with(|s| s.stop_all());
                console::release_all_presets(self);
            }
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
            GlobalAction::GrandMasterFull => self.engine.with(|s| s.grand_master = 1.0),
            GlobalAction::GrandMasterOff => self.engine.with(|s| s.grand_master = 0.0),
            GlobalAction::BpmUp | GlobalAction::BpmDown => {
                let d = if a == GlobalAction::BpmUp { 1.0 } else { -1.0 };
                let b = self.engine.with(|s| {
                    s.bpm = (s.bpm + d).clamp(30.0, 300.0);
                    s.bpm
                });
                self.project.bpm = b;
            }
            GlobalAction::StopLast => self.engine.with(|s| s.stop_last()),
            GlobalAction::CueGo => console::global_go(self, 1),
            GlobalAction::CueBack => console::global_go(self, -1),
            GlobalAction::ReleaseDesk => {
                console::release_all_presets(self);
                self.engine.with(|s| s.clear_programmer(None));
            }
            GlobalAction::ToggleEdit => {
                self.tab = Tab::Console;
                self.vc.edit = !self.vc.edit;
            }
            GlobalAction::Page1 | GlobalAction::Page2 | GlobalAction::Page3 | GlobalAction::Page4 | GlobalAction::Page5 => {
                let i = match a {
                    GlobalAction::Page1 => 0,
                    GlobalAction::Page2 => 1,
                    GlobalAction::Page3 => 2,
                    GlobalAction::Page4 => 3,
                    _ => 4,
                };
                if i < self.project.console.pages.len() {
                    self.vc.page = i;
                    self.tab = Tab::Console;
                }
            }
            GlobalAction::TabFixtures => self.tab = Tab::Fixtures,
            GlobalAction::TabFunctions => self.tab = Tab::Functions,
            GlobalAction::TabConsole => self.tab = Tab::Console,
            GlobalAction::TabDesk => self.tab = Tab::Desk,
            GlobalAction::TabIo => self.tab = Tab::Io,
            GlobalAction::TabMonitor => self.tab = Tab::Monitor,
            GlobalAction::TabShow => self.tab = Tab::Show,
            GlobalAction::TabStage => self.tab = Tab::Stage,
            GlobalAction::StageWindow => self.stage_ui.window = !self.stage_ui.window,
            GlobalAction::Fullscreen => self.fullscreen = !self.fullscreen,
        }
    }

    pub fn reconnect_midi(&mut self) {
        let names = self.settings.midi_inputs.clone();
        self.midi.connect(&names, self.settings.midi_feedback);
        self.midi_leds.clear();
    }

    fn handle_midi(&mut self) {
        while let Ok(m) = self.midi.rx.try_recv() {
            let (input, pressed, value, is_note) = match m {
                crate::midi::MidiMsg::Note { channel, note, velocity } => {
                    (ExtInput::Midi { channel, kind: MidiKind::Note, number: note }, velocity > 0, velocity as f32 / 127.0, true)
                }
                crate::midi::MidiMsg::Cc { channel, cc, value } => {
                    (ExtInput::Midi { channel, kind: MidiKind::Cc, number: cc }, value >= 64, value as f32 / 127.0, false)
                }
            };
            if let Some(id) = self.learn {
                if pressed || !is_note {
                    self.learn = None;
                    console::set_input(self, id, Some(input));
                }
                continue;
            }
            let hits: Vec<(u32, bool)> = self
                .project
                .console
                .pages
                .iter()
                .flat_map(|p| p.widgets.iter())
                .filter(|w| w.input.as_ref() == Some(&input))
                .map(|w| (w.id, matches!(w.kind, WidgetKind::Slider { .. })))
                .collect();
            let key = match input {
                ExtInput::Midi { channel, number, kind } => (channel | if kind == MidiKind::Cc { 0x80 } else { 0 }, number),
                _ => (0, 0),
            };
            let was = self.midi_edge.insert(key, pressed).unwrap_or(false);
            for (id, slider) in hits {
                if slider && !is_note {
                    console::trigger(self, id, pressed, Some(value));
                } else if is_note || was != pressed {
                    console::trigger(self, id, pressed, None);
                }
            }
        }
    }

    fn midi_feedback(&mut self) {
        if !self.settings.midi_feedback || !self.midi.has_feedback() {
            return;
        }
        let running: HashSet<u32> = self.engine.with(|s| s.running().into_iter().filter(|r| !r.releasing).map(|r| r.fid).collect());
        let blackout = self.engine.with(|s| s.blackout);
        let mut sends = Vec::new();
        for w in self.project.console.pages.iter().flat_map(|p| p.widgets.iter()) {
            let Some(ExtInput::Midi { channel, kind: MidiKind::Note, number }) = w.input else { continue };
            let on = console::widget_active(self, w, &running, blackout);
            let vel = if on { 127u8 } else { 0 };
            if self.midi_leds.get(&(channel, number)) != Some(&vel) {
                sends.push((channel, number, vel));
            }
        }
        for (c, n, v) in sends {
            self.midi_leds.insert((c, n), v);
            self.midi.send(&[0x90 | (c & 0x0f), n, v]);
        }
    }

    fn handle_inputs(&mut self) {
        self.handle_midi();
        self.midi_feedback();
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

    fn poll(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if now - self.last_poll < 1.0 {
            return;
        }
        self.last_poll = now;
        let req = settings::open_request_path();
        if let Ok(text) = std::fs::read_to_string(&req) {
            let _ = std::fs::remove_file(&req);
            let p = PathBuf::from(text.trim());
            if p.exists() {
                self.request(Pending::Open(Some(p)));
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn background_check(&mut self, ctx: &egui::Context) {
        if !self.settings.check_while_running || self.settings.update_check == crate::settings::UpdateCheck::Never {
            return;
        }
        let now = ctx.input(|i| i.time);
        if now - self.last_bg_check < 900.0 {
            return;
        }
        self.last_bg_check = now;
        if now < 60.0 {
            return;
        }
        if !matches!(self.updater.get(), update::State::Available(_) | update::State::Downloading { .. } | update::State::Ready { .. }) {
            self.update_hidden = true;
        }
        self.settings.last_update_check = diag::now_secs();
        self.settings.save();
        self.updater.check_quiet();
    }

    fn update_bar(&mut self, ctx: &egui::Context) {
        if self.bar_hidden {
            return;
        }
        let state = self.updater.get();
        let on_close = self.settings.update_action == crate::settings::UpdateAction::OnClose;
        let (text, button, progress, page) = match &state {
            update::State::Available(r) => {
                if self.settings.skipped_version.as_deref() == Some(r.version.as_str()) {
                    return;
                }
                (tf("bar.available", &[("v", r.version.clone())]), Some(t("bar.update_now")), None, r.page.clone())
            }
            update::State::Downloading { release, done, total } => {
                let f = if *total > 0 { *done as f32 / *total as f32 } else { 0.0 };
                (
                    tf("bar.downloading", &[("v", release.version.clone()), ("p", format!("{:.0}", f * 100.0))]),
                    None,
                    Some(f),
                    release.page.clone(),
                )
            }
            update::State::Ready { release, .. } if on_close => {
                (tf("bar.ready_close", &[("v", release.version.clone())]), Some(t("bar.install_now")), None, release.page.clone())
            }
            update::State::Ready { release, .. } => {
                (tf("bar.installing", &[("v", release.version.clone())]), None, None, release.page.clone())
            }
            _ => return,
        };
        let bar = Color32::from_rgb(88, 54, 160);
        let mut action = 0;
        egui::TopBottomPanel::top("update_bar").exact_height(32.0).frame(egui::Frame::new().fill(bar)).show(ctx, |ui| {
            let rect = ui.max_rect();
            let p = ui.painter().clone();
            let font = egui::FontId::proportional(13.0);
            let text_w = p.layout_no_wrap(text.clone(), font.clone(), Color32::WHITE).size().x;
            let bfont = egui::FontId::proportional(12.5);
            let b1 = button.clone().map(|b| (b.clone(), p.layout_no_wrap(b, bfont.clone(), bar).size().x + 24.0));
            let notes = t("bar.notes");
            let b2w = p.layout_no_wrap(notes.clone(), bfont.clone(), Color32::WHITE).size().x + 24.0;
            let total = text_w + 16.0 + b1.as_ref().map(|b| b.1 + 8.0).unwrap_or(0.0) + if page.is_empty() { 0.0 } else { b2w };
            let mut x = rect.center().x - total / 2.0;
            p.text(egui::pos2(x, rect.center().y), Align2::LEFT_CENTER, &text, font, Color32::WHITE);
            x += text_w + 16.0;
            if let Some((label, w)) = b1 {
                let br = egui::Rect::from_min_size(egui::pos2(x, rect.center().y - 11.0), egui::vec2(w, 22.0));
                let r = ui.interact(br, egui::Id::new("bar_b1"), egui::Sense::click());
                p.rect_filled(br, theme::R, if r.hovered() { Color32::from_rgb(235, 228, 255) } else { Color32::WHITE });
                p.text(br.center(), Align2::CENTER_CENTER, label, bfont.clone(), bar);
                if r.clicked() {
                    action = 1;
                }
                x += w + 8.0;
            }
            if !page.is_empty() {
                let br = egui::Rect::from_min_size(egui::pos2(x, rect.center().y - 11.0), egui::vec2(b2w, 22.0));
                let r = ui.interact(br, egui::Id::new("bar_b2"), egui::Sense::click());
                p.rect_stroke(
                    br,
                    theme::R,
                    egui::Stroke::new(1.0_f32, if r.hovered() { Color32::WHITE } else { Color32::from_white_alpha(150) }),
                    egui::StrokeKind::Inside,
                );
                p.text(br.center(), Align2::CENTER_CENTER, notes, bfont, Color32::WHITE);
                if r.clicked() {
                    let _ = open::that(&page);
                }
            }
            let xr = egui::Rect::from_center_size(rect.right_center() - egui::vec2(20.0, 0.0), egui::vec2(24.0, 24.0));
            let xresp = ui.interact(xr, egui::Id::new("bar_x"), egui::Sense::click());
            if xresp.hovered() {
                p.rect_filled(xr, theme::R, Color32::from_white_alpha(30));
            }
            for (a, b) in [(egui::vec2(-5.0, -5.0), egui::vec2(5.0, 5.0)), (egui::vec2(-5.0, 5.0), egui::vec2(5.0, -5.0))] {
                p.line_segment([xr.center() + a, xr.center() + b], egui::Stroke::new(1.5_f32, Color32::WHITE));
            }
            if xresp.on_hover_text(t("bar.later")).clicked() {
                action = 2;
            }
            if let Some(f) = progress {
                let pr = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.bottom() - 2.0), egui::vec2(rect.width() * f, 2.0));
                p.rect_filled(pr, egui::CornerRadius::ZERO, Color32::WHITE);
            }
        });
        match action {
            1 => {
                self.settings.skipped_version = None;
                self.update_hidden = false;
                if let update::State::Available(r) = state {
                    self.updater.download(r);
                }
            }
            2 => self.bar_hidden = true,
            _ => {}
        }
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("tabs")
            .exact_height(34.0)
            .frame(egui::Frame::new().fill(theme::BG()).inner_margin(egui::Margin { left: 4, right: 8, top: 0, bottom: 0 }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    self.file_menu(ui);
                    self.help_menu(ui);
                    ui.add_space(6.0);
                    let (sep, _) = ui.allocate_exact_size(egui::vec2(1.0, 20.0), egui::Sense::hover());
                    ui.painter().rect_filled(sep, egui::CornerRadius::ZERO, theme::LINE());
                    ui.add_space(6.0);
                    for tab in Tab::ALL {
                        let sel = self.tab == tab;
                        let label = t(tab.key());
                        let galley = ui.painter().layout_no_wrap(label.clone(), egui::FontId::proportional(13.0), theme::TEXT());
                        let (rect, r) = ui.allocate_exact_size(egui::vec2(galley.size().x + 28.0, 34.0), egui::Sense::click());
                        let p = ui.painter();
                        if sel {
                            p.rect_filled(rect, egui::CornerRadius::ZERO, theme::PANEL());
                            p.rect_filled(
                                egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - 2.0), rect.right_bottom()),
                                egui::CornerRadius::ZERO,
                                theme::ACCENT(),
                            );
                        } else if r.hovered() {
                            p.rect_filled(rect, egui::CornerRadius::ZERO, theme::CARD());
                        }
                        p.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            label,
                            egui::FontId::proportional(13.0),
                            if sel { theme::STRONG() } else { theme::DIM().lerp_to_gamma(theme::TEXT(), 0.5) },
                        );
                        self.ses.tab_marks(ui.painter(), rect, tab as u8);
                        let r = theme::tip(r, &t(tab.key()), &t(tab.tip()));
                        if r.clicked() {
                            self.tab = tab;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        session::badge(self, ui);
                        ui.add_space(8.0);
                        let state = self.updater.get();
                        let label = match &state {
                            update::State::Available(_) => Some(t("update.badge")),
                            update::State::Downloading { .. } => Some(t("update.badge_downloading")),
                            update::State::Ready { .. } if self.settings.update_action == crate::settings::UpdateAction::OnClose => {
                                Some(t("update.badge_on_close"))
                            }
                            update::State::Ready { .. } => Some(t("update.badge")),
                            _ => None,
                        };
                        if let Some(l) = label.filter(|_| self.bar_hidden) {
                            if ui
                                .add(egui::Button::new(RichText::new(l).color(Color32::BLACK).size(12.0)).fill(theme::ACCENT()))
                                .on_hover_text(t("update.badge_tip"))
                                .clicked()
                            {
                                self.bar_hidden = false;
                                self.settings.skipped_version = None;
                            }
                        }
                    });
                });
            });
        egui::TopBottomPanel::top("masters")
            .exact_height(36.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL())
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .stroke(egui::Stroke::new(1.0_f32, theme::LINE())),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| self.master_controls(ui));
            });
        blind::bar(self, ctx);
        session::bar(self, ctx);
    }

    fn menu_header(ui: &mut egui::Ui, text: &str, open: bool) -> egui::Response {
        let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), theme::TEXT());
        let (rect, r) = ui.allocate_exact_size(egui::vec2(galley.size().x + 22.0, 34.0), egui::Sense::click());
        if open {
            ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, theme::CARD_HI());
        } else if r.hovered() {
            ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, theme::CARD());
        }
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(13.0),
            if open || r.hovered() { theme::STRONG() } else { theme::TEXT() },
        );
        r
    }

    fn popup_menu(ui: &mut egui::Ui, id: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) {
        let pid = ui.make_persistent_id(id);
        let open = ui.memory(|m| m.is_popup_open(pid));
        let r = Self::menu_header(ui, title, open);
        if r.clicked() {
            ui.memory_mut(|m| m.toggle_popup(pid));
        } else if r.hovered() && !open && ui.memory(|m| m.any_popup_open()) {
            let ours = ["file_menu", "help_menu"].iter().any(|k| ui.memory(|m| m.is_popup_open(ui.make_persistent_id(*k))));
            if ours {
                ui.memory_mut(|m| m.open_popup(pid));
            }
        }
        egui::popup::popup_below_widget(ui, pid, &r, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(260.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui);
        });
    }

    fn menu_row(ui: &mut egui::Ui, text: &str, shortcut: &str, hover: Option<&str>) -> bool {
        let w = ui.available_width().max(260.0);
        let (rect, r) = ui.allocate_exact_size(egui::vec2(w, 26.0), egui::Sense::click());
        let hot = r.hovered();
        if hot {
            ui.painter().rect_filled(rect, theme::R, theme::ACCENT_DIM());
        }
        ui.painter().text(
            rect.left_center() + egui::vec2(10.0, 0.0),
            Align2::LEFT_CENTER,
            text,
            egui::FontId::proportional(13.0),
            if hot { theme::STRONG() } else { theme::TEXT() },
        );
        if !shortcut.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(10.0, 0.0),
                Align2::RIGHT_CENTER,
                shortcut,
                egui::FontId::proportional(12.0),
                if hot { theme::TEXT() } else { theme::DIM() },
            );
        }
        let r = match hover {
            Some(h) => r.on_hover_text(h),
            None => r,
        };
        r.clicked()
    }

    fn menu_item(ui: &mut egui::Ui, text: String, shortcut: &str) -> bool {
        Self::menu_row(ui, &text, shortcut, None)
    }

    fn menu_sep(ui: &mut egui::Ui) {
        ui.add_space(3.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(r, egui::CornerRadius::ZERO, theme::LINE());
        ui.add_space(3.0);
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        let mut action: Option<u8> = None;
        let mut recent_pick: Option<String> = None;
        let recent = self.settings.recent.clone();
        Self::popup_menu(ui, "file_menu", &t("menu.file"), |ui| {
            if Self::menu_item(ui, t("menu.new"), "Ctrl+N") {
                action = Some(0);
            }
            if Self::menu_item(ui, t("menu.open"), "Ctrl+O") {
                action = Some(1);
            }
            if !recent.is_empty() {
                Self::menu_sep(ui);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new(t("menu.recent").to_uppercase()).size(10.5).color(theme::DIM()));
                });
                ui.add_space(2.0);
                for r in recent.iter().take(6) {
                    let name = std::path::Path::new(r).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| r.clone());
                    if Self::menu_row(ui, &name, "", Some(r)) {
                        recent_pick = Some(r.clone());
                    }
                }
            }
            Self::menu_sep(ui);
            if Self::menu_item(ui, t("menu.save"), "Ctrl+S") {
                action = Some(2);
            }
            if Self::menu_item(ui, t("menu.save_as"), "Ctrl+Shift+S") {
                action = Some(3);
            }
            if Self::menu_item(ui, t("menu.versions"), "") {
                action = Some(7);
            }
            if Self::menu_item(ui, t("menu.history"), "") {
                action = Some(8);
            }
            Self::menu_sep(ui);
            if Self::menu_item(ui, t("menu.import_qxw"), "") {
                action = Some(4);
            }
            if Self::menu_item(ui, t("menu.import_unity"), "") {
                action = Some(9);
            }
            Self::menu_sep(ui);
            let label = if self.stage_ui.window { t("menu.stage_window_close") } else { t("menu.stage_window") };
            if Self::menu_item(ui, label, "Shift+F9") {
                self.stage_ui.window = !self.stage_ui.window;
                ui.close_menu();
            }
            Self::menu_sep(ui);
            if Self::menu_item(ui, t("menu.settings"), "Ctrl+,") {
                action = Some(5);
            }
            Self::menu_sep(ui);
            if Self::menu_item(ui, t("menu.quit"), "Alt+F4") {
                action = Some(6);
            }
        });
        if let Some(r) = recent_pick {
            self.request(Pending::Open(Some(PathBuf::from(r))));
        }
        match action {
            Some(0) => self.request(Pending::New),
            Some(1) => self.request(Pending::Open(None)),
            Some(2) => {
                self.save(false);
            }
            Some(3) => {
                self.save(true);
            }
            Some(4) => self.request(Pending::Import),
            Some(5) => self.overlay = Some(Overlay::Settings),
            Some(6) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
            Some(7) if self.ses.is_guest() => self.notice(t("ses.host_saves")),
            Some(7) => {
                self.hist_ui.refresh();
                self.overlay = Some(Overlay::Versions);
            }
            Some(8) => self.overlay = Some(Overlay::History),
            Some(9) => self.overlay = Some(Overlay::Unity),
            _ => {}
        }
    }

    fn help_menu(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        Self::popup_menu(ui, "help_menu", &t("menu.help"), |ui| {
            if Self::menu_item(ui, t("menu.handbook"), "F1") {
                action = Some(Overlay::Handbook);
            }
            Self::menu_sep(ui);
            if Self::menu_item(ui, t("menu.about"), "") {
                action = Some(Overlay::About);
            }
        });
        if action.is_some() {
            self.overlay = action;
        }
    }

    fn overlays(&mut self, ctx: &egui::Context) {
        let Some(o) = self.overlay else { return };
        let screen = ctx.screen_rect().size();
        let (title, size) = match o {
            Overlay::Settings => (
                t("menu.settings").trim_end_matches(['…', '.']).to_string(),
                egui::vec2(980.0f32.min(screen.x - 80.0), 660.0f32.min(screen.y - 80.0)),
            ),
            Overlay::Handbook => (t("menu.handbook"), egui::vec2(1120.0f32.min(screen.x - 80.0), 760.0f32.min(screen.y - 80.0))),
            Overlay::About => (t("menu.about"), egui::vec2(560.0, 330.0)),
            Overlay::Versions => (t("ver.title"), egui::vec2(760.0f32.min(screen.x - 80.0), 560.0f32.min(screen.y - 80.0))),
            Overlay::History => (t("hist.title"), egui::vec2(820.0f32.min(screen.x - 80.0), 600.0f32.min(screen.y - 80.0))),
            Overlay::Unity => (t("uni.title"), egui::vec2(720.0f32.min(screen.x - 80.0), 560.0f32.min(screen.y - 80.0))),
        };
        let mut close = false;
        let frame = egui::Frame::new()
            .fill(theme::PANEL())
            .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
            .corner_radius(egui::CornerRadius::same(3))
            .inner_margin(egui::Margin::ZERO);
        let id = egui::Id::new(("overlay", o as u8));
        let offset = ((screen - size) / 2.0).max(egui::Vec2::ZERO);
        let area = egui::Modal::default_area(id).anchor(Align2::LEFT_TOP, offset).constrain(false);
        let r = egui::Modal::new(id).area(area).frame(frame).backdrop_color(Color32::from_black_alpha(150)).show(ctx, |ui| {
            ui.set_width(size.x);
            ui.set_height(size.y);
            let (head, _) = ui.allocate_exact_size(egui::vec2(size.x, 40.0), egui::Sense::hover());
            let p = ui.painter();
            p.rect_filled(head, egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, theme::BG());
            p.line_segment([head.left_bottom(), head.right_bottom()], egui::Stroke::new(1.0_f32, theme::LINE()));
            p.text(
                head.left_center() + egui::vec2(16.0, 0.0),
                Align2::LEFT_CENTER,
                &title,
                egui::FontId::proportional(15.0),
                theme::STRONG(),
            );
            let xr = egui::Rect::from_center_size(head.right_center() - egui::vec2(22.0, 0.0), egui::vec2(28.0, 28.0));
            let xresp = ui.interact(xr, egui::Id::new(("overlay_x", o as u8)), egui::Sense::click());
            let xc = if xresp.hovered() { theme::RED } else { theme::DIM() };
            if xresp.hovered() {
                ui.painter().rect_filled(xr, theme::R, theme::CARD_HI());
            }
            for (a, b) in [(egui::vec2(-6.0, -6.0), egui::vec2(6.0, 6.0)), (egui::vec2(-6.0, 6.0), egui::vec2(6.0, -6.0))] {
                ui.painter().line_segment([xr.center() + a, xr.center() + b], egui::Stroke::new(1.6_f32, xc));
            }
            if xresp.on_hover_text(t("dlg.close_hint")).clicked() {
                close = true;
            }
            let body = egui::Rect::from_min_max(head.left_bottom(), head.left_bottom() + egui::vec2(size.x, size.y - 40.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| match o {
                Overlay::Settings => settings_tab::show(self, ui),
                Overlay::Handbook => handbook::show(self, ui),
                Overlay::About => settings_tab::about(self, ui),
                Overlay::Versions => history::versions(self, ui),
                Overlay::History => history::changes(self, ui),
                Overlay::Unity => unity::show(self, ui),
            });
        });
        if close || (r.should_close() && self.capture_hotkey.is_none()) {
            self.overlay = None;
        }
    }

    fn master_controls(&mut self, ui: &mut egui::Ui) {
        if self.blind.is_some() {
            self.with_live(|a| a.master_controls_live(ui, true));
        } else {
            self.master_controls_live(ui, false);
        }
    }

    fn master_controls_live(&mut self, ui: &mut egui::Ui, in_blind: bool) {
        let (blackout, mut gm, bpm, beat, running) =
            self.engine.with(|s| (s.blackout, s.grand_master, s.bpm, s.beat_phase(), s.running().iter().filter(|r| !r.releasing).count()));
        let mono = |s: String| RichText::new(s).monospace();
        ui.label(RichText::new("BPM").size(11.0).color(theme::DIM()).strong());
        let mut b = bpm;
        if theme::tip(ui.add(egui::DragValue::new(&mut b).range(30.0..=300.0).speed(0.5).fixed_decimals(1)), "BPM", &t("master.bpm_tip"))
            .changed()
        {
            self.engine.with(|s| s.bpm = b);
            self.project.bpm = b;
        }
        let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
        theme::led(ui.painter(), rect.center(), beat.fract() < 0.15, theme::ACCENT());
        if ui
            .add(egui::Button::new(t("master.tap")).min_size(egui::vec2(48.0, 24.0)))
            .on_hover_ui(|ui| {
                ui.label(RichText::new(t("master.tap")).strong().color(theme::STRONG()));
                ui.label(t("master.tap_hint"));
            })
            .clicked()
        {
            self.engine.with(|s| s.tap());
        }
        ui.separator();
        ui.label(RichText::new("GM").size(11.0).color(theme::DIM()).strong()).on_hover_text(t("master.gm_hint"));
        let mut g = gm * 100.0;
        ui.spacing_mut().slider_width = 200.0;
        if ui.add(egui::Slider::new(&mut g, 0.0..=100.0).show_value(false)).on_hover_text(t("master.gm_hint")).changed() {
            gm = g / 100.0;
            self.engine.with(|s| s.grand_master = gm);
        }
        ui.label(mono(format!("{:>3.0}%", gm * 100.0)).color(if gm < 0.999 { theme::YELLOW } else { theme::TEXT() }));
        ui.separator();
        ui.label(RichText::new(t("master.active")).size(11.0).color(theme::DIM()).strong()).on_hover_text(t("master.active_tip"));
        ui.label(mono(format!("{running:>3}")).color(if running > 0 { theme::GREEN } else { theme::DIM() }))
            .on_hover_text(t("master.active_tip"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new(RichText::new(t("master.stop_all")).strong()).min_size(egui::vec2(92.0, 26.0)))
                .on_hover_text(t("master.stop_all_hint"))
                .clicked()
            {
                self.engine.with(|s| s.stop_all());
                console::release_all_presets(self);
            }
            let bo = egui::Button::new(RichText::new(t("master.blackout")).strong().color(if blackout {
                theme::STRONG()
            } else {
                theme::TEXT()
            }))
            .fill(if blackout { theme::RED } else { theme::CARD_HI() })
            .min_size(egui::vec2(92.0, 26.0));
            if theme::tip(ui.add(bo), &t("master.blackout"), &t("master.blackout_tip")).clicked() {
                self.engine.with(|s| s.blackout = !s.blackout);
            }
            if !in_blind {
                ui.add_space(8.0);
                let b = egui::Button::new(RichText::new(t("blind.button")).strong()).min_size(egui::vec2(72.0, 26.0));
                if theme::tip(ui.add(b), &t("blind.button"), &t("blind.tip")).clicked() {
                    self.want_blind = true;
                }
            }
        });
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .exact_height(22.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG())
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .stroke(egui::Stroke::new(1.0_f32, theme::LINE())),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (fps, outs, sent, inp) = self.engine.with(|s| (s.fps, s.active_outputs, s.sent_packets, s.input_packets));
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    theme::led(ui.painter(), rect.center(), outs > 0, theme::GREEN);
                    ui.label(
                        RichText::new(tf("status.outputs", &[("n", outs.to_string()), ("p", sent.to_string())]))
                            .size(12.0)
                            .color(theme::DIM()),
                    );
                    ui.label(RichText::new(format!("{} {:.0} Hz", t("status.engine"), fps)).size(12.0).color(theme::DIM()));
                    if inp > 0 {
                        ui.label(RichText::new(tf("status.inputs", &[("p", inp.to_string())])).size(12.0).color(theme::DIM()));
                    }
                    if self.settings.vrchat_mode.active() {
                        ui.label(RichText::new(t("status.vrchat")).size(12.0).color(theme::DIM())).on_hover_text(t("perf.vrchat_tip"));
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
                            self.overlay = Some(Overlay::Settings);
                            self.st.page = settings_tab::Page::Diagnostics;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("v{}", update::VERSION)).size(12.0).color(theme::DIM()));
                        let name = self
                            .path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| t("status.unsaved"));
                        if self.ses.is_guest() {
                            ui.label(RichText::new(self.ses.title()).size(12.0));
                        } else {
                            ui.label(RichText::new(format!("{}{}", name, if self.dirty { " •" } else { "" })).size(12.0));
                        }
                    });
                });
            });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        history::recover_dialog(self, ctx);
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
                        ui.label(RichText::new(i).color(theme::TEXT()));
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
                        ui.label(RichText::new(tf("changelog.subtitle", &[("v", update::VERSION.to_string())])).color(theme::DIM()));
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
                .fill(theme::BG())
                .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
                .corner_radius(theme::R)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.label(RichText::new(t("update.restart_note")).color(theme::ACCENT()));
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
                    ui.label(RichText::new(t("update.downloading")).color(theme::DIM()));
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
                if let Some(path) = self.updater.begin_install() {
                    self.install_update(ctx, &path);
                }
            }
            _ => {}
        }
    }

    fn install_update(&mut self, ctx: &egui::Context, path: &std::path::Path) {
        blind::discard(self);
        if self.ses.is_guest() {
            session::leave(self, None);
        }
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
        match update::launch_installer(path, true) {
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

impl App {
    fn frame(&mut self, ctx: &egui::Context) {
        if self.test_crash {
            self.test_crash = false;
            panic!("test error from NMDX_TEST_CRASH");
        }
        if (self.applied_scale - self.settings.ui_scale).abs() > 0.001 || theme::mode() != self.settings.theme.index() {
            self.applied_scale = self.settings.ui_scale;
            theme::set_mode(self.settings.theme.index());
            theme::apply(ctx, self.settings.ui_scale);
        }
        if ctx.input(|i| i.pointer.any_pressed()) {
            self.press += 1;
        }
        self.pressing = ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
        let unsaved = (self.with_live(|a| a.dirty) || self.blind.is_some()) && !self.ses.is_guest();
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.ses.own_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            session::leave(self, None);
            self.pending = Some(Pending::Quit);
        } else if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && unsaved {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }
        if self.settings.update_action == crate::settings::UpdateAction::OnClose {
            if let update::State::Available(r) = self.updater.get() {
                if self.settings.skipped_version.as_deref() != Some(r.version.as_str()) {
                    self.updater.download(r);
                }
            }
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::S)) {
            self.save(true);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save(false);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.request(Pending::New);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.request(Pending::Open(None));
        }
        self.poll(ctx);
        if self.fullscreen != self.applied_fullscreen {
            self.applied_fullscreen = self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        self.handle_keys(ctx);
        self.with_live(|a| {
            a.handle_inputs();
            show_tab::audio_sync(a);
            remote::tick(a, ctx);
            session::tick(a, ctx);
            console::sync_markers(a);
        });
        if self.blind.is_some() {
            console::sync_markers(self);
        }
        if std::mem::take(&mut self.want_blind) {
            blind::enter(self);
        }
        let title = format!(
            "Nyrex Magic DMX – {}{}",
            self.path
                .as_ref()
                .and_then(|p| p.file_stem())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| self.project.name.clone()),
            if self.dirty { " *" } else { "" }
        );
        let title = if self.ses.is_guest() { format!("Nyrex Magic DMX – {}", self.ses.title()) } else { title };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        let view = ctx.input(|i| i.viewport().clone());
        let minimized = view.minimized == Some(true);
        if minimized && !self.stage_ui.window {
            self.finish_frame(ctx);
            return;
        }
        self.background_check(ctx);
        self.update_bar(ctx);
        self.top_bar(ctx);
        self.with_live(|a| a.status_bar(ctx));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::same(8))).show(ctx, |ui| {
            self.ses.set_panel(ui.max_rect());
            match self.tab {
                Tab::Fixtures => fixtures_tab::show(self, ui),
                Tab::Functions => functions_tab::show(self, ui),
                Tab::Console => console::show(self, ui),
                Tab::Desk => desk::show(self, ui),
                Tab::Io => io_tab::show(self, ui),
                Tab::Monitor => monitor::show(self, ui),
                Tab::Show => show_tab::show(self, ui),
                Tab::Stage => stage_tab::show(self, ui),
            }
        });
        stage_tab::window(self, ctx);
        self.overlays(ctx);
        self.dialogs(ctx);
        session::overlay(self, ctx);
        self.show_notices(ctx);
        self.finish_frame(ctx);
    }

    fn finish_frame(&mut self, ctx: &egui::Context) {
        let released = !ctx.input(|i| i.pointer.any_down());
        self.push_project();
        self.commit(released);
        if self.blind.is_some() {
            self.with_live(|a| {
                a.push_project();
                a.commit(true);
            });
        }
        self.with_live(|a| a.autosave());
        self.pace(ctx);
    }

    fn pace(&mut self, ctx: &egui::Context) {
        let now = std::time::Instant::now();
        let look = |s: &mut crate::engine::Shared| {
            use std::hash::Hasher;
            let mut h = std::collections::hash_map::DefaultHasher::new();
            for u in &s.output {
                h.write(u);
            }
            h.write_u32(s.running().len() as u32);
            h.write_u8(s.show_playing().is_some() as u8);
            h.finish()
        };
        let l = self.engine.with(look);
        if l != self.last_look {
            self.last_look = l;
            self.last_moving = now;
        }
        let view = ctx.input(|i| i.viewport().clone());
        let s = crate::perf::Situation {
            focused: view.focused.unwrap_or(true) || self.stage_ui.window_focused,
            minimized: view.minimized == Some(true),
            game: self.settings.vrchat_mode.active(),
            moving: now.duration_since(self.last_moving).as_millis() < 600,
            remote: self.remote.watched(),
            fps: self.settings.ui_fps,
        };
        let mut d = crate::perf::frame_delay(s);
        if self.rev != self.committed_rev {
            d = d.min(std::time::Duration::from_millis(90));
        }
        let song = self.with_live(|a| {
            let id = a.engine.with(|s| s.show_playing());
            id.map(|id| a.project.shows.iter().any(|s| s.id == id && s.audio.is_some())).unwrap_or(false)
        });
        if song {
            d = d.min(std::time::Duration::from_millis(200));
        }
        ctx.request_repaint_after(d.min(self.ses.delay()));
    }

    fn show_notices(&mut self, ctx: &egui::Context) {
        self.notices.retain(|n| n.1.elapsed().as_secs() < 6);
        if self.notices.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::new("notices"))
            .anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -40.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                for (text, _) in &self.notices {
                    egui::Frame::new()
                        .fill(theme::CARD_HI())
                        .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
                        .corner_radius(theme::R)
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| ui.label(RichText::new(crate::rtl::one_line(text)).color(theme::STRONG())));
                }
            });
    }

    fn crash_ui(&mut self, ctx: &egui::Context) {
        if let Some(text) = self.crash_toast.clone() {
            egui::Area::new(egui::Id::new("crash_toast"))
                .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-14.0, -34.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(theme::CARD())
                        .stroke(egui::Stroke::new(1.0_f32, theme::RED))
                        .corner_radius(theme::R)
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_max_width(380.0);
                            ui.label(egui::RichText::new(t("crash.caught_title")).strong().color(theme::STRONG()));
                            ui.label(egui::RichText::new(t("crash.caught_text")).size(12.0).color(theme::DIM()));
                            ui.horizontal(|ui| {
                                if !text.is_empty() && ui.button(t("crash.show")).clicked() {
                                    self.crash_dialog = Some((None, text.clone()));
                                }
                                if ui.button(t("common.close")).clicked() {
                                    self.crash_toast = None;
                                }
                            });
                        });
                });
        }
        let Some((path, text)) = self.crash_dialog.clone() else { return };
        let mut close = false;
        egui::Modal::new(egui::Id::new("crash_dialog")).show(ctx, |ui| {
            ui.set_width(640.0);
            ui.heading(if path.is_some() { t("crash.title") } else { t("crash.caught_title") });
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t("crash.text")).color(theme::DIM()));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&text).monospace().size(11.0).color(theme::TEXT())).wrap());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("crash.copy")).clicked() {
                    ui.ctx().copy_text(text.clone());
                }
                if ui.add(theme::primary(t("diag.github"))).clicked() {
                    settings_tab::open_issue(&text, "[Crash]");
                }
                if ui.button(t("crash.open_folder")).clicked() {
                    let _ = std::fs::create_dir_all(crate::crash::dir());
                    let _ = open::that(crate::crash::dir());
                }
                if ui.button(t("common.close")).clicked() {
                    close = true;
                }
            });
        });
        if close {
            if let Some(p) = &path {
                crate::crash::mark_seen(p);
            }
            self.crash_dialog = None;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::crash::set_context(format!(
            "Tab: {:?} · {} universes, {} fixtures, {} functions, {} shows",
            self.tab,
            self.project.universes.len(),
            self.project.fixtures.len(),
            self.project.functions.len(),
            self.project.shows.len()
        ));
        if self.test_crash && std::env::var("NMDX_TEST_CRASH").as_deref() == Ok("hard") {
            panic!("test crash from NMDX_TEST_CRASH=hard");
        }
        if crate::crash::guard(|| self.frame(ctx)).is_none() {
            self.crash_toast = Some(crate::crash::take_recovered().unwrap_or_default());
            ctx.request_repaint();
        }
        self.crash_ui(ctx);
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.ses.guard_input(raw);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.settings.update_action == crate::settings::UpdateAction::OnClose {
            if let Some(path) = self.updater.begin_install() {
                if update::launch_installer(&path, false).is_ok() {
                    diag::info(Category::Update, "update installs after closing");
                }
            }
        }
        blind::discard(self);
        session::shutdown(self);
        if !self.ses.is_guest() {
            self.versions.clean();
        }
        self.versions.finish();
        self.settings.save();
    }
}
