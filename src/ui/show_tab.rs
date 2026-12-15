use super::{theme, App, Tab};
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
    drag: Option<Drag>,
    track_sel: usize,
    snap: bool,
    snap_init: bool,
    search: String,
    panning: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Move,
    Left,
    Right,
    Scrub,
}

#[derive(Clone, Copy)]
struct Drag {
    clip: u32,
    mode: Mode,
    grab: f64,
    start: f64,
    dur: f64,
}

#[derive(Clone)]
enum LibItem {
    Function(u32),
    Color([u8; 3]),
    Template(usize),
}

const HEAD_W: f32 = 168.0;
const RULER_H: f32 = 30.0;
const TRACK_H: f32 = 52.0;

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
    let tracks = (1..=3).map(|i| Track { name: format!("{} {i}", t("show.track")), mute: false, clips: Vec::new() }).collect();
    app.project.shows.push(Show { id, name: format!("{} {n}", t("show.show")), length: 3600.0, tracks });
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
            f.body = FunctionBody::Scene { values };
            f.id
        }
        None => {
            let id = app.project.alloc_id();
            app.project.functions.push(Function {
                id,
                name: format!("{}: {name}", t("show.color_prefix")),
                fade_in: 0.0,
                fade_out: 0.0,
                body: FunctionBody::Scene { values },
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
                show.tracks.push(Track { name: format!("{} {n}", t("show.track")), mute: false, clips: Vec::new() });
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

fn delete_clip(app: &mut App, id: u32) {
    let Some(si) = current(app) else { return };
    for tr in app.project.shows[si].tracks.iter_mut() {
        tr.clips.retain(|c| c.id != id);
    }
    if app.show_ui.selected == Some(id) {
        app.show_ui.selected = None;
    }
    app.touch();
}

fn duplicate_clip(app: &mut App, id: u32) {
    let Some((ti, c)) = clip_track(app, id) else { return };
    let Some(si) = current(app) else { return };
    let nid = app.project.alloc_id();
    let mut n = c.clone();
    n.id = nid;
    n.start = c.end();
    if let Some(cc) = &c.color {
        n.function = color_scene(app, cc.color, &cc.fixtures.clone(), None);
    }
    let show = &mut app.project.shows[si];
    if n.end() > show.length {
        show.length = (n.end() / 600.0).ceil() * 600.0;
    }
    show.tracks[ti].clips.push(n);
    app.show_ui.selected = Some(nid);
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
    if app.show_ui.selected.is_some() {
        egui::SidePanel::right("show_insp")
            .resizable(true)
            .default_width(290.0)
            .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::same(8)))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| inspector(app, ui));
            });
    }
    egui::CentralPanel::default().frame(egui::Frame::new()).show_inside(ui, |ui| timeline(app, ui));
    keys(app, ui.ctx());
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
    if let Some(id) = app.show_ui.selected {
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
        }) {
            delete_clip(app, id);
        } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::D)) {
            duplicate_clip(app, id);
        } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            app.show_ui.selected = None;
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
        let groups: [(FunctionType, &str); 4] = [
            (FunctionType::Effect, "ftype.effects"),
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

fn timeline(app: &mut App, ui: &mut egui::Ui) {
    let Some(si) = current(app) else { return };
    let rect = ui.available_rect_before_wrap();
    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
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
    let track_area_h = rect.bottom() - tracks_top - 30.0;
    let content_h = show.tracks.len() as f32 * TRACK_H;
    app.show_ui.vscroll = app.show_ui.vscroll.clamp(0.0, (content_h - track_area_h).max(0.0));
    let vs = app.show_ui.vscroll;
    let track_y = |i: usize| tracks_top + i as f32 * TRACK_H - vs;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::ZERO, theme::BG());

    let step = nice_step(zoom);
    let ruler = Rect::from_min_max(Pos2::new(lane_x, rect.top()), Pos2::new(rect.right(), tracks_top));
    p.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.right(), tracks_top)), CornerRadius::ZERO, theme::PANEL());
    let mut s0 = (scroll / step).floor() * step;
    while to_x(s0) < rect.right() {
        let x = to_x(s0);
        if x >= lane_x {
            p.line_segment([Pos2::new(x, tracks_top - 10.0), Pos2::new(x, tracks_top)], Stroke::new(1.0_f32, theme::DIM()));
            p.text(
                Pos2::new(x + 3.0, rect.top() + 4.0),
                Align2::LEFT_TOP,
                fmt_time(s0, step < 1.0),
                FontId::monospace(10.5),
                theme::TEXT(),
            );
            p.line_segment(
                [Pos2::new(x, tracks_top), Pos2::new(x, rect.bottom() - 30.0)],
                Stroke::new(1.0_f32, theme::LINE().gamma_multiply(0.45)),
            );
        }
        for k in 1..5 {
            let xs = to_x(s0 + step * k as f64 / 5.0);
            if xs > lane_x && xs < rect.right() {
                p.line_segment([Pos2::new(xs, tracks_top - 4.0), Pos2::new(xs, tracks_top)], Stroke::new(1.0_f32, theme::LINE()));
            }
        }
        s0 += step;
    }
    let end_x = to_x(show.length);
    if end_x < rect.right() {
        p.rect_filled(
            Rect::from_min_max(Pos2::new(end_x, tracks_top), Pos2::new(rect.right(), rect.bottom() - 30.0)),
            CornerRadius::ZERO,
            Color32::from_black_alpha(90),
        );
    }
    p.line_segment([Pos2::new(rect.left(), tracks_top), Pos2::new(rect.right(), tracks_top)], Stroke::new(1.0_f32, theme::LINE()));

    let lanes_clip = Rect::from_min_max(Pos2::new(lane_x, tracks_top), Pos2::new(rect.right(), rect.bottom() - 30.0));
    let heads_clip = Rect::from_min_max(Pos2::new(rect.left(), tracks_top), Pos2::new(lane_x, rect.bottom() - 30.0));
    let lp = ui.painter_at(lanes_clip);
    let hp = ui.painter_at(heads_clip);
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let mut hits: Vec<(Rect, u32, usize)> = Vec::new();
    let mut head_actions: Vec<(usize, u8)> = Vec::new();
    for (ti, tr) in show.tracks.iter().enumerate() {
        let y = track_y(ti);
        let lane = Rect::from_min_max(Pos2::new(lane_x, y), Pos2::new(rect.right(), y + TRACK_H));
        if ti == app.show_ui.track_sel {
            lp.rect_filled(lane, CornerRadius::ZERO, theme::CARD().gamma_multiply(0.35));
        }
        lp.line_segment([lane.left_bottom(), lane.right_bottom()], Stroke::new(1.0_f32, theme::LINE().gamma_multiply(0.7)));
        let head = Rect::from_min_max(Pos2::new(rect.left(), y), Pos2::new(lane_x, y + TRACK_H));
        hp.rect_filled(head, CornerRadius::ZERO, if ti == app.show_ui.track_sel { theme::CARD_HI() } else { theme::PANEL() });
        hp.line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0_f32, theme::LINE()));
        hp.text(head.left_center() + Vec2::new(10.0, -7.0), Align2::LEFT_CENTER, &tr.name, FontId::proportional(13.0), theme::STRONG());
        hp.text(
            head.left_center() + Vec2::new(10.0, 10.0),
            Align2::LEFT_CENTER,
            tf("show.clip_count", &[("n", tr.clips.len().to_string())]),
            FontId::proportional(10.5),
            theme::DIM(),
        );
        let mbox = Rect::from_center_size(head.right_center() - Vec2::new(42.0, 0.0), Vec2::new(22.0, 20.0));
        hp.rect_filled(mbox, theme::R, if tr.mute { theme::YELLOW } else { theme::CARD() });
        hp.rect_stroke(mbox, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
        hp.text(
            mbox.center(),
            Align2::CENTER_CENTER,
            "M",
            FontId::proportional(11.0),
            if tr.mute { Color32::BLACK } else { theme::TEXT() },
        );
        let xbox = Rect::from_center_size(head.right_center() - Vec2::new(16.0, 0.0), Vec2::new(20.0, 20.0));
        let over_head = pointer.map(|q| head.contains(q)).unwrap_or(false);
        if over_head {
            for (a, b) in [(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0)), (Vec2::new(-4.0, 4.0), Vec2::new(4.0, -4.0))] {
                hp.line_segment([xbox.center() + a, xbox.center() + b], Stroke::new(1.3_f32, theme::DIM()));
            }
        }
        if resp.clicked() {
            if let Some(q) = resp.interact_pointer_pos() {
                if mbox.contains(q) {
                    head_actions.push((ti, 1));
                } else if xbox.contains(q) && over_head {
                    head_actions.push((ti, 2));
                } else if head.contains(q) {
                    head_actions.push((ti, 0));
                }
            }
        }
        for c in &tr.clips {
            let x0 = to_x(c.start);
            let x1 = to_x(c.end());
            if x1 < lane_x || x0 > rect.right() {
                continue;
            }
            let r = Rect::from_min_max(Pos2::new(x0, y + 3.0), Pos2::new(x1.max(x0 + 3.0), y + TRACK_H - 3.0));
            hits.push((r, c.id, ti));
            let sel = app.show_ui.selected == Some(c.id);
            let fill = clip_fill(app, c);
            let fill = if tr.mute { fill.gamma_multiply(0.35) } else { fill };
            lp.rect_filled(r, CornerRadius::same(2), fill);
            lp.rect_filled(
                Rect::from_min_size(r.min, Vec2::new(r.width(), 16.0)),
                CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 },
                Color32::from_black_alpha(60),
            );
            let name = if c.color.is_some() {
                app.project.function(c.function).map(|f| f.name.clone()).unwrap_or_default()
            } else {
                app.function_name(Some(c.function))
            };
            if r.width() > 24.0 {
                let galley = lp.layout_no_wrap(name, FontId::proportional(11.5), Color32::WHITE);
                let tx = r.left().max(lane_x) + 5.0;
                let clip_r = r.intersect(lanes_clip).shrink2(Vec2::new(2.0, 0.0));
                ui.painter_at(clip_r).galley(Pos2::new(tx, r.top() + 2.0), galley, Color32::WHITE);
                ui.painter_at(clip_r).text(
                    Pos2::new(tx, r.bottom() - 4.0),
                    Align2::LEFT_BOTTOM,
                    fmt_time(c.duration, c.duration < 60.0),
                    FontId::monospace(9.5),
                    Color32::from_white_alpha(170),
                );
            }
            let fw_in = (c.fade_in * zoom as f64) as f32;
            if fw_in > 2.0 {
                lp.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(r.left(), r.bottom()),
                        Pos2::new(r.left() + fw_in.min(r.width()), r.top() + 16.0),
                        Pos2::new(r.left(), r.top() + 16.0),
                    ],
                    Color32::from_black_alpha(80),
                    Stroke::NONE,
                ));
            }
            let fw_out = (c.fade_out * zoom as f64) as f32;
            if fw_out > 2.0 {
                lp.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(r.right(), r.bottom()),
                        Pos2::new(r.right(), r.top() + 16.0),
                        Pos2::new(r.right() - fw_out.min(r.width()), r.top() + 16.0),
                    ],
                    Color32::from_black_alpha(80),
                    Stroke::NONE,
                ));
            }
            lp.rect_stroke(
                r,
                CornerRadius::same(2),
                Stroke::new(if sel { 2.0_f32 } else { 1.0 }, if sel { theme::STRONG() } else { Color32::from_black_alpha(140) }),
                StrokeKind::Inside,
            );
        }
    }
    for (ti, action) in head_actions {
        match action {
            0 => app.show_ui.track_sel = ti,
            1 => {
                app.project.shows[si].tracks[ti].mute = !app.project.shows[si].tracks[ti].mute;
                app.touch();
            }
            _ => {
                app.project.shows[si].tracks.remove(ti);
                app.show_ui.track_sel = app.show_ui.track_sel.min(app.project.shows[si].tracks.len().saturating_sub(1));
                app.touch();
            }
        }
    }
    let add_track = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, (track_y(show.tracks.len()) + 8.0).min(rect.bottom() - 60.0)),
        Vec2::new(HEAD_W - 16.0, 24.0),
    );
    let at_r = ui.interact(add_track, egui::Id::new("show_add_track"), Sense::click());
    p.rect_filled(add_track, theme::R, if at_r.hovered() { theme::CARD_HI() } else { theme::CARD() });
    p.rect_stroke(add_track, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
    p.text(add_track.center(), Align2::CENTER_CENTER, t("show.add_track"), FontId::proportional(12.5), theme::TEXT());
    if at_r.clicked() {
        let n = app.project.shows[si].tracks.len() + 1;
        app.project.shows[si].tracks.push(Track { name: format!("{} {n}", t("show.track")), mute: false, clips: Vec::new() });
        app.touch();
    }
    p.line_segment([Pos2::new(lane_x, rect.top()), Pos2::new(lane_x, rect.bottom() - 30.0)], Stroke::new(1.0_f32, theme::LINE()));

    let bar = Rect::from_min_max(Pos2::new(lane_x, rect.bottom() - 24.0), Pos2::new(rect.right() - 8.0, rect.bottom() - 10.0));
    p.rect_filled(bar, CornerRadius::same(2), theme::CARD());
    let visible = lane_w as f64 / zoom as f64;
    let frac_w = (visible / show.length.max(1.0)).min(1.0) as f32;
    let frac_x = (scroll / show.length.max(1.0)) as f32;
    let thumb = Rect::from_min_size(
        Pos2::new(bar.left() + frac_x * bar.width(), bar.top()),
        Vec2::new((frac_w * bar.width()).max(24.0), bar.height()),
    );
    let br = ui.interact(bar, egui::Id::new("show_hbar"), Sense::click_and_drag());
    p.rect_filled(thumb, CornerRadius::same(2), if br.hovered() || br.dragged() { theme::DIM() } else { theme::LINE() });
    if br.dragged() {
        app.show_ui.scroll += (br.drag_delta().x / bar.width()) as f64 * show.length;
    } else if br.clicked() {
        if let Some(q) = br.interact_pointer_pos() {
            app.show_ui.scroll = ((q.x - bar.left()) / bar.width()) as f64 * show.length - visible / 2.0;
        }
    }
    p.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 17.0),
        Align2::LEFT_CENTER,
        tf("show.length_label", &[("t", fmt_time(show.length, false))]),
        FontId::proportional(11.0),
        theme::DIM(),
    );

    let pos = position(app);
    let px = to_x(pos);
    if px >= lane_x && px <= rect.right() {
        p.line_segment([Pos2::new(px, rect.top()), Pos2::new(px, rect.bottom() - 30.0)], Stroke::new(1.5_f32, theme::BLUE));
        p.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(px - 6.0, rect.top() + 14.0),
                Pos2::new(px + 6.0, rect.top() + 14.0),
                Pos2::new(px + 6.0, rect.top() + 20.0),
                Pos2::new(px, tracks_top),
                Pos2::new(px - 6.0, rect.top() + 20.0),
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
        ui.ctx().request_repaint();
    }

    let snap_px = 8.0;
    let mut edges: Vec<f64> = vec![0.0, pos];
    for tr in &show.tracks {
        for c in &tr.clips {
            if Some(c.id) != app.show_ui.drag.map(|d| d.clip) {
                edges.push(c.start);
                edges.push(c.end());
            }
        }
    }
    let snap_on = app.show_ui.snap;
    let snap = |v: f64| -> f64 {
        if !snap_on {
            return v;
        }
        let mut best = v;
        let mut bd = snap_px as f64 / zoom as f64;
        for e in &edges {
            let d = (v - e).abs();
            if d < bd {
                bd = d;
                best = *e;
            }
        }
        best
    };

    if resp.drag_started_by(egui::PointerButton::Primary) || (resp.clicked() && app.show_ui.drag.is_none()) {
        if let Some(q) = resp.interact_pointer_pos() {
            if ruler.contains(q) {
                app.show_ui.drag = Some(Drag { clip: 0, mode: Mode::Scrub, grab: 0.0, start: 0.0, dur: 0.0 });
                seek(app, to_s(q.x).clamp(0.0, show.length));
            } else if let Some((r, id, ti)) = hits.iter().rev().find(|h| h.0.contains(q) && lanes_clip.contains(q)).copied() {
                app.show_ui.selected = Some(id);
                app.show_ui.track_sel = ti;
                let c = clip_track(app, id).map(|x| x.1);
                if let Some(c) = c {
                    let mode = if q.x - r.left() < 7.0 && r.width() > 16.0 {
                        Mode::Left
                    } else if r.right() - q.x < 7.0 && r.width() > 16.0 {
                        Mode::Right
                    } else {
                        Mode::Move
                    };
                    if resp.drag_started_by(egui::PointerButton::Primary) {
                        app.show_ui.drag = Some(Drag { clip: id, mode, grab: to_s(q.x) - c.start, start: c.start, dur: c.duration });
                    }
                }
            } else if lanes_clip.contains(q) {
                app.show_ui.selected = None;
                let ti = ((q.y - tracks_top + vs) / TRACK_H).floor();
                if ti >= 0.0 && (ti as usize) < show.tracks.len() {
                    app.show_ui.track_sel = ti as usize;
                }
                if resp.clicked() {
                    seek(app, to_s(q.x).clamp(0.0, show.length));
                }
            }
        }
    }
    if resp.double_clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            if let Some((_, id, _)) = hits.iter().rev().find(|h| h.0.contains(q)).copied() {
                if let Some((_, c)) = clip_track(app, id) {
                    if c.color.is_none() {
                        app.fns.selected = Some(c.function);
                        app.tab = Tab::Functions;
                    }
                }
            }
        }
    }
    if let Some(d) = app.show_ui.drag {
        if resp.dragged_by(egui::PointerButton::Primary) {
            if let Some(q) = resp.interact_pointer_pos() {
                let s = to_s(q.x);
                match d.mode {
                    Mode::Scrub => seek(app, s.clamp(0.0, show.length)),
                    Mode::Move => {
                        let raw = (s - d.grab).max(0.0);
                        let a = snap(raw);
                        let b = (snap(raw + d.dur) - d.dur).max(0.0);
                        let ns = if (a - raw).abs() > 1e-9 && ((b - raw).abs() <= 1e-9 || (a - raw).abs() <= (b - raw).abs()) {
                            a
                        } else if (b - raw).abs() > 1e-9 {
                            b
                        } else {
                            raw
                        };
                        let ti = (((q.y - tracks_top + vs) / TRACK_H).floor().max(0.0) as usize).min(show.tracks.len().saturating_sub(1));
                        if let Some((cur_t, mut c)) = clip_track(app, d.clip) {
                            c.start = ns;
                            if ti != cur_t {
                                app.project.shows[si].tracks[cur_t].clips.retain(|x| x.id != d.clip);
                                app.project.shows[si].tracks[ti].clips.push(c.clone());
                                app.show_ui.track_sel = ti;
                            } else if let Some(m) = clip_mut(app, d.clip) {
                                m.start = ns;
                            }
                            if c.end() > app.project.shows[si].length {
                                app.project.shows[si].length = (c.end() / 600.0).ceil() * 600.0;
                            }
                            app.touch();
                        }
                    }
                    Mode::Left => {
                        let end = d.start + d.dur;
                        let ns = snap(s).clamp(0.0, end - 0.2);
                        if let Some(m) = clip_mut(app, d.clip) {
                            m.start = ns;
                            m.duration = end - ns;
                        }
                        app.touch();
                    }
                    Mode::Right => {
                        let ne = snap(s).max(d.start + 0.2);
                        if let Some(m) = clip_mut(app, d.clip) {
                            m.duration = ne - d.start;
                        }
                        if ne > app.project.shows[si].length {
                            app.project.shows[si].length = (ne / 600.0).ceil() * 600.0;
                        }
                        app.touch();
                    }
                }
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            app.show_ui.drag = None;
        }
    }
    if let Some(q) = pointer {
        if lanes_clip.contains(q) && app.show_ui.drag.is_none() {
            if let Some((r, _, _)) = hits.iter().rev().find(|h| h.0.contains(q)) {
                if (q.x - r.left() < 7.0 || r.right() - q.x < 7.0) && r.width() > 16.0 {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
            }
        }
    }
    let released = ui.input(|i| i.pointer.any_released());
    let over = pointer.map(|q| rect.contains(q)).unwrap_or(false);
    let dropped = if released && over { egui::DragAndDrop::take_payload::<LibItem>(ui.ctx()) } else { None };
    if let Some(item) = dropped {
        if let Some(q) = pointer {
            let ti = ((q.y - tracks_top + vs) / TRACK_H).floor().max(0.0) as usize;
            let at = if q.x > lane_x { snap(to_s(q.x).max(0.0)) } else { pos };
            add_item(app, (*item).clone(), at, ti);
        }
    }
    if egui::DragAndDrop::has_payload_of_type::<LibItem>(ui.ctx()) {
        if let Some(q) = pointer.filter(|q| lanes_clip.contains(*q)) {
            p.line_segment([Pos2::new(q.x, tracks_top), Pos2::new(q.x, rect.bottom() - 30.0)], Stroke::new(1.0_f32, theme::ACCENT()));
        }
    }

    let hovered = pointer.map(|q| rect.contains(q)).unwrap_or(false);
    let (scroll_d, ctrl, shift, sec_pressed, sec_down, delta) = ui.input(|i| {
        (
            i.smooth_scroll_delta,
            i.modifiers.ctrl || i.modifiers.alt,
            i.modifiers.shift,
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
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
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
            app.show_ui.vscroll -= scroll_d.y;
        } else {
            app.show_ui.scroll -= ((scroll_d.y + scroll_d.x) / zoom) as f64;
        }
    }
}

fn inspector(app: &mut App, ui: &mut egui::Ui) {
    let Some(id) = app.show_ui.selected else { return };
    let Some((_, mut c)) = clip_track(app, id) else {
        app.show_ui.selected = None;
        return;
    };
    let before = c.clone();
    ui.horizontal(|ui| {
        ui.heading(t("show.clip"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::close_x(ui, "show_insp_x").clicked() {
                app.show_ui.selected = None;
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
    ui.horizontal(|ui| {
        if c.color.is_none() && ui.button(t("show.open_function")).clicked() {
            app.fns.selected = Some(c.function);
            app.tab = Tab::Functions;
        }
        if ui.button(t("vc.duplicate")).on_hover_text("Ctrl+D").clicked() {
            duplicate_clip(app, id);
        }
        if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::RED))).on_hover_text(t("vc.delete_key")).clicked() {
            delete_clip(app, id);
        }
    });
    if c != before && app.show_ui.selected == Some(id) {
        if let Some(m) = clip_mut(app, id) {
            *m = c;
        }
        app.touch();
    }
}
