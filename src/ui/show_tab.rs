use super::{theme, App, Tab};
use crate::effects;
use crate::fixtures::ChannelKind;
use crate::i18n::{t, tf};
use crate::model::*;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

#[derive(Default)]
pub struct State {
    show: Option<u32>,
    zoom: f32,
    scroll: f64,
    vscroll: f32,
    cursor: f64,
    selected: Option<u32>,
    multi: Vec<u32>,
    drag: Option<Drag>,
    track_sel: usize,
    snap: bool,
    snap_init: bool,
    search: String,
    panning: bool,
    pub view: Option<(Rect, f64, f32, f32)>,
    pub clip_rects: Vec<(Rect, u32)>,
    clipboard: Vec<(usize, Clip)>,
    rename: Option<(usize, String)>,
    snap_line: Option<f64>,
    audio_sel: bool,
    audio_drag: Option<(f64, f32)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Move,
    Left,
    Right,
    FadeIn,
    FadeOut,
    Scrub,
    Marquee,
}

#[derive(Clone)]
struct Drag {
    clip: u32,
    mode: Mode,
    grab: f64,
    start: f64,
    dur: f64,
    track: usize,
    from: Pos2,
    group: Vec<(u32, usize, f64)>,
}

#[derive(Clone)]
enum LibItem {
    Function(u32),
    Color([u8; 3]),
    Template(usize),
}

const HEAD_W: f32 = 200.0;
const RULER_H: f32 = 30.0;
const TRACK_H: f32 = 58.0;
const AUDIO_H: f32 = 58.0;
const AUDIO_EXT: [&str; 7] = ["mp3", "wav", "flac", "ogg", "m4a", "aac", "mp4"];

pub fn fmt_time(s: f64, frac: bool) -> String {
    let s = s.max(0.0);
    let h = (s / 3600.0).floor() as u64;
    let m = ((s % 3600.0) / 60.0).floor() as u64;
    let sec = s % 60.0;
    if frac {
        format!("{h:02}:{m:02}:{:04.1}", sec)
    } else {
        format!("{h:02}:{m:02}:{:02}", sec.floor() as u64)
    }
}

const COLORS: [(&str, [u8; 3]); 12] = [
    ("preset.red", [255, 0, 0]),
    ("preset.orange", [255, 90, 0]),
    ("preset.yellow", [255, 190, 0]),
    ("preset.lime", [160, 255, 0]),
    ("preset.green", [0, 255, 0]),
    ("preset.cyan", [0, 230, 255]),
    ("preset.light_blue", [0, 120, 255]),
    ("preset.blue", [0, 0, 255]),
    ("preset.purple", [120, 0, 255]),
    ("preset.magenta", [255, 0, 200]),
    ("preset.pink", [255, 60, 120]),
    ("preset.white", [255, 255, 255]),
];

fn current(app: &App) -> Option<usize> {
    let id = app.show_ui.show?;
    app.project.shows.iter().position(|s| s.id == id)
}

fn clip_mut(app: &mut App, id: u32) -> Option<&mut Clip> {
    let si = current(app)?;
    app.project.shows[si].tracks.iter_mut().flat_map(|t| t.clips.iter_mut()).find(|c| c.id == id)
}

fn clip_track(app: &App, id: u32) -> Option<(usize, Clip)> {
    let si = current(app)?;
    for (ti, t) in app.project.shows[si].tracks.iter().enumerate() {
        if let Some(c) = t.clips.iter().find(|c| c.id == id) {
            return Some((ti, c.clone()));
        }
    }
    None
}

fn new_show(app: &mut App) {
    let id = app.project.alloc_id();
    let n = app.project.shows.len() + 1;
    let tracks = (1..=3).map(|i| Track { name: format!("{} {i}", t("show.track")), ..Default::default() }).collect();
    app.project.shows.push(Show { id, name: format!("{} {n}", t("show.show")), length: 3600.0, tracks, audio: None });
    app.show_ui.show = Some(id);
    app.show_ui.cursor = 0.0;
    app.show_ui.scroll = 0.0;
    app.touch();
}

fn position(app: &App) -> f64 {
    let Some(id) = app.show_ui.show else { return 0.0 };
    app.engine.with(|s| s.show_position(id)).unwrap_or(app.show_ui.cursor)
}

fn seek(app: &mut App, pos: f64) {
    let Some(id) = app.show_ui.show else { return };
    app.show_ui.cursor = pos.max(0.0);
    let pos = app.show_ui.cursor;
    let playing_other = app.engine.with(|s| s.show.as_ref().map(|x| x.id != id).unwrap_or(false));
    if !playing_other {
        app.engine.with(|s| s.show_seek(id, pos));
    }
}

fn color_scene(app: &mut App, color: [u8; 3], fixtures: &[u32], fid: Option<u32>) -> u32 {
    let mut values = Vec::new();
    for f in fixtures {
        let Some(fx) = app.project.fixture(*f) else { continue };
        let white = color == [255, 255, 255] && fx.has(ChannelKind::White);
        for (i, c) in fx.channels.iter().enumerate() {
            let v = match c.kind {
                ChannelKind::Red if !white => Some(color[0]),
                ChannelKind::Green if !white => Some(color[1]),
                ChannelKind::Blue if !white => Some(color[2]),
                ChannelKind::Red | ChannelKind::Green | ChannelKind::Blue => Some(0),
                ChannelKind::White => Some(if white { 255 } else { 0 }),
                ChannelKind::Dimmer => Some(255),
                _ => None,
            };
            if let Some(v) = v {
                values.push(SceneValue { fixture: *f, channel: i as u16, value: v });
            }
        }
    }
    let name = COLORS
        .iter()
        .find(|(_, c)| *c == color)
        .map(|(k, _)| t(k))
        .unwrap_or_else(|| format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]));
    match fid.and_then(|id| app.project.function_mut(id)) {
        Some(f) => {
            f.name = format!("{}: {name}", t("show.color_prefix"));
            f.body = FunctionBody::Scene { values, palettes: Vec::new() };
            f.id
        }
        None => {
            let id = app.project.alloc_id();
            app.project.functions.push(Function {
                id,
                name: format!("{}: {name}", t("show.color_prefix")),
                fade_in: 0.0,
                fade_out: 0.0,
                body: FunctionBody::Scene { values, palettes: Vec::new() },
            });
            id
        }
    }
}

fn rgb_fixtures(app: &App) -> Vec<u32> {
    app.project
        .fixtures
        .iter()
        .filter(|f| f.has(ChannelKind::Red) && f.has(ChannelKind::Green) && f.has(ChannelKind::Blue))
        .map(|f| f.id)
        .collect()
}

fn add_item(app: &mut App, item: LibItem, at: f64, track: usize) {
    let Some(si) = current(app) else { return };
    let (fid, color, dur) = match item {
        LibItem::Function(f) => (f, None, 30.0),
        LibItem::Color(c) => {
            let fx = rgb_fixtures(app);
            let id = color_scene(app, c, &fx, None);
            (id, Some(ColorClip { color: c, fixtures: fx }), 30.0)
        }
        LibItem::Template(i) => {
            let tp = &crate::templates::TEMPLATES[i];
            (crate::templates::add_effect(&mut app.project, tp, t(tp.key)), None, 60.0)
        }
    };
    let id = app.project.alloc_id();
    let clip = Clip { id, function: fid, start: at.max(0.0), duration: dur, fade_in: 0.0, fade_out: 0.0, color };
    let show = &mut app.project.shows[si];
    let free = |tr: &Track| !tr.clips.iter().any(|c| c.start < clip.end() && clip.start < c.end());
    let mut ti = track.min(show.tracks.len().saturating_sub(1));
    if show.tracks.is_empty() || !free(&show.tracks[ti]) {
        match (0..show.tracks.len()).find(|i| free(&show.tracks[*i])) {
            Some(i) => ti = i,
            None => {
                let n = show.tracks.len() + 1;
                show.tracks.push(Track { name: format!("{} {n}", t("show.track")), ..Default::default() });
                ti = show.tracks.len() - 1;
            }
        }
    }
    if clip.end() > show.length {
        show.length = (clip.end() / 600.0).ceil() * 600.0;
    }
    show.tracks[ti].clips.push(clip);
    app.show_ui.selected = Some(id);
    app.show_ui.track_sel = ti;
    app.touch();
}

fn clip_fill(app: &App, c: &Clip) -> Color32 {
    if let Some(cc) = &c.color {
        return theme::rgb(cc.color).gamma_multiply(0.75);
    }
    match app.project.function(c.function).map(|f| &f.body) {
        Some(FunctionBody::Scene { .. }) => Color32::from_rgb(38, 96, 128),
        Some(FunctionBody::Chaser { .. }) => Color32::from_rgb(30, 118, 102),
        Some(FunctionBody::Effect(e)) if e.kind.group() == EffectGroup::Movement => Color32::from_rgb(58, 84, 168),
        Some(FunctionBody::Effect(_)) => Color32::from_rgb(112, 62, 150),
        Some(FunctionBody::Collection { .. }) => Color32::from_rgb(56, 120, 64),
        Some(FunctionBody::PixelMap(_)) => Color32::from_rgb(150, 78, 48),
        None => Color32::from_rgb(90, 90, 96),
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if !app.show_ui.snap_init {
        app.show_ui.snap = true;
        app.show_ui.snap_init = true;
    }
    if current(app).is_none() {
        app.show_ui.show = app.project.shows.first().map(|s| s.id);
    }
    toolbar(app, ui);
    ui.add_space(4.0);
    if current(app).is_none() {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(t("show.empty_title")).size(18.0).color(theme::STRONG()));
            ui.add_space(6.0);
            ui.label(RichText::new(t("show.empty_text")).color(theme::DIM()));
            ui.add_space(12.0);
            if ui.add(theme::primary(t("show.new"))).clicked() {
                new_show(app);
            }
        });
        return;
    }
    egui::SidePanel::left("show_lib")
        .resizable(true)
        .default_width(250.0)
        .width_range(200.0..=400.0)
        .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 0 }))
        .show_inside(ui, |ui| library(app, ui));
    egui::SidePanel::right("show_insp")
        .resizable(true)
        .default_width(290.0)
        .width_range(240.0..=420.0)
        .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::same(10)))
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| inspector(app, ui));
        });
    egui::CentralPanel::default().frame(egui::Frame::new()).show_inside(ui, |ui| timeline(app, ui));
    keys(app, ui.ctx());
    let dropped: Vec<std::path::PathBuf> = ui.ctx().input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
    if let Some(path) = dropped.into_iter().find(|p| is_audio(p)) {
        set_audio(app, path.to_string_lossy().to_string());
    }
}

fn toolbar(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let si = current(app);
        let label = si.map(|i| app.project.shows[i].name.clone()).unwrap_or_else(|| t("show.none"));
        let mut pick = None;
        egui::ComboBox::from_id_salt("show_pick").width(200.0).selected_text(label).show_ui(ui, |ui| {
            for s in &app.project.shows {
                if ui.selectable_label(Some(s.id) == app.show_ui.show, &s.name).clicked() {
                    pick = Some(s.id);
                }
            }
        });
        if let Some(p) = pick {
            app.show_ui.show = Some(p);
            app.show_ui.selected = None;
            app.show_ui.multi.clear();
            app.show_ui.cursor = 0.0;
        }
        if ui.button(t("show.new")).clicked() {
            new_show(app);
        }
        if let Some(i) = current(app) {
            let mut name = app.project.shows[i].name.clone();
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(160.0)).changed() {
                app.project.shows[i].name = name;
                app.touch();
            }
            ui.label(RichText::new(t("show.length")).color(theme::DIM()));
            let mut mins = (app.project.shows[i].length / 60.0).round() as u32;
            if ui.add(egui::DragValue::new(&mut mins).range(1..=1440).suffix(" min")).on_hover_text(t("show.length_tip")).changed() {
                app.project.shows[i].length = mins as f64 * 60.0;
                app.touch();
            }
            for (h, l) in [(1u32, "1 h"), (2, "2 h"), (3, "3 h")] {
                if ui.small_button(l).clicked() {
                    app.project.shows[i].length = h as f64 * 3600.0;
                    app.touch();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(t("show.delete")).color(theme::RED))).clicked() {
                    let id = app.project.shows[i].id;
                    app.engine.with(|s| {
                        if s.show.as_ref().map(|x| x.id == id).unwrap_or(false) {
                            s.show_stop()
                        }
                    });
                    app.project.shows.remove(i);
                    app.show_ui.show = app.project.shows.first().map(|s| s.id);
                    app.show_ui.selected = None;
                    app.touch();
                }
            });
        }
    });
    if current(app).is_none() {
        return;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let id = app.show_ui.show.unwrap_or(0);
        let playing = app.engine.with(|s| s.show_playing()) == Some(id);
        let pos = position(app);
        if transport(ui, 0, false).on_hover_text(t("show.to_start")).clicked() {
            seek(app, 0.0);
        }
        if transport(ui, if playing { 2 } else { 1 }, playing).on_hover_text(t(if playing { "show.pause" } else { "show.play" })).clicked()
        {
            toggle_play(app);
        }
        if transport(ui, 3, false).on_hover_text(t("show.stop")).clicked() {
            app.engine.with(|s| s.show_stop());
            app.show_ui.cursor = 0.0;
        }
        ui.add_space(8.0);
        ui.label(RichText::new(fmt_time(pos, true)).monospace().size(20.0).color(theme::BLUE));
        ui.add_space(12.0);
        ui.separator();
        ui.label(RichText::new(t("show.zoom")).color(theme::DIM()));
        let mut z = app.show_ui.zoom;
        if ui.add(egui::Slider::new(&mut z, 0.01..=40.0).logarithmic(true).show_value(false)).on_hover_text(t("show.zoom_tip")).changed() {
            app.show_ui.zoom = z;
        }
        if ui.small_button(t("show.fit")).on_hover_text(t("show.fit_tip")).clicked() {
            app.show_ui.zoom = 0.0;
            app.show_ui.scroll = 0.0;
        }
        ui.separator();
        ui.toggle_value(&mut app.show_ui.snap, t("show.snap")).on_hover_text(t("show.snap_tip"));
        if ui.add_enabled(app.can_undo(false), egui::Button::new(t("vc.undo"))).on_hover_text("Ctrl+Z").clicked() {
            app.undo(false);
        }
        if ui.add_enabled(app.can_undo(true), egui::Button::new(t("vc.redo"))).on_hover_text("Ctrl+Y").clicked() {
            app.undo(true);
        }
        if ui.button(t("show.split")).on_hover_text(t("show.split_tip")).clicked() {
            split_at_playhead(app);
        }
        theme::hint(ui, &t("show.hint"));
    });
}

fn transport(ui: &mut egui::Ui, kind: u8, on: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(30.0, 26.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(
        rect,
        theme::R,
        if on {
            theme::ACCENT_DIM()
        } else if r.hovered() {
            theme::CARD_HI()
        } else {
            theme::CARD()
        },
    );
    p.rect_stroke(rect, theme::R, Stroke::new(1.0_f32, if on { theme::ACCENT() } else { theme::LINE() }), StrokeKind::Inside);
    let c = rect.center();
    let col = if r.hovered() || on { theme::STRONG() } else { theme::TEXT() };
    match kind {
        0 => {
            p.rect_filled(Rect::from_center_size(c - Vec2::new(5.0, 0.0), Vec2::new(2.0, 10.0)), CornerRadius::ZERO, col);
            p.add(egui::Shape::convex_polygon(
                vec![c + Vec2::new(5.0, -5.0), c + Vec2::new(5.0, 5.0), c + Vec2::new(-3.0, 0.0)],
                col,
                Stroke::NONE,
            ));
        }
        1 => {
            p.add(egui::Shape::convex_polygon(
                vec![c + Vec2::new(-4.0, -6.0), c + Vec2::new(-4.0, 6.0), c + Vec2::new(6.0, 0.0)],
                col,
                Stroke::NONE,
            ));
        }
        2 => {
            p.rect_filled(Rect::from_center_size(c - Vec2::new(3.0, 0.0), Vec2::new(3.0, 11.0)), CornerRadius::ZERO, col);
            p.rect_filled(Rect::from_center_size(c + Vec2::new(3.0, 0.0), Vec2::new(3.0, 11.0)), CornerRadius::ZERO, col);
        }
        _ => {
            p.rect_filled(Rect::from_center_size(c, Vec2::new(10.0, 10.0)), CornerRadius::ZERO, col);
        }
    }
    r
}

fn toggle_play(app: &mut App) {
    let Some(id) = app.show_ui.show else { return };
    let playing = app.engine.with(|s| s.show_playing()) == Some(id);
    if playing {
        app.engine.with(|s| s.show_pause());
        app.show_ui.cursor = position(app);
    } else {
        let pos = position(app);
        let len = current(app).map(|i| app.project.shows[i].length).unwrap_or(0.0);
        let pos = if pos >= len { 0.0 } else { pos };
        app.engine.with(|s| s.show_play(id, pos));
    }
}

fn keys(app: &mut App, ctx: &egui::Context) {
    if ctx.wants_keyboard_input() || app.overlay.is_some() || app.capture_hotkey.is_some() {
        return;
    }
    let space_used = app.project.hotkeys.iter().any(|g| g.hotkey.key == "Space")
        || app
            .project
            .console
            .pages
            .iter()
            .flat_map(|p| p.widgets.iter())
            .any(|w| w.hotkey.as_ref().map(|h| h.key == "Space").unwrap_or(false));
    if !space_used && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
        toggle_play(app);
    }
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Home)) {
        seek(app, 0.0);
    }
    let cmd = egui::Modifiers::COMMAND;
    if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::K)) {
        split_at_playhead(app);
    }
    if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::A)) {
        if let Some(si) = current(app) {
            let all: Vec<u32> =
                app.project.shows[si].tracks.iter().filter(|t| !t.lock).flat_map(|t| t.clips.iter().map(|c| c.id)).collect();
            app.show_ui.selected = all.first().copied();
            app.show_ui.multi = all;
        }
    }
    if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::C)) {
        copy_selected(app);
    }
    if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::X)) {
        copy_selected(app);
        delete_selected(app);
    }
    if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::V)) {
        paste(app);
    }
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Plus) || i.consume_key(egui::Modifiers::NONE, egui::Key::Equals)) {
        app.show_ui.zoom = (app.show_ui.zoom * 1.5).min(40.0);
    }
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Minus)) {
        app.show_ui.zoom = (app.show_ui.zoom / 1.5).max(0.005);
    }
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Backslash)) {
        app.show_ui.zoom = 0.0;
        app.show_ui.scroll = 0.0;
    }
    for (key, d) in [(egui::Key::ArrowLeft, -1.0), (egui::Key::ArrowRight, 1.0)] {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
            let p = position(app);
            seek(app, (p + d).max(0.0));
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, key)) {
            let p = position(app);
            seek(app, (p + d * 10.0).max(0.0));
        }
    }
    if app.show_ui.audio_sel && selection(app).is_empty() {
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
        }) {
            remove_audio(app);
        }
    }
    if !selection(app).is_empty() {
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
        }) {
            delete_selected(app);
        } else if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::D)) {
            duplicate_selected(app);
        } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            clear_sel(app);
        }
    }
}

fn drag_source(ui: &mut egui::Ui, rect: Rect, id: egui::Id, item: LibItem, label: &str) -> egui::Response {
    let r = ui.interact(rect, id, Sense::click_and_drag());
    if r.drag_started_by(egui::PointerButton::Primary) {
        egui::DragAndDrop::set_payload(ui.ctx(), item);
    }
    if r.dragged_by(egui::PointerButton::Primary) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        if let Some(q) = ui.ctx().pointer_latest_pos() {
            let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("show_drag_ghost")));
            let galley = painter.layout_no_wrap(label.to_string(), FontId::proportional(12.0), theme::STRONG());
            let box_r = Rect::from_min_size(q + Vec2::new(14.0, 10.0), galley.size() + Vec2::new(14.0, 8.0));
            painter.rect_filled(box_r, theme::R, theme::CARD_HI());
            painter.rect_stroke(box_r, theme::R, Stroke::new(1.0_f32, theme::ACCENT()), StrokeKind::Inside);
            painter.galley(box_r.min + Vec2::new(7.0, 4.0), galley, theme::STRONG());
        }
    } else if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    r
}

fn lib_row(ui: &mut egui::Ui, text: &str, tag: &str, col: Color32, item: LibItem, id: egui::Id) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let r = drag_source(ui, rect, id, item, text);
    let p = ui.painter();
    if r.hovered() {
        p.rect_filled(rect, CornerRadius::ZERO, theme::CARD());
    }
    p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(4.0, 6.0), Vec2::new(4.0, 12.0)), CornerRadius::same(1), col);
    p.text(rect.left_center() + Vec2::new(14.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(13.0), theme::TEXT());
    p.text(rect.right_center() - Vec2::new(6.0, 0.0), Align2::RIGHT_CENTER, tag, FontId::proportional(10.5), theme::DIM());
    r
}

fn library(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("show.library")).strong().color(theme::STRONG()));
        theme::hint(ui, &t("show.library_tip"));
    });
    ui.add(egui::TextEdit::singleline(&mut app.show_ui.search).hint_text(t("common.search")).desired_width(f32::INFINITY));
    ui.add_space(4.0);
    let q = app.show_ui.search.to_lowercase();
    let mut add: Option<LibItem> = None;
    let at = position(app);
    egui::ScrollArea::vertical().auto_shrink([false; 2]).drag_to_scroll(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        theme::section(ui, &t("show.lib_colors"));
        ui.add_space(4.0);
        let per_row = ((ui.available_width() + 4.0) / 38.0).floor().max(1.0) as usize;
        for chunk in COLORS.chunks(per_row) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                for (k, c) in chunk {
                    let c = *c;
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 22.0), Sense::hover());
                    let r = drag_source(ui, rect, egui::Id::new(("libc", c)), LibItem::Color(c), &t(k));
                    ui.painter().rect_filled(rect, theme::R, theme::rgb(c));
                    ui.painter().rect_stroke(
                        rect,
                        theme::R,
                        Stroke::new(1.0_f32, if r.hovered() { theme::STRONG() } else { theme::LINE() }),
                        StrokeKind::Inside,
                    );
                    if r.on_hover_text(format!("{}  ·  {}", t(k), t("show.drag_hint"))).double_clicked() {
                        add = Some(LibItem::Color(c));
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
        let groups: [(FunctionType, &str); 5] = [
            (FunctionType::Effect, "ftype.effects"),
            (FunctionType::PixelMap, "ftype.pixelmaps"),
            (FunctionType::Scene, "ftype.scenes"),
            (FunctionType::Chaser, "ftype.chasers"),
            (FunctionType::Collection, "ftype.collections"),
        ];
        for (ft, key) in groups {
            let list: Vec<(u32, String, Color32)> = app
                .project
                .functions
                .iter()
                .filter(|f| f.ftype() == ft && (q.is_empty() || f.name.to_lowercase().contains(&q)))
                .map(|f| {
                    let c = Clip { id: 0, function: f.id, start: 0.0, duration: 1.0, fade_in: 0.0, fade_out: 0.0, color: None };
                    (f.id, f.name.clone(), clip_fill(app, &c))
                })
                .collect();
            if list.is_empty() {
                continue;
            }
            theme::section(ui, &format!("{}  ({})", t(key), list.len()));
            for (id, name, col) in list {
                if lib_row(ui, &name, ft.icon(), col, LibItem::Function(id), egui::Id::new(("libf", id)))
                    .on_hover_text(t("show.drag_hint"))
                    .double_clicked()
                {
                    add = Some(LibItem::Function(id));
                }
            }
            ui.add_space(6.0);
        }
        theme::section(ui, &t("show.lib_templates"));
        for (i, tp) in crate::templates::TEMPLATES.iter().enumerate() {
            let name = t(tp.key);
            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                continue;
            }
            let col = match tp.kind.group() {
                EffectGroup::Movement => Color32::from_rgb(58, 84, 168),
                _ => Color32::from_rgb(112, 62, 150),
            };
            if lib_row(ui, &name, "NEW", col, LibItem::Template(i), egui::Id::new(("libt", i)))
                .on_hover_text(t("show.template_hint"))
                .double_clicked()
            {
                add = Some(LibItem::Template(i));
            }
        }
    });
    if let Some(item) = add {
        let tr = app.show_ui.track_sel;
        add_item(app, item, at, tr);
    }
}

fn nice_step(zoom: f32) -> f64 {
    for s in [0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1800.0, 3600.0] {
        if s as f32 * zoom >= 90.0 {
            return s;
        }
    }
    7200.0
}

fn is_sel(app: &App, id: u32) -> bool {
    app.show_ui.selected == Some(id) || app.show_ui.multi.contains(&id)
}

fn selection(app: &App) -> Vec<u32> {
    let mut v = app.show_ui.multi.clone();
    if let Some(s) = app.show_ui.selected {
        if !v.contains(&s) {
            v.push(s);
        }
    }
    v
}

fn select_only(app: &mut App, id: u32) {
    app.show_ui.audio_sel = false;
    app.show_ui.selected = Some(id);
    app.show_ui.multi = vec![id];
}

fn clear_sel(app: &mut App) {
    app.show_ui.audio_sel = false;
    app.show_ui.selected = None;
    app.show_ui.multi.clear();
}

fn push_undo(app: &mut App) {
    app.commit_now();
    app.history.seal();
}

impl State {
    pub fn reset(&mut self) {
        self.selected = None;
        self.multi.clear();
        self.drag = None;
        self.track_sel = 0;
        self.audio_sel = false;
        self.audio_drag = None;
        self.rename = None;
    }

    pub fn dragging(&self) -> Option<u32> {
        self.drag.as_ref().filter(|d| !matches!(d.mode, Mode::Scrub | Mode::Marquee)).map(|d| d.clip)
    }
}

pub fn after_change(app: &mut App) {
    let ids: std::collections::HashSet<u32> =
        app.project.shows.iter().flat_map(|s| s.tracks.iter()).flat_map(|t| t.clips.iter()).map(|c| c.id).collect();
    app.show_ui.multi.retain(|id| ids.contains(id));
    if app.show_ui.selected.map(|id| !ids.contains(&id)).unwrap_or(false) {
        app.show_ui.selected = None;
    }
    if app.show_ui.drag.as_ref().map(|d| !matches!(d.mode, Mode::Scrub | Mode::Marquee) && !ids.contains(&d.clip)).unwrap_or(false) {
        app.show_ui.drag = None;
    }
}

fn delete_selected(app: &mut App) {
    let sel = selection(app);
    if sel.is_empty() {
        return;
    }
    push_undo(app);
    let Some(si) = current(app) else { return };
    for tr in app.project.shows[si].tracks.iter_mut().filter(|t| !t.lock) {
        tr.clips.retain(|c| !sel.contains(&c.id));
    }
    clear_sel(app);
    app.touch();
}

fn fresh_clip(app: &mut App, c: &Clip) -> Clip {
    let mut n = c.clone();
    n.id = app.project.alloc_id();
    if let Some(cc) = &c.color {
        n.function = color_scene(app, cc.color, &cc.fixtures.clone(), None);
    }
    n
}

fn place(app: &mut App, si: usize, ti: usize, c: Clip) {
    let show = &mut app.project.shows[si];
    while show.tracks.len() <= ti {
        let n = show.tracks.len() + 1;
        show.tracks.push(Track { name: format!("{} {n}", t("show.track")), ..Default::default() });
    }
    if c.end() > show.length {
        show.length = (c.end() / 600.0).ceil() * 600.0;
    }
    show.tracks[ti].clips.push(c);
}

fn duplicate_selected(app: &mut App) {
    let Some(si) = current(app) else { return };
    let items: Vec<(usize, Clip)> = selection(app).iter().filter_map(|id| clip_track(app, *id)).collect();
    if items.is_empty() {
        return;
    }
    push_undo(app);
    let first = items.iter().map(|x| x.1.start).fold(f64::MAX, f64::min);
    let last = items.iter().map(|x| x.1.end()).fold(0.0, f64::max);
    let mut new_ids = Vec::new();
    for (ti, c) in items {
        let mut n = fresh_clip(app, &c);
        n.start = c.start - first + last;
        new_ids.push(n.id);
        place(app, si, ti, n);
    }
    app.show_ui.selected = new_ids.first().copied();
    app.show_ui.multi = new_ids;
    app.touch();
}

fn copy_selected(app: &mut App) {
    let items: Vec<(usize, Clip)> = selection(app).iter().filter_map(|id| clip_track(app, *id)).collect();
    if items.is_empty() {
        return;
    }
    let top = items.iter().map(|x| x.0).min().unwrap_or(0);
    app.show_ui.clipboard = items.into_iter().map(|(ti, c)| (ti - top, c)).collect();
}

fn paste(app: &mut App) {
    let Some(si) = current(app) else { return };
    if app.show_ui.clipboard.is_empty() {
        return;
    }
    push_undo(app);
    let pos = position(app);
    let items = app.show_ui.clipboard.clone();
    let first = items.iter().map(|x| x.1.start).fold(f64::MAX, f64::min);
    let base = app.show_ui.track_sel;
    let mut new_ids = Vec::new();
    for (off, c) in items {
        let mut n = fresh_clip(app, &c);
        n.start = pos + c.start - first;
        new_ids.push(n.id);
        place(app, si, base + off, n);
    }
    app.show_ui.selected = new_ids.first().copied();
    app.show_ui.multi = new_ids;
    app.touch();
}

fn split_at_playhead(app: &mut App) {
    let Some(si) = current(app) else { return };
    let pos = position(app);
    let sel = selection(app);
    let ts = app.show_ui.track_sel;
    let mut targets = Vec::new();
    for (ti, tr) in app.project.shows[si].tracks.iter().enumerate() {
        if tr.lock {
            continue;
        }
        for c in &tr.clips {
            let picked = if sel.is_empty() { ti == ts } else { sel.contains(&c.id) };
            if picked && c.start + 0.1 < pos && pos < c.end() - 0.1 {
                targets.push((ti, c.id));
            }
        }
    }
    if targets.is_empty() {
        return;
    }
    push_undo(app);
    for (ti, id) in targets {
        let Some((_, c)) = clip_track(app, id) else { continue };
        let mut right = fresh_clip(app, &c);
        right.start = pos;
        right.duration = c.end() - pos;
        right.fade_in = 0.0;
        if let Some(m) = clip_mut(app, id) {
            m.duration = pos - c.start;
            m.fade_out = 0.0;
        }
        place(app, si, ti, right);
    }
    app.touch();
}

fn icon_eye(p: &egui::Painter, c: Pos2, on: bool, col: Color32) {
    let pts: Vec<Pos2> = (0..=16)
        .map(|k| {
            let a = std::f32::consts::PI * k as f32 / 16.0;
            c + Vec2::new(-a.cos() * 7.0, -a.sin() * 4.0)
        })
        .collect();
    let pts2: Vec<Pos2> = (0..=16)
        .map(|k| {
            let a = std::f32::consts::PI * k as f32 / 16.0;
            c + Vec2::new(-a.cos() * 7.0, a.sin() * 4.0)
        })
        .collect();
    let s = Stroke::new(1.2_f32, col);
    p.add(egui::Shape::line(pts, s));
    p.add(egui::Shape::line(pts2, s));
    p.circle_filled(c, 1.8, col);
    if !on {
        p.line_segment([c + Vec2::new(-7.0, 5.0), c + Vec2::new(7.0, -5.0)], Stroke::new(1.5_f32, theme::YELLOW));
    }
}

fn icon_lock(p: &egui::Painter, c: Pos2, locked: bool, col: Color32) {
    let body = Rect::from_center_size(c + Vec2::new(0.0, 2.5), Vec2::new(10.0, 7.0));
    let s = Stroke::new(1.2_f32, col);
    if locked {
        p.rect_filled(body, CornerRadius::same(1), col);
    } else {
        p.rect_stroke(body, CornerRadius::same(1), s, StrokeKind::Middle);
    }
    let ox = if locked { 0.0 } else { 3.0 };
    let pts: Vec<Pos2> = (0..=10)
        .map(|k| {
            let a = std::f32::consts::PI * k as f32 / 10.0;
            c + Vec2::new(ox - a.cos() * 3.2, -1.0 - a.sin() * 4.0)
        })
        .collect();
    p.add(egui::Shape::line(pts, s));
}

fn scene_rgb(app: &App, values: &[SceneValue]) -> Option<Color32> {
    let mut rgb = [None::<u8>; 3];
    for v in values {
        let Some(f) = app.project.fixture(v.fixture) else { continue };
        let k = f.channels.get(v.channel as usize).map(|c| c.kind);
        let slot = match k {
            Some(ChannelKind::Red) => 0,
            Some(ChannelKind::Green) => 1,
            Some(ChannelKind::Blue) => 2,
            Some(ChannelKind::White) if v.value > 0 => return Some(Color32::WHITE),
            _ => continue,
        };
        if rgb[slot].is_none() {
            rgb[slot] = Some(v.value);
        }
    }
    if rgb.iter().all(|x| x.is_none()) {
        return None;
    }
    Some(Color32::from_rgb(rgb[0].unwrap_or(0), rgb[1].unwrap_or(0), rgb[2].unwrap_or(0)))
}

#[allow(clippy::too_many_arguments)]
fn preview(app: &App, p: &egui::Painter, body: Rect, c: &Clip, scroll: f64, zoom: f32, lane_x: f32, bpm: f32) {
    if c.color.is_some() || body.height() < 6.0 {
        return;
    }
    let vis = p.clip_rect().intersect(body);
    if vis.width() <= 0.0 {
        return;
    }
    let to_s = |x: f32| scroll + ((x - lane_x) / zoom) as f64;
    let local = |x: f32| to_s(x) - c.start;
    match app.project.function(c.function).map(|f| &f.body) {
        Some(FunctionBody::Effect(e)) => {
            let n = e.fixtures.len().max(1);
            let phase_at = |s: f64| if e.bpm_sync { s * bpm as f64 / 60.0 / e.beats.max(0.0625) as f64 } else { s * e.speed as f64 };
            let group = e.kind.group();
            let step = if group == EffectGroup::Color { 8.0 } else { 3.0 };
            let sub = 6;
            let mut x = vis.left() - (vis.left() - body.left()).rem_euclid(step);
            let mut line_a = Vec::new();
            let mut line_b = Vec::new();
            let mid = body.center().y;
            let rows = n.min(6);
            while x < vis.right() {
                match group {
                    EffectGroup::Intensity => {
                        let mut peak = 0.0f32;
                        let mut sum = 0.0f32;
                        for k in 0..sub {
                            let ph = phase_at(local(x + step * k as f32 / sub as f32));
                            let a = effects::sample(e, ph, 0, n).intensity.unwrap_or(1.0).clamp(0.0, 1.0);
                            peak = peak.max(a);
                            sum += a;
                        }
                        let hh = (body.height() - 4.0) * 0.5;
                        p.rect_filled(
                            Rect::from_min_max(Pos2::new(x, mid - hh * peak), Pos2::new(x + step - 1.0, mid + hh * peak)),
                            CornerRadius::ZERO,
                            Color32::from_white_alpha(70),
                        );
                        let avg = sum / sub as f32;
                        p.rect_filled(
                            Rect::from_min_max(Pos2::new(x, mid - hh * avg), Pos2::new(x + step - 1.0, mid + hh * avg)),
                            CornerRadius::ZERO,
                            Color32::from_white_alpha(150),
                        );
                    }
                    EffectGroup::Color => {
                        let hh = body.height() / rows as f32;
                        for row in 0..rows {
                            let idx = row * n / rows;
                            let mut acc = [0.0f32; 3];
                            for k in 0..sub {
                                let ph = phase_at(local(x + step * k as f32 / sub as f32));
                                let rgb = effects::sample(e, ph, idx, n).rgb.unwrap_or([0.0; 3]);
                                for j in 0..3 {
                                    acc[j] += rgb[j] / sub as f32;
                                }
                            }
                            let col = Color32::from_rgb((acc[0] * 255.0) as u8, (acc[1] * 255.0) as u8, (acc[2] * 255.0) as u8);
                            p.rect_filled(
                                Rect::from_min_size(Pos2::new(x, body.top() + row as f32 * hh), Vec2::new(step - 1.0, hh - 1.0)),
                                CornerRadius::ZERO,
                                col,
                            );
                        }
                    }
                    EffectGroup::Movement => {
                        let s = effects::sample(e, phase_at(local(x)), 0, n);
                        line_a.push(Pos2::new(x, body.bottom() - 2.0 - s.pan.unwrap_or(0.5).clamp(0.0, 1.0) * (body.height() - 4.0)));
                        line_b.push(Pos2::new(x, body.bottom() - 2.0 - s.tilt.unwrap_or(0.5).clamp(0.0, 1.0) * (body.height() - 4.0)));
                    }
                }
                x += step;
            }
            if line_a.len() > 1 {
                p.add(egui::Shape::line(line_b, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(140, 230, 200, 140))));
                p.add(egui::Shape::line(line_a, Stroke::new(1.3_f32, Color32::from_white_alpha(190))));
            }
        }
        Some(FunctionBody::Scene { values, palettes }) => {
            if let Some(col) = scene_rgb(app, &app.project.resolve_scene(values, palettes)) {
                p.rect_filled(
                    Rect::from_min_max(Pos2::new(vis.left(), body.bottom() - 7.0), Pos2::new(vis.right(), body.bottom() - 2.0)),
                    CornerRadius::ZERO,
                    col,
                );
            }
        }
        Some(FunctionBody::Chaser { steps, bpm_mode, .. }) if !steps.is_empty() => {
            let unit = if *bpm_mode { 60.0 / bpm.max(1.0) as f64 } else { 1.0 };
            let total: f64 = steps.iter().map(|s| (s.fade + s.hold) as f64 * unit).sum();
            if total <= 0.05 {
                return;
            }
            let mut tt = 0.0;
            let mut k = 0;
            let start_s = local(vis.left()).max(0.0);
            let loops = (start_s / total).floor();
            tt += loops * total;
            while tt < c.duration && k < 600 {
                for st in steps {
                    let x = lane_x + ((c.start + tt - scroll) * zoom as f64) as f32;
                    if x > vis.right() {
                        return;
                    }
                    if x >= vis.left() {
                        p.line_segment(
                            [Pos2::new(x, body.top() + 2.0), Pos2::new(x, body.bottom() - 2.0)],
                            Stroke::new(1.0_f32, Color32::from_white_alpha(70)),
                        );
                        if let Some(col) = app.project.function(st.function).and_then(|f| match &f.body {
                            FunctionBody::Scene { values, palettes } => scene_rgb(app, &app.project.resolve_scene(values, palettes)),
                            _ => None,
                        }) {
                            let w = (((st.fade + st.hold) as f64 * unit) * zoom as f64) as f32;
                            p.rect_filled(
                                Rect::from_min_max(
                                    Pos2::new(x, body.bottom() - 7.0),
                                    Pos2::new((x + w).min(vis.right()), body.bottom() - 2.0),
                                ),
                                CornerRadius::ZERO,
                                col,
                            );
                        }
                    }
                    tt += (st.fade + st.hold) as f64 * unit;
                    k += 1;
                }
            }
        }
        _ => {}
    }
}

fn timeline(app: &mut App, ui: &mut egui::Ui) {
    let Some(si) = current(app) else { return };
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    let resp = ui.interact(rect, egui::Id::new("show_timeline"), Sense::click_and_drag());
    let show = app.project.shows[si].clone();
    let lane_w = (rect.width() - HEAD_W).max(50.0);
    if app.show_ui.zoom <= 0.0 || app.show_ui.zoom > 1e6 {
        app.show_ui.zoom = (lane_w / show.length.max(60.0) as f32).max(0.005);
    }
    let zoom = app.show_ui.zoom;
    let max_scroll = (show.length - lane_w as f64 / zoom as f64).max(0.0);
    app.show_ui.scroll = app.show_ui.scroll.clamp(0.0, max_scroll);
    let scroll = app.show_ui.scroll;
    let lane_x = rect.left() + HEAD_W;
    let to_x = |s: f64| lane_x + ((s - scroll) * zoom as f64) as f32;
    let to_s = |x: f32| scroll + ((x - lane_x) / zoom) as f64;
    let tracks_top = rect.top() + RULER_H;
    let bottom = rect.bottom() - 30.0 - AUDIO_H;
    let track_area_h = bottom - tracks_top;
    let content_h = show.tracks.len() as f32 * TRACK_H + 48.0;
    app.show_ui.vscroll = app.show_ui.vscroll.clamp(0.0, (content_h - track_area_h).max(0.0));
    let vs = app.show_ui.vscroll;
    let track_y = |i: usize| tracks_top + i as f32 * TRACK_H - vs;
    let track_at = |y: f32| ((y - tracks_top + vs) / TRACK_H).floor();
    let bpm = app.engine.with(|s| s.bpm);
    app.show_ui.view = Some((Rect::from_min_max(Pos2::new(lane_x, tracks_top), Pos2::new(rect.right(), bottom)), scroll, zoom, vs));
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::ZERO, theme::n(20, 20, 23));

    let step = nice_step(zoom);
    let ruler = Rect::from_min_max(Pos2::new(lane_x, rect.top()), Pos2::new(rect.right(), tracks_top));
    p.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.right(), tracks_top)), CornerRadius::ZERO, theme::n(30, 30, 34));
    let pos = position(app);
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + RULER_H / 2.0),
        Align2::LEFT_CENTER,
        fmt_time(pos, true),
        FontId::monospace(13.0),
        theme::BLUE,
    );
    let rp = ui.painter_at(ruler);
    let mut s0 = (scroll / step).floor() * step;
    while to_x(s0) < rect.right() {
        let x = to_x(s0);
        rp.line_segment(
            [Pos2::new(x, tracks_top - 12.0), Pos2::new(x, tracks_top)],
            Stroke::new(1.0_f32, theme::TEXT().gamma_multiply(0.6)),
        );
        rp.text(
            Pos2::new(x + 3.0, rect.top() + 3.0),
            Align2::LEFT_TOP,
            fmt_time(s0, step < 1.0),
            FontId::monospace(10.0),
            theme::TEXT().gamma_multiply(0.8),
        );
        for k in 1..10 {
            let xs = to_x(s0 + step * k as f64 / 10.0);
            let h = if k == 5 { 7.0 } else { 3.5 };
            rp.line_segment([Pos2::new(xs, tracks_top - h), Pos2::new(xs, tracks_top)], Stroke::new(1.0_f32, theme::LINE()));
        }
        s0 += step;
    }
    p.line_segment([Pos2::new(rect.left(), tracks_top), Pos2::new(rect.right(), tracks_top)], Stroke::new(1.0_f32, theme::LINE()));

    let lanes_clip = Rect::from_min_max(Pos2::new(lane_x, tracks_top), Pos2::new(rect.right(), bottom));
    let heads_clip = Rect::from_min_max(Pos2::new(rect.left(), tracks_top), Pos2::new(lane_x, bottom));
    let lp = ui.painter_at(lanes_clip);
    let hp = ui.painter_at(heads_clip);
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let (shift, ctrl_mod) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
    let mut hits: Vec<(Rect, u32, usize)> = Vec::new();
    app.show_ui.clip_rects.clear();
    let mut head_actions: Vec<(usize, u8)> = Vec::new();
    let dragging_move = app.show_ui.drag.as_ref().map(|d| d.mode == Mode::Move).unwrap_or(false);
    for (ti, tr) in show.tracks.iter().enumerate() {
        let y = track_y(ti);
        let lane = Rect::from_min_max(Pos2::new(lane_x, y), Pos2::new(rect.right(), y + TRACK_H));
        lp.rect_filled(lane, CornerRadius::ZERO, if ti % 2 == 0 { theme::n(24, 24, 27) } else { theme::n(21, 21, 24) });
        if ti == app.show_ui.track_sel {
            lp.rect_filled(lane, CornerRadius::ZERO, theme::BLUE.gamma_multiply(0.06));
        }
        if tr.lock {
            let mut x = lane.left() - (lane.left() % 14.0);
            while x < lane.right() {
                lp.line_segment(
                    [Pos2::new(x, lane.bottom()), Pos2::new(x + TRACK_H, lane.top())],
                    Stroke::new(1.0_f32, Color32::from_white_alpha(10)),
                );
                x += 14.0;
            }
        }
        lp.line_segment([lane.left_bottom(), lane.right_bottom()], Stroke::new(1.0_f32, theme::n(14, 14, 16)));
        let head = Rect::from_min_max(Pos2::new(rect.left(), y), Pos2::new(lane_x, y + TRACK_H));
        hp.rect_filled(head, CornerRadius::ZERO, theme::n(34, 34, 38));
        hp.line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0_f32, theme::n(14, 14, 16)));
        let target = ti == app.show_ui.track_sel;
        let badge = Rect::from_min_size(Pos2::new(head.left() + 8.0, head.center().y - 11.0), Vec2::new(30.0, 22.0));
        hp.rect_filled(badge, theme::R, if target { theme::BLUE } else { theme::n(52, 52, 58) });
        hp.text(
            badge.center(),
            Align2::CENTER_CENTER,
            format!("T{}", ti + 1),
            FontId::proportional(11.5),
            if target { Color32::WHITE } else { theme::TEXT() },
        );
        let eye = Pos2::new(head.left() + 54.0, head.center().y);
        let lock = Pos2::new(head.left() + 76.0, head.center().y);
        icon_eye(&hp, eye, !tr.mute, if tr.mute { theme::DIM() } else { theme::TEXT() });
        icon_lock(&hp, lock, tr.lock, if tr.lock { theme::YELLOW } else { theme::DIM() });
        let name_r =
            Rect::from_min_max(Pos2::new(head.left() + 92.0, head.top() + 6.0), Pos2::new(head.right() - 24.0, head.center().y + 2.0));
        let renaming = app.show_ui.rename.as_ref().map(|r| r.0 == ti).unwrap_or(false);
        if !renaming {
            hp.text(name_r.left_center(), Align2::LEFT_CENTER, &tr.name, FontId::proportional(12.5), theme::STRONG());
        }
        hp.text(
            Pos2::new(name_r.left(), head.center().y + 11.0),
            Align2::LEFT_CENTER,
            tf("show.clip_count", &[("n", tr.clips.len().to_string())]),
            FontId::proportional(10.0),
            theme::DIM(),
        );
        let xbox = Rect::from_center_size(head.right_center() - Vec2::new(13.0, 0.0), Vec2::new(18.0, 18.0));
        let over_head = pointer.map(|q| head.contains(q)).unwrap_or(false);
        if over_head {
            for (a, b) in [(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0)), (Vec2::new(-4.0, 4.0), Vec2::new(4.0, -4.0))] {
                hp.line_segment([xbox.center() + a, xbox.center() + b], Stroke::new(1.3_f32, theme::DIM()));
            }
        }
        if resp.double_clicked() {
            if let Some(q) = resp.interact_pointer_pos() {
                if name_r.expand(4.0).contains(q) {
                    head_actions.push((ti, 4));
                }
            }
        } else if resp.clicked() {
            if let Some(q) = resp.interact_pointer_pos() {
                if Rect::from_center_size(eye, Vec2::splat(18.0)).contains(q) {
                    head_actions.push((ti, 1));
                } else if Rect::from_center_size(lock, Vec2::splat(18.0)).contains(q) {
                    head_actions.push((ti, 3));
                } else if xbox.contains(q) && over_head {
                    head_actions.push((ti, 2));
                } else if head.contains(q) {
                    head_actions.push((ti, 0));
                }
            }
        }
        if renaming {
            let mut done = false;
            if let Some((_, text)) = app.show_ui.rename.as_mut() {
                let r = ui.put(name_r, egui::TextEdit::singleline(text).font(FontId::proportional(12.5)));
                r.request_focus();
                if r.lost_focus() {
                    done = true;
                }
            }
            if done {
                if let Some((t2, text)) = app.show_ui.rename.take() {
                    if !text.trim().is_empty() && !ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        push_undo(app);
                        app.project.shows[si].tracks[t2].name = text.trim().to_string();
                        app.touch();
                    }
                }
            }
        }
        for c in &tr.clips {
            let x0 = to_x(c.start);
            let x1 = to_x(c.end());
            if x1 < lane_x || x0 > rect.right() {
                continue;
            }
            let r = Rect::from_min_max(Pos2::new(x0, y + 4.0), Pos2::new(x1.max(x0 + 3.0), y + TRACK_H - 4.0));
            hits.push((r, c.id, ti));
            app.show_ui.clip_rects.push((r.intersect(lanes_clip), c.id));
            let sel = is_sel(app, c.id);
            let fill = clip_fill(app, c);
            let fill = if tr.mute { fill.gamma_multiply(0.35) } else { fill };
            let cp = ui.painter_at(r.intersect(lanes_clip));
            cp.rect_filled(r, CornerRadius::same(3), fill);
            let title = Rect::from_min_size(r.min, Vec2::new(r.width(), 16.0));
            cp.rect_filled(title, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, Color32::from_black_alpha(50));
            let body = Rect::from_min_max(Pos2::new(r.left(), r.top() + 16.0), r.max);
            cp.rect_filled(body, CornerRadius { nw: 0, ne: 0, sw: 3, se: 3 }, Color32::from_black_alpha(55));
            preview(app, &cp, body.shrink2(Vec2::new(1.0, 1.0)), c, scroll, zoom, lane_x, bpm);
            let name = if c.color.is_some() {
                app.project.function(c.function).map(|f| f.name.clone()).unwrap_or_default()
            } else {
                app.function_name(Some(c.function))
            };
            if r.width() > 24.0 {
                let tx = r.left().max(lane_x) + 5.0;
                let nr = cp.text(Pos2::new(tx, r.top() + 8.0), Align2::LEFT_CENTER, &name, FontId::proportional(11.5), Color32::WHITE);
                if r.right().min(rect.right()) - nr.right() > 72.0 {
                    cp.text(
                        Pos2::new(r.right().min(rect.right()) - 5.0, r.top() + 8.0),
                        Align2::RIGHT_CENTER,
                        fmt_time(c.duration, c.duration < 60.0),
                        FontId::monospace(9.5),
                        Color32::from_white_alpha(160),
                    );
                }
            }
            let fw_in = (c.fade_in * zoom as f64) as f32;
            let fw_out = (c.fade_out * zoom as f64) as f32;
            if fw_in > 1.0 {
                cp.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(r.left(), r.bottom()),
                        Pos2::new(r.left() + fw_in.min(r.width()), r.top() + 16.0),
                        Pos2::new(r.left(), r.top() + 16.0),
                    ],
                    Color32::from_black_alpha(110),
                    Stroke::NONE,
                ));
                cp.line_segment(
                    [Pos2::new(r.left(), r.bottom()), Pos2::new(r.left() + fw_in.min(r.width()), r.top() + 16.0)],
                    Stroke::new(1.0_f32, Color32::from_white_alpha(120)),
                );
            }
            if fw_out > 1.0 {
                cp.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(r.right(), r.bottom()),
                        Pos2::new(r.right(), r.top() + 16.0),
                        Pos2::new(r.right() - fw_out.min(r.width()), r.top() + 16.0),
                    ],
                    Color32::from_black_alpha(110),
                    Stroke::NONE,
                ));
                cp.line_segment(
                    [Pos2::new(r.right(), r.bottom()), Pos2::new(r.right() - fw_out.min(r.width()), r.top() + 16.0)],
                    Stroke::new(1.0_f32, Color32::from_white_alpha(120)),
                );
            }
            let hovered_clip = pointer.map(|q| r.contains(q)).unwrap_or(false);
            if (sel || hovered_clip) && r.width() > 34.0 && !tr.lock {
                for hx in [r.left() + fw_in.min(r.width() - 6.0).max(5.0), r.right() - fw_out.min(r.width() - 6.0).max(5.0)] {
                    let h = Rect::from_center_size(Pos2::new(hx, r.top() + 16.0), Vec2::splat(7.0));
                    cp.rect_filled(h, CornerRadius::ZERO, Color32::WHITE);
                    cp.rect_stroke(h, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::BLACK), StrokeKind::Inside);
                }
            }
            cp.rect_stroke(
                r,
                CornerRadius::same(3),
                Stroke::new(if sel { 2.0_f32 } else { 1.0 }, if sel { Color32::WHITE } else { Color32::from_black_alpha(160) }),
                StrokeKind::Inside,
            );
        }
    }
    if dragging_move {
        if let Some(q) = pointer {
            let ti = track_at(q.y);
            if ti >= 0.0 && (ti as usize) < show.tracks.len() {
                let y = track_y(ti as usize);
                lp.rect_stroke(
                    Rect::from_min_max(Pos2::new(lane_x, y), Pos2::new(rect.right(), y + TRACK_H)),
                    CornerRadius::ZERO,
                    Stroke::new(1.0_f32, theme::BLUE.gamma_multiply(0.7)),
                    StrokeKind::Inside,
                );
            }
        }
    }
    for (ti, action) in head_actions {
        match action {
            0 => app.show_ui.track_sel = ti,
            1 => {
                push_undo(app);
                app.project.shows[si].tracks[ti].mute = !app.project.shows[si].tracks[ti].mute;
                app.touch();
            }
            3 => {
                app.project.shows[si].tracks[ti].lock = !app.project.shows[si].tracks[ti].lock;
                app.touch();
            }
            4 => app.show_ui.rename = Some((ti, app.project.shows[si].tracks[ti].name.clone())),
            _ => {
                push_undo(app);
                app.project.shows[si].tracks.remove(ti);
                app.show_ui.track_sel = app.show_ui.track_sel.min(app.project.shows[si].tracks.len().saturating_sub(1));
                clear_sel(app);
                app.touch();
            }
        }
    }
    let add_track = Rect::from_min_size(Pos2::new(rect.left() + 8.0, track_y(show.tracks.len()) + 10.0), Vec2::new(HEAD_W - 16.0, 24.0));
    if add_track.bottom() < bottom {
        let at_r = ui.interact(add_track, egui::Id::new("show_add_track"), Sense::click());
        p.rect_filled(add_track, theme::R, if at_r.hovered() { theme::CARD_HI() } else { theme::CARD() });
        p.rect_stroke(add_track, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
        p.text(add_track.center(), Align2::CENTER_CENTER, t("show.add_track"), FontId::proportional(12.5), theme::TEXT());
        if at_r.clicked() {
            push_undo(app);
            let n = app.project.shows[si].tracks.len() + 1;
            app.project.shows[si].tracks.push(Track { name: format!("{} {n}", t("show.track")), ..Default::default() });
            app.touch();
        }
    }
    audio_lane(app, ui, si, rect, lane_x, bottom, &to_x, &to_s, pos);
    let end_x = to_x(show.length);
    if end_x < rect.right() {
        p.rect_filled(
            Rect::from_min_max(Pos2::new(end_x.max(lane_x), tracks_top), Pos2::new(rect.right(), bottom + AUDIO_H)),
            CornerRadius::ZERO,
            Color32::from_black_alpha(110),
        );
    }
    p.line_segment([Pos2::new(lane_x, rect.top()), Pos2::new(lane_x, bottom + AUDIO_H)], Stroke::new(1.0_f32, theme::n(14, 14, 16)));

    let bar = Rect::from_min_max(Pos2::new(lane_x, rect.bottom() - 22.0), Pos2::new(rect.right() - 8.0, rect.bottom() - 10.0));
    p.rect_filled(bar, CornerRadius::same(6), theme::n(30, 30, 34));
    let visible = lane_w as f64 / zoom as f64;
    let frac_w = (visible / show.length.max(1.0)).min(1.0) as f32;
    let frac_x = (scroll / show.length.max(1.0)) as f32;
    let thumb = Rect::from_min_size(
        Pos2::new(bar.left() + frac_x * bar.width(), bar.top()),
        Vec2::new((frac_w * bar.width()).max(24.0), bar.height()),
    );
    let br = ui.interact(bar, egui::Id::new("show_hbar"), Sense::click_and_drag());
    p.rect_filled(thumb, CornerRadius::same(6), if br.hovered() || br.dragged() { theme::DIM() } else { theme::n(70, 70, 78) });
    for x in [thumb.left() + 5.0, thumb.right() - 5.0] {
        p.circle_filled(Pos2::new(x, thumb.center().y), 3.0, theme::n(150, 150, 160));
    }
    if br.dragged() {
        app.show_ui.scroll += (br.drag_delta().x / bar.width()) as f64 * show.length;
    } else if br.clicked() {
        if let Some(q) = br.interact_pointer_pos() {
            app.show_ui.scroll = ((q.x - bar.left()) / bar.width()) as f64 * show.length - visible / 2.0;
        }
    }
    p.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 16.0),
        Align2::LEFT_CENTER,
        tf("show.length_label", &[("t", fmt_time(show.length, false))]),
        FontId::proportional(11.0),
        theme::DIM(),
    );

    if let Some(sx) = app.show_ui.snap_line {
        let x = to_x(sx);
        if x >= lane_x {
            p.line_segment([Pos2::new(x, tracks_top), Pos2::new(x, bottom + AUDIO_H)], Stroke::new(1.0_f32, theme::ACCENT()));
            for (y, d) in [(tracks_top, 1.0), (bottom + AUDIO_H, -1.0)] {
                p.add(egui::Shape::convex_polygon(
                    vec![Pos2::new(x - 5.0, y), Pos2::new(x + 5.0, y), Pos2::new(x, y + 6.0 * d)],
                    theme::ACCENT(),
                    Stroke::NONE,
                ));
            }
        }
    }
    let px = to_x(pos);
    if px >= lane_x && px <= rect.right() {
        p.line_segment([Pos2::new(px, tracks_top), Pos2::new(px, bottom + AUDIO_H)], Stroke::new(1.0_f32, theme::BLUE));
        p.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(px - 7.0, rect.top() + 12.0),
                Pos2::new(px + 7.0, rect.top() + 12.0),
                Pos2::new(px + 7.0, rect.top() + 21.0),
                Pos2::new(px, tracks_top),
                Pos2::new(px - 7.0, rect.top() + 21.0),
            ],
            theme::BLUE,
            Stroke::NONE,
        ));
    }
    let playing = app.engine.with(|s| s.show_playing()) == app.show_ui.show;
    if playing {
        if px > rect.right() - 40.0 || px < lane_x {
            app.show_ui.scroll = pos - (lane_w as f64 * 0.1) / zoom as f64;
        }
        crate::perf::animate(ui.ctx());
    }

    let snap_px = 8.0;
    let moving: Vec<u32> = app
        .show_ui
        .drag
        .as_ref()
        .map(|d| if d.mode == Mode::Move { d.group.iter().map(|g| g.0).collect() } else { vec![d.clip] })
        .unwrap_or_default();
    let mut edges: Vec<f64> = vec![0.0, pos];
    for tr in &show.tracks {
        for c in &tr.clips {
            if !moving.contains(&c.id) {
                edges.push(c.start);
                edges.push(c.end());
            }
        }
    }
    let snap_on = app.show_ui.snap;
    let snap = |v: f64| -> (f64, bool) {
        if !snap_on {
            return (v, false);
        }
        let mut best = v;
        let mut bd = snap_px as f64 / zoom as f64;
        let mut hit = false;
        for e in &edges {
            let d = (v - e).abs();
            if d < bd {
                bd = d;
                best = *e;
                hit = true;
            }
        }
        (best, hit)
    };
    let locked = |ti: usize| show.tracks.get(ti).map(|t| t.lock).unwrap_or(false);

    if resp.drag_started_by(egui::PointerButton::Primary) {
        if let Some(q) = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos()) {
            if ruler.contains(q) {
                app.show_ui.drag =
                    Some(Drag { clip: 0, mode: Mode::Scrub, grab: 0.0, start: 0.0, dur: 0.0, track: 0, from: q, group: Vec::new() });
            } else if let Some((r, id, ti)) = hits.iter().rev().find(|h| h.0.contains(q) && lanes_clip.contains(q)).copied() {
                if !locked(ti) {
                    if let Some(c) = clip_track(app, id).map(|x| x.1) {
                        if !is_sel(app, id) {
                            if shift || ctrl_mod {
                                app.show_ui.multi.push(id);
                                app.show_ui.selected = Some(id);
                            } else {
                                select_only(app, id);
                            }
                        } else {
                            app.show_ui.selected = Some(id);
                        }
                        app.show_ui.track_sel = ti;
                        let fw_in = (c.fade_in * zoom as f64) as f32;
                        let fw_out = (c.fade_out * zoom as f64) as f32;
                        let hin = Pos2::new(r.left() + fw_in.min(r.width() - 6.0).max(5.0), r.top() + 16.0);
                        let hout = Pos2::new(r.right() - fw_out.min(r.width() - 6.0).max(5.0), r.top() + 16.0);
                        let mode = if r.width() > 34.0 && (q - hin).length() < 7.0 {
                            Mode::FadeIn
                        } else if r.width() > 34.0 && (q - hout).length() < 7.0 {
                            Mode::FadeOut
                        } else if q.x - r.left() < 7.0 && r.width() > 16.0 {
                            Mode::Left
                        } else if r.right() - q.x < 7.0 && r.width() > 16.0 {
                            Mode::Right
                        } else {
                            Mode::Move
                        };
                        let group: Vec<(u32, usize, f64)> = if mode == Mode::Move {
                            selection(app)
                                .iter()
                                .filter_map(|gid| clip_track(app, *gid).filter(|(gt, _)| !locked(*gt)).map(|(gt, gc)| (*gid, gt, gc.start)))
                                .collect()
                        } else {
                            Vec::new()
                        };
                        push_undo(app);
                        app.show_ui.drag = Some(Drag {
                            clip: id,
                            mode,
                            grab: to_s(q.x) - c.start,
                            start: c.start,
                            dur: c.duration,
                            track: ti,
                            from: q,
                            group,
                        });
                    }
                }
            } else if lanes_clip.contains(q) {
                if !(shift || ctrl_mod) {
                    clear_sel(app);
                }
                let base = app.show_ui.multi.clone();
                app.show_ui.drag = Some(Drag {
                    clip: 0,
                    mode: Mode::Marquee,
                    grab: 0.0,
                    start: 0.0,
                    dur: 0.0,
                    track: 0,
                    from: q,
                    group: base.into_iter().map(|i| (i, 0, 0.0)).collect(),
                });
            }
        }
    } else if resp.clicked_by(egui::PointerButton::Primary) {
        if let Some(q) = resp.interact_pointer_pos() {
            if ruler.contains(q) {
                seek(app, to_s(q.x).clamp(0.0, show.length));
            } else if let Some((_, id, ti)) = hits.iter().rev().find(|h| h.0.contains(q) && lanes_clip.contains(q)).copied() {
                if shift || ctrl_mod {
                    if is_sel(app, id) {
                        app.show_ui.multi.retain(|x| *x != id);
                        if app.show_ui.selected == Some(id) {
                            app.show_ui.selected = app.show_ui.multi.last().copied();
                        }
                    } else {
                        app.show_ui.multi.push(id);
                        app.show_ui.selected = Some(id);
                    }
                } else {
                    select_only(app, id);
                }
                app.show_ui.track_sel = ti;
            } else if lanes_clip.contains(q) {
                clear_sel(app);
                let ti = track_at(q.y);
                if ti >= 0.0 && (ti as usize) < show.tracks.len() {
                    app.show_ui.track_sel = ti as usize;
                }
                seek(app, to_s(q.x).clamp(0.0, show.length));
            }
        }
    }
    if resp.double_clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            if let Some((_, id, _)) = hits.iter().rev().find(|h| h.0.contains(q) && lanes_clip.contains(q)).copied() {
                if let Some((_, c)) = clip_track(app, id) {
                    if c.color.is_none() {
                        app.fns.selected = Some(c.function);
                        app.tab = Tab::Functions;
                    }
                }
            }
        }
    }
    app.show_ui.snap_line = None;
    if let Some(d) = app.show_ui.drag.clone() {
        if ui.input(|i| i.pointer.primary_down()) {
            if let Some(q) = ui.input(|i| i.pointer.interact_pos()) {
                let s = to_s(q.x);
                match d.mode {
                    Mode::Scrub => seek(app, s.clamp(0.0, show.length)),
                    Mode::Marquee => {
                        let r = Rect::from_two_pos(d.from, q);
                        lp.rect_filled(r, CornerRadius::ZERO, theme::BLUE.gamma_multiply(0.12));
                        lp.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::BLUE), StrokeKind::Inside);
                        let mut sel: Vec<u32> = d.group.iter().map(|g| g.0).collect();
                        for (cr, id, ti) in &hits {
                            if cr.intersects(r) && !locked(*ti) && !sel.contains(id) {
                                sel.push(*id);
                            }
                        }
                        app.show_ui.selected = sel.last().copied();
                        app.show_ui.multi = sel;
                    }
                    Mode::Move => {
                        let raw = (s - d.grab).max(0.0);
                        let (a, ha) = snap(raw);
                        let (b0, hb) = snap(raw + d.dur);
                        let b = (b0 - d.dur).max(0.0);
                        let ns = if ha && (!hb || (a - raw).abs() <= (b - raw).abs()) {
                            app.show_ui.snap_line = Some(a);
                            a
                        } else if hb {
                            app.show_ui.snap_line = Some(b0);
                            b
                        } else {
                            raw
                        };
                        let min_start = d.group.iter().map(|g| g.2).fold(f64::MAX, f64::min);
                        let dt = (ns - d.start).max(-min_start);
                        let n = show.tracks.len() as i64;
                        let target = (track_at(q.y) as i64).clamp(0, n - 1);
                        let mut dtr = target - d.track as i64;
                        let lo = d.group.iter().map(|g| g.1 as i64).min().unwrap_or(0);
                        let hi = d.group.iter().map(|g| g.1 as i64).max().unwrap_or(0);
                        dtr = dtr.clamp(-lo, n - 1 - hi);
                        if d.group.iter().any(|g| locked((g.1 as i64 + dtr) as usize)) {
                            dtr = 0;
                        }
                        let mut moved = Vec::new();
                        for tr in app.project.shows[si].tracks.iter_mut() {
                            let mut keep = Vec::new();
                            for c in tr.clips.drain(..) {
                                if d.group.iter().any(|g| g.0 == c.id) {
                                    moved.push(c);
                                } else {
                                    keep.push(c);
                                }
                            }
                            tr.clips = keep;
                        }
                        for mut c in moved {
                            if let Some(g) = d.group.iter().find(|g| g.0 == c.id) {
                                c.start = g.2 + dt;
                                let ti = (g.1 as i64 + dtr) as usize;
                                if c.end() > app.project.shows[si].length {
                                    app.project.shows[si].length = (c.end() / 600.0).ceil() * 600.0;
                                }
                                app.project.shows[si].tracks[ti].clips.push(c);
                            }
                        }
                        app.show_ui.track_sel = (d.track as i64 + dtr) as usize;
                        app.touch();
                    }
                    Mode::Left => {
                        let end = d.start + d.dur;
                        let (v, hit) = snap(s);
                        if hit {
                            app.show_ui.snap_line = Some(v);
                        }
                        let ns = v.clamp(0.0, end - 0.2);
                        if let Some(m) = clip_mut(app, d.clip) {
                            m.start = ns;
                            m.duration = end - ns;
                            m.fade_in = m.fade_in.min(m.duration);
                        }
                        app.touch();
                    }
                    Mode::Right => {
                        let (v, hit) = snap(s);
                        if hit {
                            app.show_ui.snap_line = Some(v);
                        }
                        let ne = v.max(d.start + 0.2);
                        if let Some(m) = clip_mut(app, d.clip) {
                            m.duration = ne - d.start;
                            m.fade_out = m.fade_out.min(m.duration);
                        }
                        if ne > app.project.shows[si].length {
                            app.project.shows[si].length = (ne / 600.0).ceil() * 600.0;
                        }
                        app.touch();
                    }
                    Mode::FadeIn | Mode::FadeOut => {
                        if let Some(m) = clip_mut(app, d.clip) {
                            if d.mode == Mode::FadeIn {
                                m.fade_in = ((s - m.start) * 10.0).round().max(0.0) / 10.0;
                                m.fade_in = m.fade_in.min(m.duration - m.fade_out);
                            } else {
                                m.fade_out = ((m.end() - s) * 10.0).round().max(0.0) / 10.0;
                                m.fade_out = m.fade_out.min(m.duration - m.fade_in);
                            }
                        }
                        ctx_cursor(ui, egui::CursorIcon::ResizeHorizontal);
                        app.touch();
                    }
                }
            }
        } else {
            if d.mode == Mode::Marquee && app.show_ui.multi.is_empty() {
                app.show_ui.selected = None;
            }
            app.show_ui.drag = None;
        }
    }
    if let Some(q) = pointer {
        if lanes_clip.contains(q) && app.show_ui.drag.is_none() {
            if let Some((r, _, ti)) = hits.iter().rev().find(|h| h.0.contains(q)) {
                if !locked(*ti) && (q.x - r.left() < 7.0 || r.right() - q.x < 7.0) && r.width() > 16.0 {
                    ctx_cursor(ui, egui::CursorIcon::ResizeHorizontal);
                }
            }
        }
    }
    let released = ui.input(|i| i.pointer.any_released());
    let over = pointer.map(|q| rect.contains(q)).unwrap_or(false);
    let dropped = if released && over { egui::DragAndDrop::take_payload::<LibItem>(ui.ctx()) } else { None };
    if let Some(item) = dropped {
        if let Some(q) = pointer {
            let ti = track_at(q.y).max(0.0) as usize;
            let at = if q.x > lane_x { snap(to_s(q.x).max(0.0)).0 } else { pos };
            push_undo(app);
            add_item(app, (*item).clone(), at, ti);
        }
    }
    if egui::DragAndDrop::has_payload_of_type::<LibItem>(ui.ctx()) {
        if let Some(q) = pointer.filter(|q| lanes_clip.contains(*q)) {
            let ti = track_at(q.y);
            if ti >= 0.0 && (ti as usize) < show.tracks.len() {
                let y = track_y(ti as usize);
                lp.rect_filled(
                    Rect::from_min_max(Pos2::new(q.x, y + 4.0), Pos2::new(q.x + (30.0 * zoom).max(20.0), y + TRACK_H - 4.0)),
                    CornerRadius::same(3),
                    theme::ACCENT().gamma_multiply(0.35),
                );
            }
            p.line_segment([Pos2::new(q.x, tracks_top), Pos2::new(q.x, bottom)], Stroke::new(1.0_f32, theme::ACCENT()));
        }
    }

    let hovered = pointer.map(|q| rect.contains(q)).unwrap_or(false);
    let (scroll_d, ctrl, sec_pressed, sec_down, delta) = ui.input(|i| {
        (
            i.smooth_scroll_delta,
            i.modifiers.ctrl || i.modifiers.alt,
            i.pointer.button_pressed(egui::PointerButton::Secondary),
            i.pointer.secondary_down(),
            i.pointer.delta(),
        )
    });
    let was = app.show_ui.panning;
    if sec_pressed && hovered {
        app.show_ui.panning = true;
    }
    if !sec_down {
        app.show_ui.panning = false;
    }
    if app.show_ui.panning && was {
        app.show_ui.scroll -= (delta.x / zoom) as f64;
        app.show_ui.vscroll -= delta.y;
        ctx_cursor(ui, egui::CursorIcon::Grabbing);
    } else if hovered && scroll_d != Vec2::ZERO {
        if ctrl {
            let anchor = pointer.map(|q| to_s(q.x)).unwrap_or(scroll);
            let factor = (1.0 + scroll_d.y * 0.004).clamp(0.5, 2.0);
            let nz = (zoom * factor).clamp(0.005, 40.0);
            app.show_ui.zoom = nz;
            if let Some(q) = pointer {
                app.show_ui.scroll = anchor - ((q.x - lane_x) / nz) as f64;
            }
        } else if shift || pointer.map(|q| q.x < lane_x).unwrap_or(false) {
            app.show_ui.vscroll -= scroll_d.y + scroll_d.x;
        } else {
            app.show_ui.scroll -= ((scroll_d.y + scroll_d.x) / zoom) as f64;
        }
    }
}

fn ctx_cursor(ui: &egui::Ui, c: egui::CursorIcon) {
    ui.ctx().set_cursor_icon(c);
}

fn inspector(app: &mut App, ui: &mut egui::Ui) {
    let count = selection(app).len();
    if count == 0 && app.show_ui.audio_sel {
        audio_inspector(app, ui);
        return;
    }
    if count > 1 {
        ui.heading(tf("show.n_selected", &[("n", count.to_string())]));
        ui.add_space(6.0);
        ui.label(RichText::new(t("show.multi_hint")).color(theme::DIM()));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(t("vc.duplicate")).on_hover_text("Ctrl+D").clicked() {
                duplicate_selected(app);
            }
            if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::RED))).clicked() {
                delete_selected(app);
            }
        });
        return;
    }
    let Some(id) = app.show_ui.selected else {
        ui.heading(t("show.clip"));
        ui.add_space(6.0);
        ui.label(RichText::new(t("show.no_clip")).color(theme::DIM()));
        ui.add_space(14.0);
        theme::section(ui, &t("show.keys"));
        ui.add_space(4.0);
        egui::Grid::new("show_keys").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
            for (k, v) in [
                ("Space", "show.k_play"),
                ("Ctrl+K", "show.k_split"),
                ("Ctrl+Z / Ctrl+Y", "show.k_undo"),
                ("Ctrl+C / X / V", "show.k_copy"),
                ("Ctrl+D", "show.k_dup"),
                ("Ctrl+A", "show.k_all"),
                ("Delete", "show.k_delete"),
                ("+ / − / \\", "show.k_zoom"),
                ("← / →", "show.k_step"),
                ("Shift+Click", "show.k_multi"),
            ] {
                ui.label(RichText::new(k).monospace().size(11.5).color(theme::TEXT()));
                ui.label(RichText::new(t(v)).size(12.0).color(theme::DIM()));
                ui.end_row();
            }
        });
        return;
    };
    let Some((_, mut c)) = clip_track(app, id) else {
        app.show_ui.selected = None;
        return;
    };
    let before = c.clone();
    ui.horizontal(|ui| {
        ui.heading(t("show.clip"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::close_x(ui, "show_insp_x").clicked() {
                clear_sel(app);
            }
        });
    });
    ui.add_space(6.0);
    if c.color.is_none() {
        ui.label(RichText::new(t("vc.function")).color(theme::DIM()));
        let mut f = Some(c.function);
        if super::console::function_combo(ui, app, "clip_fn", &mut f, None) {
            if let Some(f) = f {
                c.function = f;
            }
        }
    }
    egui::Grid::new("clip_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(RichText::new(t("show.start")).color(theme::DIM()));
        ui.add(egui::DragValue::new(&mut c.start).range(0.0..=86400.0).speed(0.1).custom_formatter(|v, _| fmt_time(v, true)));
        ui.end_row();
        ui.label(RichText::new(t("show.duration")).color(theme::DIM()));
        ui.add(egui::DragValue::new(&mut c.duration).range(0.2..=86400.0).speed(0.1).custom_formatter(|v, _| fmt_time(v, true)));
        ui.end_row();
        ui.label(RichText::new(t("fn.fade_in")).color(theme::DIM()));
        ui.add(egui::DragValue::new(&mut c.fade_in).range(0.0..=600.0).speed(0.05).suffix(" s").max_decimals(1));
        ui.end_row();
        ui.label(RichText::new(t("fn.fade_out")).color(theme::DIM()));
        ui.add(egui::DragValue::new(&mut c.fade_out).range(0.0..=600.0).speed(0.05).suffix(" s").max_decimals(1));
        ui.end_row();
    });
    let mut recolor = false;
    if let Some(cc) = c.color.as_mut() {
        ui.add_space(8.0);
        theme::section(ui, &t("show.color"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            for (k, col) in COLORS {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
                ui.painter().rect_filled(r, theme::R, theme::rgb(col));
                ui.painter().rect_stroke(
                    r,
                    theme::R,
                    Stroke::new(if cc.color == col { 2.0_f32 } else { 1.0 }, if cc.color == col { theme::STRONG() } else { theme::LINE() }),
                    StrokeKind::Inside,
                );
                if resp.on_hover_text(t(k)).clicked() {
                    cc.color = col;
                    recolor = true;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("show.custom_color")).color(theme::DIM()));
            if egui::color_picker::color_edit_button_srgb(ui, &mut cc.color).changed() {
                recolor = true;
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(t("fx.fixtures")).color(theme::DIM()));
        ui.horizontal_wrapped(|ui| {
            for f in
                app.project.fixtures.iter().filter(|f| f.has(ChannelKind::Red) && f.has(ChannelKind::Green) && f.has(ChannelKind::Blue))
            {
                let mut on = cc.fixtures.contains(&f.id);
                if ui.toggle_value(&mut on, &f.name).changed() {
                    if on {
                        cc.fixtures.push(f.id);
                    } else {
                        cc.fixtures.retain(|x| *x != f.id);
                    }
                    recolor = true;
                }
            }
        });
    }
    if recolor {
        if let Some(cc) = &c.color {
            let (col, fx) = (cc.color, cc.fixtures.clone());
            c.function = color_scene(app, col, &fx, Some(c.function));
        }
        app.touch();
    }
    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        if c.color.is_none() && ui.button(t("show.open_function")).clicked() {
            app.fns.selected = Some(c.function);
            app.tab = Tab::Functions;
        }
        if ui.button(t("vc.duplicate")).on_hover_text("Ctrl+D").clicked() {
            duplicate_selected(app);
        }
        if ui.button(t("show.split")).on_hover_text("Ctrl+K").clicked() {
            split_at_playhead(app);
        }
        if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::RED))).on_hover_text(t("vc.delete_key")).clicked() {
            delete_selected(app);
        }
    });
    if c != before && app.show_ui.selected == Some(id) {
        if let Some(m) = clip_mut(app, id) {
            *m = c;
        }
        app.touch();
    }
}

fn is_audio(p: &std::path::Path) -> bool {
    p.extension().and_then(|e| e.to_str()).map(|e| AUDIO_EXT.contains(&e.to_ascii_lowercase().as_str())).unwrap_or(false)
}

pub fn resolve_audio(app: &App, raw: &str) -> String {
    if raw.is_empty() || std::path::Path::new(raw).exists() {
        return raw.to_string();
    }
    if let (Some(dir), Some(name)) = (app.path.as_ref().and_then(|p| p.parent()), std::path::Path::new(raw).file_name()) {
        let near = dir.join(name);
        if near.exists() {
            return near.to_string_lossy().to_string();
        }
    }
    raw.to_string()
}

fn set_audio(app: &mut App, path: String) {
    let Some(si) = current(app) else { return };
    push_undo(app);
    let keep = app.project.shows[si].audio.clone();
    app.audio_lib.forget(&path);
    app.project.shows[si].audio = Some(crate::model::AudioTrack {
        path,
        offset: keep.as_ref().map(|a| a.offset).unwrap_or(0.0),
        volume: keep.as_ref().map(|a| a.volume).unwrap_or(1.0),
        mute: false,
    });
    clear_sel(app);
    app.show_ui.audio_sel = true;
    app.player.retry();
    app.touch();
}

fn pick_audio(app: &mut App) {
    if app.ses.is_guest() {
        app.notice(t("ses.audio_on_host"));
        return;
    }
    let file = rfd::FileDialog::new().add_filter(t("show.audio_files"), &AUDIO_EXT).pick_file();
    if let Some(f) = file {
        set_audio(app, f.to_string_lossy().to_string());
    }
}

fn remove_audio(app: &mut App) {
    let Some(si) = current(app) else { return };
    if app.project.shows[si].audio.is_none() {
        return;
    }
    push_undo(app);
    app.project.shows[si].audio = None;
    app.show_ui.audio_sel = false;
    app.player.stop();
    app.touch();
}

fn audio_duration(app: &mut App, path: &str) -> Option<f64> {
    match app.audio_lib.get(path) {
        crate::audio::Load::Ready(w) => Some(w.duration),
        _ => None,
    }
}

pub fn audio_sync(app: &mut App) {
    let playing = app.engine.with(|s| s.show_playing().and_then(|id| s.show_position(id).map(|p| (id, p))));
    let want = playing.and_then(|(id, pos)| {
        let a = app.project.shows.iter().find(|s| s.id == id)?.audio.clone()?;
        if a.mute || a.path.is_empty() {
            return None;
        }
        let path = resolve_audio(app, &a.path);
        let dur = match app.audio_lib.get(&path) {
            crate::audio::Load::Ready(w) => w.duration,
            crate::audio::Load::Loading => f64::INFINITY,
            crate::audio::Load::Failed(_) => return None,
        };
        let fp = pos - a.offset;
        if fp < 0.0 || fp >= dur {
            return None;
        }
        Some((id, path, fp, pos, a.volume, a.offset))
    });
    let Some((id, path, fp, pos, vol, off)) = want else {
        if app.player.playing().is_some() {
            app.player.stop();
        }
        return;
    };
    let current = if app.player.playing() == Some(path.as_str()) { app.player.position() } else { None };
    match current {
        Some(ap) if (fp - ap).abs() <= 0.25 => {
            let d = ap - fp;
            if d.abs() > 0.012 {
                app.engine.with(|s| s.show_nudge(id, pos + d * 0.35));
            }
            app.player.set_volume(vol);
            let _ = off;
        }
        _ => app.player.play(&path, fp, vol),
    }
    if std::env::var_os("NMDX_AUDIO_DEBUG").is_some() {
        eprintln!("audio show={pos:.3} file={fp:.3} player={:?} err={:?}", app.player.position(), app.player.error);
    }
}

#[allow(clippy::too_many_arguments)]
fn audio_lane(
    app: &mut App,
    ui: &mut egui::Ui,
    si: usize,
    rect: Rect,
    lane_x: f32,
    top: f32,
    to_x: &dyn Fn(f64) -> f32,
    to_s: &dyn Fn(f32) -> f64,
    playhead: f64,
) {
    let head = Rect::from_min_max(Pos2::new(rect.left(), top), Pos2::new(lane_x, top + AUDIO_H));
    let lane = Rect::from_min_max(Pos2::new(lane_x, top), Pos2::new(rect.right(), top + AUDIO_H));
    let p = ui.painter_at(Rect::from_min_max(head.min, lane.max));
    let sel = app.show_ui.audio_sel && selection(app).is_empty();
    p.line_segment([Pos2::new(rect.left(), top), Pos2::new(rect.right(), top)], Stroke::new(1.0_f32, theme::LINE()));
    p.rect_filled(lane, CornerRadius::ZERO, theme::n(18, 18, 21));
    p.rect_filled(head, CornerRadius::ZERO, theme::n(34, 34, 38));
    let audio = app.project.shows[si].audio.clone();
    let badge = Rect::from_min_size(Pos2::new(head.left() + 8.0, head.center().y - 11.0), Vec2::new(30.0, 22.0));
    p.rect_filled(badge, theme::R, if sel { theme::GREEN } else { theme::n(52, 52, 58) });
    p.text(badge.center(), Align2::CENTER_CENTER, "A", FontId::proportional(11.5), if sel { Color32::WHITE } else { theme::TEXT() });
    let eye = Pos2::new(head.left() + 54.0, head.center().y);
    let muted = audio.as_ref().map(|a| a.mute).unwrap_or(false);
    if audio.is_some() {
        icon_eye(&p, eye, !muted, if muted { theme::DIM() } else { theme::TEXT() });
    }
    let name = audio
        .as_ref()
        .and_then(|a| std::path::Path::new(&a.path).file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| t("show.audio"));
    let name_r = Rect::from_min_max(Pos2::new(head.left() + 70.0, head.top()), Pos2::new(head.right() - 6.0, head.bottom()));
    let hp = ui.painter_at(name_r);
    hp.text(
        Pos2::new(name_r.left(), head.center().y - 7.0),
        Align2::LEFT_CENTER,
        t("show.audio"),
        FontId::proportional(12.5),
        theme::STRONG(),
    );
    if audio.is_some() {
        hp.text(Pos2::new(name_r.left(), head.center().y + 9.0), Align2::LEFT_CENTER, &name, FontId::proportional(11.0), theme::DIM());
    }
    let head_r = ui.interact(head, egui::Id::new("show_audio_head"), Sense::click());
    let eye_r = ui.interact(Rect::from_center_size(eye, Vec2::splat(18.0)), egui::Id::new("show_audio_eye"), Sense::click());
    if audio.is_some() && eye_r.clicked() {
        push_undo(app);
        if let Some(a) = app.project.shows[si].audio.as_mut() {
            a.mute = !a.mute;
        }
        app.touch();
    }
    if head_r.clicked() {
        clear_sel(app);
        app.show_ui.audio_sel = audio.is_some();
        if audio.is_none() {
            pick_audio(app);
        }
    }
    let lp = ui.painter_at(lane);
    let lane_r = ui.interact(lane, egui::Id::new("show_audio_lane"), Sense::click());
    let Some(a) = audio else {
        let r = lane_r;
        let col = if r.hovered() { theme::TEXT() } else { theme::DIM() };
        lp.rect_stroke(
            lane.shrink(6.0),
            theme::R,
            Stroke::new(1.0_f32, if r.hovered() { theme::LINE() } else { theme::n(34, 34, 38) }),
            StrokeKind::Inside,
        );
        lp.text(lane.center(), Align2::CENTER_CENTER, t("show.audio_empty"), FontId::proportional(12.0), col);
        if r.clicked() {
            pick_audio(app);
        }
        return;
    };
    let path = resolve_audio(app, &a.path);
    let load = app.audio_lib.get(&path);
    let dur = match &load {
        crate::audio::Load::Ready(w) => w.duration,
        _ => 30.0,
    };
    let x0 = to_x(a.offset);
    let x1 = to_x(a.offset + dur);
    let body = Rect::from_min_max(Pos2::new(x0, lane.top() + 4.0), Pos2::new(x1.max(x0 + 3.0), lane.bottom() - 4.0));
    let base = if muted { theme::n(60, 60, 66) } else { theme::GREEN };
    lp.rect_filled(body, theme::R, base.gamma_multiply(if sel { 0.32 } else { 0.2 }));
    lp.rect_stroke(
        body,
        theme::R,
        Stroke::new(if sel { 1.5_f32 } else { 1.0_f32 }, base.gamma_multiply(if sel { 1.0_f32 } else { 0.6_f32 })),
        StrokeKind::Inside,
    );
    match &load {
        crate::audio::Load::Ready(w) => {
            let vis_l = body.left().max(lane.left());
            let vis_r = body.right().min(lane.right());
            let mid = body.center().y;
            let half = body.height() / 2.0 - 3.0;
            let wave_col = base.gamma_multiply(if muted { 0.6 } else { 0.95 });
            let mut x = vis_l;
            while x < vis_r {
                let ta = to_s(x) - a.offset;
                let tb = to_s(x + 2.0) - a.offset;
                let v = w.peak(ta.max(0.0), tb.max(0.0)) * a.volume.min(1.0).max(0.15);
                let h = (v * half).max(0.5);
                lp.line_segment([Pos2::new(x, mid - h), Pos2::new(x, mid + h)], Stroke::new(1.0_f32, wave_col));
                x += 2.0;
            }
        }
        crate::audio::Load::Loading => {
            lp.text(
                Pos2::new(body.left().max(lane.left()) + 8.0, body.center().y),
                Align2::LEFT_CENTER,
                t("show.audio_loading"),
                FontId::proportional(11.5),
                theme::DIM(),
            );
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        crate::audio::Load::Failed(e) => {
            let msg = if app.ses.is_guest() {
                t("ses.audio_on_host")
            } else if std::path::Path::new(&path).exists() {
                tf("show.audio_failed", &[("e", e.clone())])
            } else {
                t("show.audio_missing")
            };
            lp.text(Pos2::new(lane.left() + 8.0, lane.center().y), Align2::LEFT_CENTER, msg, FontId::proportional(11.5), theme::RED);
        }
    }
    let label_x = body.left().max(lane.left()) + 6.0;
    lp.text(Pos2::new(label_x, body.top() + 8.0), Align2::LEFT_CENTER, &name, FontId::proportional(10.5), theme::TEXT());
    let r = ui.interact(body.intersect(lane), egui::Id::new("show_audio_body"), Sense::click_and_drag());
    if r.hovered() {
        ctx_cursor(ui, egui::CursorIcon::Grab);
    }
    if r.drag_started() {
        push_undo(app);
        clear_sel(app);
        app.show_ui.audio_sel = true;
        app.show_ui.audio_drag = Some((a.offset, r.interact_pointer_pos().map(|q| q.x).unwrap_or(0.0)));
    }
    if let (Some((start, sx)), Some(q)) = (app.show_ui.audio_drag, r.interact_pointer_pos()) {
        if r.dragged() {
            ctx_cursor(ui, egui::CursorIcon::Grabbing);
            let mut off = start + (to_s(q.x) - to_s(sx));
            app.show_ui.snap_line = None;
            if app.show_ui.snap {
                let tol = (to_s(lane_x + 8.0) - to_s(lane_x)).abs();
                let mut cands = vec![0.0, playhead];
                for tr in &app.project.shows[si].tracks {
                    for c in &tr.clips {
                        cands.push(c.start);
                    }
                }
                if let Some(best) =
                    cands.into_iter().filter(|c| (off - c).abs() <= tol).min_by(|x, y| (off - x).abs().total_cmp(&(off - y).abs()))
                {
                    off = best;
                    app.show_ui.snap_line = Some(best);
                }
            }
            if let Some(au) = app.project.shows[si].audio.as_mut() {
                au.offset = off;
            }
        }
    }
    if r.drag_stopped() {
        app.show_ui.audio_drag = None;
        app.show_ui.snap_line = None;
        app.touch();
    }
    if r.clicked() {
        clear_sel(app);
        app.show_ui.audio_sel = true;
    }
    let menu = |ui: &mut egui::Ui, app: &mut App| {
        if ui.button(t("show.audio_replace")).clicked() {
            ui.close_menu();
            pick_audio(app);
        }
        if ui.button(t("show.audio_at_playhead")).clicked() {
            ui.close_menu();
            push_undo(app);
            if let Some(au) = app.project.shows[si].audio.as_mut() {
                au.offset = playhead;
            }
            app.touch();
        }
        if ui.button(t("show.audio_fit")).clicked() {
            ui.close_menu();
            push_undo(app);
            let end = app.project.shows[si].audio.as_ref().map(|a| a.offset + dur).unwrap_or(0.0);
            if end > 1.0 {
                app.project.shows[si].length = end;
            }
            app.touch();
        }
        ui.separator();
        if ui.button(RichText::new(t("show.audio_remove")).color(theme::RED)).clicked() {
            ui.close_menu();
            remove_audio(app);
        }
    };
    r.context_menu(|ui| menu(ui, app));
    lane_r.context_menu(|ui| menu(ui, app));
    if lane_r.clicked() {
        clear_sel(app);
    }
}

fn audio_inspector(app: &mut App, ui: &mut egui::Ui) {
    let Some(si) = current(app) else { return };
    let Some(a) = app.project.shows[si].audio.clone() else {
        app.show_ui.audio_sel = false;
        return;
    };
    let path = resolve_audio(app, &a.path);
    let dur = audio_duration(app, &path);
    ui.horizontal(|ui| {
        ui.heading(t("show.audio"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::close_x(ui, "show_audio_x").clicked() {
                clear_sel(app);
            }
        });
    });
    ui.add_space(4.0);
    let name = std::path::Path::new(&a.path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    ui.label(RichText::new(name).color(theme::STRONG()));
    ui.label(RichText::new(&a.path).size(11.0).color(theme::DIM()));
    ui.add_space(8.0);
    let mut b = a.clone();
    egui::Grid::new("show_audio_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        ui.label(t("show.audio_length"));
        ui.label(dur.map(|d| fmt_time(d, true)).unwrap_or_else(|| t("show.audio_loading")));
        ui.end_row();
        ui.label(t("show.audio_start"));
        ui.add(egui::DragValue::new(&mut b.offset).speed(0.01).range(-36000.0..=36000.0).suffix(" s").fixed_decimals(2));
        ui.end_row();
        ui.label(t("show.audio_volume"));
        let mut pct = b.volume * 100.0;
        if ui.add(egui::Slider::new(&mut pct, 0.0..=150.0).suffix(" %").fixed_decimals(0)).changed() {
            b.volume = pct / 100.0;
        }
        ui.end_row();
        ui.label(t("show.audio_mute"));
        ui.checkbox(&mut b.mute, "");
        ui.end_row();
    });
    if b != a {
        if let Some(au) = app.project.shows[si].audio.as_mut() {
            *au = b;
        }
        app.touch();
    }
    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("show.audio_at_playhead")).clicked() {
            let ph = position(app);
            push_undo(app);
            if let Some(au) = app.project.shows[si].audio.as_mut() {
                au.offset = ph;
            }
            app.touch();
        }
        if ui.button(t("show.audio_at_zero")).clicked() {
            push_undo(app);
            if let Some(au) = app.project.shows[si].audio.as_mut() {
                au.offset = 0.0;
            }
            app.touch();
        }
        if let Some(d) = dur {
            if ui.button(t("show.audio_fit")).clicked() {
                push_undo(app);
                app.project.shows[si].length = (a.offset + d).max(1.0);
                app.touch();
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button(t("show.audio_replace")).clicked() {
            pick_audio(app);
        }
        if ui.add(egui::Button::new(RichText::new(t("show.audio_remove")).color(theme::RED))).clicked() {
            remove_audio(app);
        }
    });
    if let Some(e) = &app.player.error {
        ui.add_space(10.0);
        ui.label(RichText::new(tf("show.audio_device_error", &[("e", e.clone())])).color(theme::YELLOW).size(11.5));
        if ui.button(t("show.audio_retry")).clicked() {
            app.player.retry();
            app.player.error = None;
        }
    }
    ui.add_space(12.0);
    theme::hint(ui, &t("show.audio_hint"));
}
