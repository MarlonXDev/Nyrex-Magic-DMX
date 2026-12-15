use super::{theme, App, HotkeyTarget};
use crate::fixtures::ChannelKind;
use crate::i18n::{t, tf};
use crate::model::*;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use std::collections::HashSet;

#[derive(Default)]
pub struct State {
    pub page: usize,
    pub edit: bool,
    pub selected: Option<u32>,
    drag_start: Option<(u32, Vec2, Vec2)>,
    drag_accum: Vec2,
    rename: Option<String>,
    pub preset_help: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    base: Option<Snapshot>,
    was_edit: bool,
    clip: Vec<Widget>,
    pan: std::collections::HashMap<usize, Vec2>,
    panning: bool,
    clocks: std::collections::HashMap<u32, (bool, Option<std::time::Instant>, f64)>,
    view_w: f32,
    frame_children: Vec<(u32, Vec2)>,
}

type Snapshot = (VirtualConsole, Vec<Function>);

const CLIP_TAG: &str = "NMDX-WIDGETS:";

fn snapshot(app: &App) -> Snapshot {
    (app.project.console.clone(), app.project.functions.clone())
}

fn restore(app: &mut App, s: Snapshot) {
    app.project.console = s.0.clone();
    app.project.functions = s.1.clone();
    app.vc.base = Some(s);
    if app.project.console.pages.is_empty() {
        app.project.console.pages.push(ConsolePage { name: "Page 1".into(), widgets: Vec::new() });
    }
    app.vc.page = app.vc.page.min(app.project.console.pages.len() - 1);
    if let Some(id) = app.vc.selected {
        if find(app, id).is_none() {
            app.vc.selected = None;
        }
    }
    app.vc.drag_start = None;
    app.touch();
}

fn undo(app: &mut App) {
    if let Some(prev) = app.vc.undo.pop() {
        let cur = snapshot(app);
        app.vc.redo.push(cur);
        restore(app, prev);
    }
}

fn redo(app: &mut App) {
    if let Some(next) = app.vc.redo.pop() {
        let cur = snapshot(app);
        app.vc.undo.push(cur);
        restore(app, next);
    }
}

fn track_history(app: &mut App, ctx: &egui::Context) {
    if !app.vc.edit {
        app.vc.was_edit = false;
        return;
    }
    if !app.vc.was_edit {
        app.vc.was_edit = true;
        let cur = snapshot(app);
        if app.vc.base.as_ref().map(|b| b.1 != cur.1).unwrap_or(false) {
            app.vc.undo.clear();
            app.vc.redo.clear();
        }
        app.vc.base = Some(cur);
        return;
    }
    let busy = app.vc.drag_start.is_some() || ctx.wants_keyboard_input() || ctx.input(|i| i.pointer.any_down());
    if busy {
        return;
    }
    let cur = snapshot(app);
    match &app.vc.base {
        Some(b) if *b != cur => {
            let prev = app.vc.base.replace(cur).unwrap_or_default();
            app.vc.undo.push(prev);
            if app.vc.undo.len() > 100 {
                app.vc.undo.remove(0);
            }
            app.vc.redo.clear();
        }
        None => app.vc.base = Some(cur),
        _ => {}
    }
}

fn copy_selected(app: &mut App, ctx: &egui::Context) -> bool {
    let Some(w) = app.vc.selected.and_then(|id| find(app, id)) else { return false };
    app.vc.clip = vec![w.clone()];
    if let Ok(json) = serde_json::to_string(&app.vc.clip) {
        ctx.copy_text(format!("{CLIP_TAG}{json}"));
    }
    true
}

fn delete_selected(app: &mut App) {
    if let Some(id) = app.vc.selected.take() {
        for p in app.project.console.pages.iter_mut() {
            p.widgets.retain(|x| x.id != id);
        }
        app.touch();
    }
}

fn paste(app: &mut App, text: Option<&str>) {
    let list: Vec<Widget> = text
        .and_then(|t| t.trim().strip_prefix(CLIP_TAG))
        .and_then(|j| serde_json::from_str(j).ok())
        .unwrap_or_else(|| app.vc.clip.clone());
    if list.is_empty() {
        return;
    }
    let page = app.vc.page.min(app.project.console.pages.len() - 1);
    let g = app.project.console.grid.max(10.0);
    let mut last = None;
    for mut w in list {
        w.id = app.project.alloc_id();
        w.hotkey = None;
        w.input = None;
        let mut x = w.x + g * 2.0;
        let mut y = w.y + g * 2.0;
        while app.project.console.pages[page].widgets.iter().any(|o| (o.x - x).abs() < 1.0 && (o.y - y).abs() < 1.0) {
            x += g * 2.0;
            y += g * 2.0;
        }
        w.x = x;
        w.y = y;
        last = Some(w.id);
        app.project.console.pages[page].widgets.push(w);
    }
    app.vc.selected = last;
    app.vc.clip = app.vc.clip.iter().map(|w| Widget { x: w.x + g * 2.0, y: w.y + g * 2.0, ..w.clone() }).collect();
    app.touch();
}

fn nudge(app: &mut App, dx: f32, dy: f32) {
    let Some(id) = app.vc.selected else { return };
    if let Some(w) = find_mut(app, id) {
        w.x = (w.x + dx).max(0.0);
        w.y = (w.y + dy).max(0.0);
    }
    app.touch();
}

fn edit_keys(app: &mut App, ctx: &egui::Context) {
    if !app.vc.edit || ctx.wants_keyboard_input() || app.overlay.is_some() || app.capture_hotkey.is_some() || app.vc.preset_help {
        return;
    }
    let events = ctx.input(|i| i.events.clone());
    let clip_event = events.iter().any(|e| matches!(e, egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_)));
    let g = app.project.console.grid.max(1.0);
    for e in events {
        match e {
            egui::Event::Copy => {
                copy_selected(app, ctx);
            }
            egui::Event::Cut => {
                if copy_selected(app, ctx) {
                    delete_selected(app);
                }
            }
            egui::Event::Paste(text) => paste(app, Some(&text)),
            egui::Event::Key { key, pressed: true, modifiers, .. } => {
                let ctrl = modifiers.ctrl || modifiers.command;
                match key {
                    egui::Key::C if ctrl && !clip_event => {
                        copy_selected(app, ctx);
                    }
                    egui::Key::X if ctrl && !clip_event => {
                        if copy_selected(app, ctx) {
                            delete_selected(app);
                        }
                    }
                    egui::Key::V if ctrl && !clip_event => paste(app, None),
                    egui::Key::D if ctrl => {
                        if copy_selected(app, ctx) {
                            paste(app, None);
                        }
                    }
                    egui::Key::Z if ctrl && modifiers.shift => redo(app),
                    egui::Key::Z if ctrl => undo(app),
                    egui::Key::Y if ctrl => redo(app),
                    egui::Key::Delete | egui::Key::Backspace if !ctrl && !modifiers.alt => delete_selected(app),
                    egui::Key::Escape if !modifiers.any() => app.vc.selected = None,
                    egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::ArrowUp | egui::Key::ArrowDown if !ctrl && !modifiers.alt => {
                        let step = if modifiers.shift { g * 5.0 } else { g };
                        let (dx, dy) = match key {
                            egui::Key::ArrowLeft => (-step, 0.0),
                            egui::Key::ArrowRight => (step, 0.0),
                            egui::Key::ArrowUp => (0.0, -step),
                            _ => (0.0, step),
                        };
                        nudge(app, dx, dy);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

pub fn web_color(app: &mut App, id: u32, c: Option<[u8; 3]>) {
    let Some(WidgetKind::ColorPicker { fixtures, .. }) = find(app, id).map(|w| w.kind) else { return };
    apply_color(app, &fixtures, c);
    if let (Some(c), Some(m)) = (c, find_mut(app, id)) {
        if let WidgetKind::ColorPicker { color, .. } = &mut m.kind {
            *color = c;
        }
    }
}

pub const PALETTE: [[u8; 3]; 12] = [
    [255, 0, 0],
    [255, 90, 0],
    [255, 190, 0],
    [180, 255, 0],
    [0, 255, 0],
    [0, 255, 160],
    [0, 220, 255],
    [0, 80, 255],
    [120, 0, 255],
    [220, 0, 255],
    [255, 0, 130],
    [255, 255, 255],
];

fn find(app: &App, id: u32) -> Option<Widget> {
    app.project.console.pages.iter().flat_map(|p| p.widgets.iter()).find(|w| w.id == id).cloned()
}

fn find_mut(app: &mut App, id: u32) -> Option<&mut Widget> {
    app.project.console.pages.iter_mut().flat_map(|p| p.widgets.iter_mut()).find(|w| w.id == id)
}

pub fn set_input(app: &mut App, id: u32, input: Option<ExtInput>) {
    if let Some(w) = find_mut(app, id) {
        w.input = input;
    }
    app.touch();
}

fn channel_addr(app: &App, fixture: u32, ch: usize) -> Option<(usize, usize)> {
    let f = app.project.fixture(fixture)?;
    if ch >= f.channels.len() {
        return None;
    }
    let a = f.address as usize - 1 + ch;
    (a < 512).then_some((f.universe, a))
}

fn set_kind(app: &App, fixture: u32, kind: ChannelKind, v: Option<u8>) {
    let Some(f) = app.project.fixture(fixture) else { return };
    let idx: Vec<usize> = f.channels.iter().enumerate().filter(|(_, c)| c.kind == kind).map(|(i, _)| i).collect();
    for i in idx {
        if let Some((u, a)) = channel_addr(app, fixture, i) {
            app.engine.with(|s| s.set_programmer(u, a, v));
        }
    }
}

fn apply_xy(app: &App, fixtures: &[u32], x: f32, y: f32) {
    for fid in fixtures {
        let Some(f) = app.project.fixture(*fid) else { continue };
        for (v, coarse, fine) in [(x, ChannelKind::Pan, ChannelKind::PanFine), (y, ChannelKind::Tilt, ChannelKind::TiltFine)] {
            let full = (v.clamp(0.0, 1.0) * 65535.0).round() as u32;
            if f.has(fine) {
                set_kind(app, *fid, coarse, Some((full >> 8) as u8));
                set_kind(app, *fid, fine, Some((full & 0xff) as u8));
            } else {
                set_kind(app, *fid, coarse, Some((v.clamp(0.0, 1.0) * 255.0).round() as u8));
            }
        }
    }
}

fn apply_xy_spread(app: &App, fixtures: &[u32], x: f32, y: f32, spread: f32) {
    let n = fixtures.len();
    for (i, fid) in fixtures.iter().enumerate() {
        let off = if n > 1 { spread * (i as f32 / (n - 1) as f32 - 0.5) } else { 0.0 };
        apply_xy(app, &[*fid], (x + off).clamp(0.0, 1.0), y);
    }
}

pub fn global_go(app: &mut App, delta: i32) {
    let has = app.engine.with(|s| {
        s.last_cue.is_some()
            || s.running()
                .iter()
                .any(|r| !r.releasing && matches!(app.project.function(r.fid).map(|f| &f.body), Some(FunctionBody::Chaser { .. })))
    });
    if !has && delta > 0 {
        let first = app.project.console.pages.iter().flat_map(|p| p.widgets.iter()).find_map(|w| match w.kind {
            WidgetKind::CueList { chaser: Some(c) } => Some(c),
            _ => None,
        });
        if let Some(c) = first {
            start_function(app, c);
            app.engine.with(|s| s.step(c, 1));
            return;
        }
    }
    app.engine.with(|s| s.cue_go(delta));
}

pub fn web_xy(app: &mut App, id: u32, x: f32, y: f32) {
    let Some(w) = find(app, id) else { return };
    let WidgetKind::XyPad { fixtures, spread, .. } = &w.kind else { return };
    let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
    apply_xy_spread(app, fixtures, x, y, *spread);
    if let Some(m) = find_mut(app, id) {
        if let WidgetKind::XyPad { x: mx, y: my, .. } = &mut m.kind {
            *mx = x;
            *my = y;
        }
    }
}

pub fn web_xy_release(app: &mut App, id: u32) {
    if let Some(WidgetKind::XyPad { fixtures, .. }) = find(app, id).map(|w| w.kind) {
        release_xy(app, &fixtures);
    }
}

pub fn clock_text(app: &App, id: u32, mode: ClockMode, seconds: u32) -> (String, bool, bool) {
    let st = app.vc.clocks.get(&id).copied().unwrap_or((false, None, 0.0));
    let elapsed = st.2 + st.1.map(|s| s.elapsed().as_secs_f64()).unwrap_or(0.0);
    match mode {
        ClockMode::Time => (chrono::Local::now().format("%H:%M:%S").to_string(), false, true),
        ClockMode::Stopwatch => (fmt_clock(elapsed, true), false, st.0),
        ClockMode::Countdown => {
            let left = seconds as f64 - elapsed;
            (fmt_clock(left.max(0.0).ceil(), false), left <= 0.0 && st.0, st.0)
        }
    }
}

pub fn clock_toggle(app: &mut App, id: u32) {
    let e = app.vc.clocks.entry(id).or_insert((false, None, 0.0));
    if e.0 {
        e.2 += e.1.map(|s| s.elapsed().as_secs_f64()).unwrap_or(0.0);
        e.1 = None;
        e.0 = false;
    } else {
        e.1 = Some(std::time::Instant::now());
        e.0 = true;
    }
}

fn release_xy(app: &App, fixtures: &[u32]) {
    for fid in fixtures {
        for k in [ChannelKind::Pan, ChannelKind::PanFine, ChannelKind::Tilt, ChannelKind::TiltFine] {
            set_kind(app, *fid, k, None);
        }
    }
}

fn solo_others(app: &App, id: u32) -> Vec<u32> {
    let Some(page) = app.project.console.pages.iter().find(|p| p.widgets.iter().any(|w| w.id == id)) else { return Vec::new() };
    let Some(me) = page.widgets.iter().find(|w| w.id == id) else { return Vec::new() };
    let rect = |w: &Widget| Rect::from_min_size(Pos2::new(w.x, w.y), Vec2::new(w.w, w.h));
    let center = rect(me).center();
    let mut out = Vec::new();
    for fr in page.widgets.iter().filter(|w| matches!(w.kind, WidgetKind::Frame { solo: true }) && rect(w).contains(center)) {
        let fr_r = rect(fr);
        for o in &page.widgets {
            if o.id == id || !fr_r.contains(rect(o).center()) {
                continue;
            }
            if let WidgetKind::Button { action: ButtonAction::Toggle | ButtonAction::Flash, function: Some(f) } = o.kind {
                out.push(f);
            }
        }
    }
    out
}

fn apply_color(app: &App, fixtures: &[u32], c: Option<[u8; 3]>) {
    for fid in fixtures {
        match c {
            Some(c) => {
                set_kind(app, *fid, ChannelKind::Red, Some(c[0]));
                set_kind(app, *fid, ChannelKind::Green, Some(c[1]));
                set_kind(app, *fid, ChannelKind::Blue, Some(c[2]));
                let has_white = app.project.fixture(*fid).map(|f| f.has(ChannelKind::White)).unwrap_or(false);
                if has_white {
                    set_kind(app, *fid, ChannelKind::White, Some(0));
                }
                set_kind(app, *fid, ChannelKind::Dimmer, Some(255));
            }
            None => {
                for k in [ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue, ChannelKind::White, ChannelKind::Dimmer] {
                    set_kind(app, *fid, k, None);
                }
            }
        }
    }
}

pub fn apply_slider(app: &mut App, id: u32, value: u8) {
    let Some(w) = find_mut(app, id) else { return };
    let WidgetKind::Slider { mode, value: v } = &mut w.kind else { return };
    *v = value;
    let mode = mode.clone();
    let f = value as f32 / 255.0;
    match mode {
        SliderMode::Level { channels } => {
            for (fx, ch) in channels {
                if let Some((u, a)) = channel_addr(app, fx, ch as usize) {
                    app.engine.with(|s| s.set_programmer(u, a, (value > 0).then_some(value)));
                }
            }
        }
        SliderMode::Playback { function: Some(fid) } => {
            if value > 0 {
                start_function(app, fid);
            }
            app.engine.with(|s| {
                s.set_intensity(fid, f);
                if value > 0 && !s.is_running(fid) {
                    s.start(fid);
                } else if value == 0 && s.is_running(fid) {
                    s.stop(fid);
                }
            })
        }
        SliderMode::GrandMaster => app.engine.with(|s| s.grand_master = f),
        SliderMode::Bpm => {
            let bpm = 60.0 + f * 140.0;
            app.engine.with(|s| s.bpm = bpm);
        }
        SliderMode::EffectSpeed { function: Some(fid) } => {
            let m = 2f32.powf((value as f32 - 128.0) / 64.0);
            app.engine.with(|s| s.set_speed(fid, m));
        }
        _ => {}
    }
}

pub fn trigger(app: &mut App, id: u32, pressed: bool, value: Option<f32>) {
    let Some(w) = find(app, id) else { return };
    match w.kind {
        WidgetKind::Button { action, function } => match action {
            ButtonAction::Flash => {
                if let Some(f) = function {
                    if pressed {
                        start_function(app, f);
                    }
                    app.engine.with(|s| s.flash(f, pressed));
                }
            }
            _ if !pressed => {}
            ButtonAction::Toggle => {
                if let Some(f) = function {
                    if !app.engine.with(|s| s.is_running(f)) {
                        for o in solo_others(app, id) {
                            if o != f {
                                app.engine.with(|s| {
                                    if s.is_running(o) {
                                        s.stop(o)
                                    }
                                });
                            }
                        }
                    }
                    start_function(app, f);
                    app.engine.with(|s| s.toggle(f));
                }
            }
            ButtonAction::Blackout => app.engine.with(|s| s.blackout = !s.blackout),
            ButtonAction::StopAll => {
                app.engine.with(|s| s.stop_all());
                release_all_presets(app);
            }
            ButtonAction::TapTempo => app.engine.with(|s| s.tap()),
            ButtonAction::NextStep => {
                if let Some(f) = function {
                    start_function(app, f);
                    app.engine.with(|s| s.step(f, 1));
                }
            }
            ButtonAction::PrevStep => {
                if let Some(f) = function {
                    start_function(app, f);
                    app.engine.with(|s| s.step(f, -1));
                }
            }
        },
        WidgetKind::Slider { value: cur, .. } => {
            let nv = match value {
                Some(v) => (v * 255.0).round() as u8,
                None if pressed => {
                    if cur > 0 {
                        0
                    } else {
                        255
                    }
                }
                None => return,
            };
            apply_slider(app, id, nv);
        }
        WidgetKind::CueList { chaser: Some(c) } if pressed => {
            start_function(app, c);
            app.engine.with(|s| s.step(c, 1))
        }
        WidgetKind::Preset { fixtures, preset } if pressed => preset_press(app, id, &fixtures, preset),
        WidgetKind::ColorPicker { fixtures, color } if pressed => {
            let on = app.held.contains(&(id | 0x8000_0000));
            if on {
                app.held.remove(&(id | 0x8000_0000));
                apply_color(app, &fixtures, None);
            } else {
                release_off(app, &fixtures);
                app.held.insert(id | 0x8000_0000);
                apply_color(app, &fixtures, Some(color));
            }
        }
        _ => {}
    }
}

const PRESET_ON: u32 = 0x8000_0000;
const DIM_OPENED: u32 = 0x4000_0000;

pub fn widget_active(app: &App, w: &Widget, running: &HashSet<u32>, blackout: bool) -> bool {
    match &w.kind {
        WidgetKind::Button { action, function } => match action {
            ButtonAction::Toggle | ButtonAction::Flash => function.map(|f| running.contains(&f)).unwrap_or(false),
            ButtonAction::Blackout => blackout,
            _ => false,
        },
        WidgetKind::Preset { .. } => preset_active(app, w.id),
        WidgetKind::ColorPicker { .. } => app.held.contains(&(w.id | 0x8000_0000)),
        WidgetKind::Slider { value, .. } => *value > 0,
        WidgetKind::CueList { chaser } => chaser.map(|c| running.contains(&c)).unwrap_or(false),
        _ => false,
    }
}

fn kind_channels(app: &App, fixtures: &[u32], kinds: &[ChannelKind], out: &mut HashSet<(usize, usize)>) {
    for fid in fixtures {
        let Some(f) = app.project.fixture(*fid) else { continue };
        for (i, c) in f.channels.iter().enumerate() {
            if kinds.contains(&c.kind) {
                if let Some(a) = channel_addr(app, *fid, i) {
                    out.insert(a);
                }
            }
        }
    }
}

const COLOR_KINDS: [ChannelKind; 4] = [ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue, ChannelKind::White];
const MOVE_KINDS: [ChannelKind; 4] = [ChannelKind::Pan, ChannelKind::PanFine, ChannelKind::Tilt, ChannelKind::TiltFine];

fn owned_channels(app: &App, w: &Widget) -> HashSet<(usize, usize)> {
    let mut out = HashSet::new();
    match &w.kind {
        WidgetKind::Preset { fixtures, preset } => match preset {
            PresetKind::Level(_) => kind_channels(app, fixtures, &[ChannelKind::Dimmer], &mut out),
            PresetKind::Color(_) => {
                kind_channels(app, fixtures, &COLOR_KINDS, &mut out);
                let opened: Vec<u32> = fixtures.iter().copied().filter(|f| app.held.contains(&(f | DIM_OPENED))).collect();
                kind_channels(app, &opened, &[ChannelKind::Dimmer], &mut out);
            }
            PresetKind::Position(..) => kind_channels(app, fixtures, &MOVE_KINDS, &mut out),
            PresetKind::Palette { id, group } => {
                for (a, _) in palette_addrs(app, *id) {
                    out.insert(a);
                }
                if *group == 1 {
                    let fx = palette_fixtures(app, *id);
                    let opened: Vec<u32> = fx.iter().copied().filter(|f| app.held.contains(&(f | DIM_OPENED))).collect();
                    kind_channels(app, &opened, &[ChannelKind::Dimmer], &mut out);
                }
            }
        },
        WidgetKind::ColorPicker { fixtures, .. } => {
            kind_channels(app, fixtures, &COLOR_KINDS, &mut out);
            kind_channels(app, fixtures, &[ChannelKind::Dimmer], &mut out);
        }
        _ => {}
    }
    out
}

fn function_channels(app: &App, fid: u32, depth: u8, out: &mut HashSet<(usize, usize)>) {
    if depth > 8 {
        return;
    }
    let Some(f) = app.project.function(fid) else { return };
    match &f.body {
        FunctionBody::Scene { values, palettes } => {
            for v in app.project.resolve_scene(values, palettes).iter() {
                if let Some(a) = channel_addr(app, v.fixture, v.channel as usize) {
                    out.insert(a);
                }
            }
        }
        FunctionBody::Chaser { steps, .. } => {
            for st in steps {
                function_channels(app, st.function, depth + 1, out);
            }
        }
        FunctionBody::Collection { members } => {
            for m in members {
                if *m != fid {
                    function_channels(app, *m, depth + 1, out);
                }
            }
        }
        FunctionBody::PixelMap(pm) => {
            let fx: Vec<u32> = pm.cells.iter().flatten().copied().collect();
            kind_channels(app, &fx, &COLOR_KINDS, out);
            if pm.open_dimmer {
                kind_channels(app, &fx, &[ChannelKind::Dimmer], out);
            }
        }
        FunctionBody::Effect(e) => match e.kind.group() {
            EffectGroup::Movement => kind_channels(app, &e.fixtures, &MOVE_KINDS, out),
            EffectGroup::Color => {
                kind_channels(app, &e.fixtures, &COLOR_KINDS, out);
                if e.open_dimmer {
                    kind_channels(app, &e.fixtures, &[ChannelKind::Dimmer], out);
                }
            }
            EffectGroup::Intensity => {
                for fx in &e.fixtures {
                    let has_dim = app.project.fixture(*fx).map(|x| x.has(ChannelKind::Dimmer)).unwrap_or(false);
                    if has_dim {
                        kind_channels(app, &[*fx], &[ChannelKind::Dimmer], out);
                    } else {
                        kind_channels(app, &[*fx], &COLOR_KINDS, out);
                    }
                }
            }
        },
    }
}

fn active_owners(app: &App) -> Vec<Widget> {
    app.project
        .console
        .pages
        .iter()
        .flat_map(|p| p.widgets.iter())
        .filter(|w| matches!(w.kind, WidgetKind::Preset { .. } | WidgetKind::ColorPicker { .. }) && app.held.contains(&(w.id | PRESET_ON)))
        .cloned()
        .collect()
}

fn release_owner(app: &mut App, w: &Widget) {
    app.held.remove(&(w.id | PRESET_ON));
    match &w.kind {
        WidgetKind::Preset { fixtures, preset } => release_preset(app, fixtures, *preset),
        WidgetKind::ColorPicker { fixtures, .. } => apply_color(app, fixtures, None),
        _ => {}
    }
}

fn release_off(app: &mut App, fixtures: &[u32]) {
    let offs: Vec<Widget> = active_owners(app)
        .into_iter()
        .filter(|w| matches!(&w.kind, WidgetKind::Preset { fixtures: fl, preset: PresetKind::Level(0) } if fl.iter().any(|f| fixtures.contains(f))))
        .collect();
    for w in offs {
        release_owner(app, &w);
    }
}

fn function_fixtures(app: &App, fid: u32, depth: u8, out: &mut Vec<u32>) {
    if depth > 8 {
        return;
    }
    let Some(f) = app.project.function(fid) else { return };
    match &f.body {
        FunctionBody::Scene { values, palettes } => out.extend(app.project.resolve_scene(values, palettes).iter().map(|v| v.fixture)),
        FunctionBody::Chaser { steps, .. } => steps.iter().for_each(|st| function_fixtures(app, st.function, depth + 1, out)),
        FunctionBody::Collection { members } => {
            members.iter().filter(|m| **m != fid).for_each(|m| function_fixtures(app, *m, depth + 1, out))
        }
        FunctionBody::Effect(e) => out.extend(e.fixtures.iter().copied()),
        FunctionBody::PixelMap(pm) => out.extend(pm.cells.iter().flatten().copied()),
    }
}

pub fn takeover(app: &mut App, fid: u32) {
    let mut fx = Vec::new();
    function_fixtures(app, fid, 0, &mut fx);
    fx.sort_unstable();
    fx.dedup();
    release_off(app, &fx);
    let mut ch = HashSet::new();
    function_channels(app, fid, 0, &mut ch);
    if ch.is_empty() {
        return;
    }
    for w in active_owners(app) {
        if owned_channels(app, &w).iter().any(|c| ch.contains(c)) {
            release_owner(app, &w);
        }
    }
}

pub fn release_all_presets(app: &mut App) {
    for w in active_owners(app) {
        release_owner(app, &w);
    }
    app.held.retain(|k| k & DIM_OPENED == 0 || k & PRESET_ON != 0);
}

pub fn sync_markers(app: &mut App) {
    let owners = active_owners(app);
    if owners.is_empty() {
        return;
    }
    let stale: Vec<u32> = owners
        .iter()
        .filter(|w| {
            let ch = owned_channels(app, w);
            !ch.is_empty() && ch.iter().all(|(u, a)| app.engine.with(|s| s.programmer(*u, *a).is_none()))
        })
        .map(|w| w.id)
        .collect();
    for id in stale {
        app.held.remove(&(id | PRESET_ON));
    }
}

pub fn start_function(app: &mut App, f: u32) {
    if !app.engine.with(|s| s.is_running(f)) {
        takeover(app, f);
    }
}

pub fn preset_active(app: &App, id: u32) -> bool {
    app.held.contains(&(id | PRESET_ON))
}

fn dimmer_held(app: &App, fid: u32) -> bool {
    let Some(f) = app.project.fixture(fid) else { return false };
    let Some(i) = f.find(ChannelKind::Dimmer) else { return false };
    match channel_addr(app, fid, i) {
        Some((u, a)) => app.engine.with(|s| s.programmer(u, a).is_some()),
        None => false,
    }
}

pub fn palette_fixtures(app: &App, id: u32) -> Vec<u32> {
    let mut v: Vec<u32> = app.project.palette(id).map(|p| p.values.iter().map(|x| x.fixture).collect()).unwrap_or_default();
    v.sort_unstable();
    v.dedup();
    v
}

pub fn palette_addrs(app: &App, id: u32) -> Vec<((usize, usize), u8)> {
    let Some(p) = app.project.palette(id) else { return Vec::new() };
    p.values.iter().filter_map(|v| channel_addr(app, v.fixture, v.channel as usize).map(|a| (a, v.value))).collect()
}

fn effective_fixtures(app: &App, fixtures: &[u32], preset: &PresetKind) -> Vec<u32> {
    match preset {
        PresetKind::Palette { id, .. } => palette_fixtures(app, *id),
        _ => fixtures.to_vec(),
    }
}

fn preset_press(app: &mut App, id: u32, fixtures: &[u32], preset: PresetKind) {
    let fixtures = &effective_fixtures(app, fixtures, &preset);
    if preset_active(app, id) {
        app.held.remove(&(id | PRESET_ON));
        release_preset(app, fixtures, preset);
        return;
    }
    let others: Vec<u32> = app
        .project
        .console
        .pages
        .iter()
        .flat_map(|p| p.widgets.iter())
        .filter(|w| w.id != id)
        .filter_map(|w| match &w.kind {
            WidgetKind::Preset { fixtures: fl, preset: pk }
                if pk.group() == preset.group() && effective_fixtures(app, fl, pk).iter().any(|f| fixtures.contains(f)) =>
            {
                Some(w.id)
            }
            _ => None,
        })
        .collect();
    for o in others {
        app.held.remove(&(o | PRESET_ON));
    }
    if preset.group() == 1 {
        release_off(app, fixtures);
    }
    app.held.insert(id | PRESET_ON);
    apply_preset(app, fixtures, preset);
}

fn apply_preset(app: &mut App, fixtures: &[u32], preset: PresetKind) {
    match preset {
        PresetKind::Level(v) => {
            for f in fixtures {
                set_kind(app, *f, ChannelKind::Dimmer, Some(v));
                app.held.remove(&(f | DIM_OPENED));
            }
        }
        PresetKind::Color(c) => {
            for f in fixtures {
                let (has_white, has_dim) =
                    app.project.fixture(*f).map(|x| (x.has(ChannelKind::White), x.has(ChannelKind::Dimmer))).unwrap_or((false, false));
                let white = c == [255, 255, 255] && has_white;
                set_kind(app, *f, ChannelKind::Red, Some(if white { 0 } else { c[0] }));
                set_kind(app, *f, ChannelKind::Green, Some(if white { 0 } else { c[1] }));
                set_kind(app, *f, ChannelKind::Blue, Some(if white { 0 } else { c[2] }));
                if has_white {
                    set_kind(app, *f, ChannelKind::White, Some(if white { 255 } else { 0 }));
                }
                if has_dim && !dimmer_held(app, *f) {
                    set_kind(app, *f, ChannelKind::Dimmer, Some(255));
                    app.held.insert(f | DIM_OPENED);
                }
            }
        }
        PresetKind::Position(x, y) => apply_xy(app, fixtures, x, y),
        PresetKind::Palette { id, group } => {
            for (a, v) in palette_addrs(app, id) {
                app.engine.with(|s| s.set_programmer(a.0, a.1, Some(v)));
            }
            if group == 1 {
                for f in fixtures {
                    let has_dim = app.project.fixture(*f).map(|x| x.has(ChannelKind::Dimmer)).unwrap_or(false);
                    if has_dim && !dimmer_held(app, *f) {
                        set_kind(app, *f, ChannelKind::Dimmer, Some(255));
                        app.held.insert(f | DIM_OPENED);
                    }
                }
            }
        }
    }
}

fn release_preset(app: &mut App, fixtures: &[u32], preset: PresetKind) {
    if let PresetKind::Palette { id, .. } = preset {
        for (a, _) in palette_addrs(app, id) {
            app.engine.with(|s| s.set_programmer(a.0, a.1, None));
        }
        for f in fixtures {
            if app.held.remove(&(f | DIM_OPENED)) {
                set_kind(app, *f, ChannelKind::Dimmer, None);
            }
        }
        return;
    }
    for f in fixtures {
        match preset {
            PresetKind::Level(_) => set_kind(app, *f, ChannelKind::Dimmer, None),
            PresetKind::Color(_) => {
                for k in [ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue, ChannelKind::White] {
                    set_kind(app, *f, k, None);
                }
                if app.held.remove(&(f | DIM_OPENED)) {
                    set_kind(app, *f, ChannelKind::Dimmer, None);
                }
            }
            PresetKind::Position(..) => {
                for k in [ChannelKind::Pan, ChannelKind::PanFine, ChannelKind::Tilt, ChannelKind::TiltFine] {
                    set_kind(app, *f, k, None);
                }
            }
            PresetKind::Palette { .. } => {}
        }
    }
}

fn preset_need(p: &PresetKind) -> &'static [ChannelKind] {
    match p {
        PresetKind::Level(_) => &[ChannelKind::Dimmer],
        PresetKind::Color(_) => &[ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue],
        PresetKind::Position(..) => &[ChannelKind::Pan, ChannelKind::Tilt],
        PresetKind::Palette { .. } => &[],
    }
}

fn fixtures_for(app: &App, need: &[ChannelKind]) -> Vec<u32> {
    app.project
        .fixtures
        .iter()
        .filter(|f| if need.len() == 3 { need.iter().all(|k| f.has(*k)) } else { need.iter().any(|k| f.has(*k)) })
        .map(|f| f.id)
        .collect()
}

fn page_bottom(app: &App, page: usize) -> f32 {
    app.project.console.pages[page].widgets.iter().map(|w| w.y + w.h).fold(0.0f32, f32::max)
}

fn push_widget(app: &mut App, page: usize, caption: String, rect: (f32, f32, f32, f32), color: Option<[u8; 3]>, kind: WidgetKind) {
    let id = app.project.alloc_id();
    app.project.console.pages[page].widgets.push(Widget {
        id,
        caption,
        x: rect.0,
        y: rect.1,
        w: rect.2,
        h: rect.3,
        color,
        hotkey: None,
        input: None,
        kind,
    });
}

fn row_items(app: &mut App, page: usize, title: &str, items: Vec<(String, Option<[u8; 3]>, WidgetKind)>) {
    let top = page_bottom(app, page);
    let top = if top > 0.0 { snap(top + 20.0, 10.0) } else { 10.0 };
    push_widget(app, page, title.to_string(), (10.0, top, 400.0, 26.0), None, WidgetKind::Label);
    for (i, (cap, color, kind)) in items.into_iter().enumerate() {
        let col = (i % 10) as f32;
        let row = (i / 10) as f32;
        push_widget(app, page, cap, (10.0 + col * 110.0, top + 32.0 + row * 66.0, 100.0, 56.0), color, kind);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum PresetRow {
    Intensity,
    Colors,
    Positions,
    Movements,
    Effects,
    Page,
}

fn add_preset_row(app: &mut App, row: PresetRow) {
    if row == PresetRow::Page {
        let name = t("preset.page_name");
        app.project.console.pages.push(ConsolePage { name, widgets: Vec::new() });
        app.vc.page = app.project.console.pages.len() - 1;
        for r in [PresetRow::Intensity, PresetRow::Colors, PresetRow::Positions, PresetRow::Movements, PresetRow::Effects] {
            add_preset_row(app, r);
        }
        return;
    }
    let page = app.vc.page.min(app.project.console.pages.len() - 1);
    match row {
        PresetRow::Intensity => {
            let fx = fixtures_for(app, &[ChannelKind::Dimmer]);
            let items = [("100 %", 255u8), ("75 %", 191), ("50 %", 128), ("25 %", 64), ("10 %", 26), (t("preset.off").as_str(), 0)]
                .iter()
                .map(|(c, v)| (c.to_string(), None, WidgetKind::Preset { fixtures: fx.clone(), preset: PresetKind::Level(*v) }))
                .collect();
            row_items(app, page, &t("preset.row_intensity"), items);
        }
        PresetRow::Colors => {
            let fx = fixtures_for(app, &[ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue]);
            let list: [(&str, [u8; 3]); 12] = [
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
            let items = list
                .iter()
                .map(|(k, c)| (t(k), Some(*c), WidgetKind::Preset { fixtures: fx.clone(), preset: PresetKind::Color(*c) }))
                .collect();
            row_items(app, page, &t("preset.row_colors"), items);
        }
        PresetRow::Positions => {
            let fx = fixtures_for(app, &[ChannelKind::Pan, ChannelKind::Tilt]);
            let list: [(&str, f32, f32); 7] = [
                ("preset.center", 0.5, 0.5),
                ("preset.audience", 0.5, 0.3),
                ("preset.floor", 0.5, 0.85),
                ("preset.up", 0.5, 0.05),
                ("preset.left", 0.25, 0.5),
                ("preset.right", 0.75, 0.5),
                ("preset.ceiling", 0.5, 0.0),
            ];
            let items = list
                .iter()
                .map(|(k, x, y)| (t(k), None, WidgetKind::Preset { fixtures: fx.clone(), preset: PresetKind::Position(*x, *y) }))
                .collect();
            row_items(app, page, &t("preset.row_positions"), items);
        }
        PresetRow::Movements | PresetRow::Effects => {
            let keys: &[&str] = if row == PresetRow::Movements {
                &[
                    "tpl.ballyhoo",
                    "tpl.slow_circle",
                    "tpl.figure_eight",
                    "tpl.audience_sweep",
                    "tpl.tilt_wave",
                    "tpl.fan",
                    "tpl.crossing",
                    "tpl.bounce",
                    "tpl.flower",
                    "tpl.search",
                ]
            } else {
                &[
                    "tpl.rainbow_wave",
                    "tpl.chase",
                    "tpl.strobe",
                    "tpl.random_strobe",
                    "tpl.sparkle",
                    "tpl.police",
                    "tpl.breathe",
                    "tpl.red_blue",
                    "tpl.fire",
                    "tpl.lightning",
                ]
            };
            let color = if row == PresetRow::Movements { [70, 110, 200] } else { [150, 70, 190] };
            let mut items = Vec::new();
            for k in keys {
                if let Some(tp) = crate::templates::TEMPLATES.iter().find(|tp| tp.key == *k) {
                    let fid = crate::templates::add_effect(&mut app.project, tp, t(tp.key));
                    items.push((t(tp.key), Some(color), WidgetKind::Button { action: ButtonAction::Toggle, function: Some(fid) }));
                }
            }
            let title = if row == PresetRow::Movements { t("preset.row_movements") } else { t("preset.row_effects") };
            row_items(app, page, &title, items);
        }
        PresetRow::Page => {}
    }
}

fn preset_menu(app: &mut App, ui: &mut egui::Ui) {
    let mut pick = None;
    ui.menu_button(t("preset.menu"), |ui| {
        ui.set_min_width(300.0);
        for (r, key) in [
            (PresetRow::Intensity, "preset.add_intensity"),
            (PresetRow::Colors, "preset.add_colors"),
            (PresetRow::Positions, "preset.add_positions"),
            (PresetRow::Movements, "preset.add_movements"),
            (PresetRow::Effects, "preset.add_effects"),
        ] {
            if theme::menu_row(ui, &t(key), 290.0).clicked() {
                pick = Some(r);
                ui.close_menu();
            }
        }
        ui.separator();
        if theme::menu_row(ui, &t("preset.add_page"), 290.0).clicked() {
            pick = Some(PresetRow::Page);
            ui.close_menu();
        }
    })
    .response
    .on_hover_text(t("preset.menu_tip"));
    if ui.small_button("?").on_hover_text(t("preset.help_title")).clicked() {
        app.vc.preset_help = true;
    }
    if let Some(r) = pick {
        add_preset_row(app, r);
        app.touch();
        if !app.settings.seen_preset_help {
            app.vc.preset_help = true;
        }
    }
}

fn preset_help(app: &mut App, ctx: &egui::Context) {
    if !app.vc.preset_help {
        return;
    }
    let r = egui::Modal::new(egui::Id::new("preset_help")).show(ctx, |ui| {
        ui.set_width(560.0);
        ui.heading(t("preset.help_title"));
        ui.add_space(6.0);
        for (i, k) in ["preset.help_1", "preset.help_2", "preset.help_3", "preset.help_4", "preset.help_5"].iter().enumerate() {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new(format!("{}", i + 1)).strong().color(theme::ACCENT()));
                ui.add(egui::Label::new(t(k)).wrap());
            });
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
        ui.add(theme::primary(t("preset.help_ok"))).clicked()
    });
    if r.inner || r.should_close() {
        app.vc.preset_help = false;
        if !app.settings.seen_preset_help {
            app.settings.seen_preset_help = true;
            app.settings.save();
        }
    }
}

fn snap(v: f32, g: f32) -> f32 {
    if g <= 1.0 {
        v.round()
    } else {
        (v / g).round() * g
    }
}

fn new_widget(app: &mut App, kind: WidgetKind) {
    let page = app.vc.page.min(app.project.console.pages.len() - 1);
    let (w, h) = match kind {
        WidgetKind::Button { .. } => (120.0, 60.0),
        WidgetKind::Slider { .. } => (70.0, 230.0),
        WidgetKind::XyPad { .. } => (220.0, 220.0),
        WidgetKind::ColorPicker { .. } => (220.0, 160.0),
        WidgetKind::CueList { .. } => (260.0, 280.0),
        WidgetKind::Label => (200.0, 30.0),
        WidgetKind::Preset { .. } => (100.0, 56.0),
        WidgetKind::SpeedDial => (170.0, 220.0),
        WidgetKind::Clock { .. } => (220.0, 96.0),
        WidgetKind::Frame { .. } => (320.0, 220.0),
    };
    let caption = t(kind.key());
    let pan = app.vc.pan.get(&page).copied().unwrap_or(Vec2::ZERO);
    let x0 = snap(pan.x.max(0.0) + 20.0, 10.0);
    let y0 = snap(pan.y.max(0.0) + 20.0, 10.0);
    let view_w = app.vc.view_w.max(400.0);
    let free = |x: f32, y: f32| {
        let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h)).expand(6.0);
        !app.project.console.pages[page].widgets.iter().any(|o| r.intersects(Rect::from_min_size(Pos2::new(o.x, o.y), Vec2::new(o.w, o.h))))
    };
    let mut spot = None;
    'outer: for row in 0..200 {
        let y = y0 + row as f32 * 20.0;
        let mut x = x0;
        while x + w <= x0 + view_w - 40.0 || x == x0 {
            if free(x, y) {
                spot = Some((x, y));
                break 'outer;
            }
            x += 20.0;
        }
    }
    let (x, y) = spot.unwrap_or((x0, page_bottom(app, page) + 20.0));
    let id = app.project.alloc_id();
    app.project.console.pages[page].widgets.push(Widget { id, caption, x, y, w, h, color: None, hotkey: None, input: None, kind });
    app.vc.selected = Some(id);
    app.touch();
}

fn quick_buttons(app: &mut App) {
    let page = app.vc.page.min(app.project.console.pages.len() - 1);
    let existing: HashSet<u32> = app.project.console.pages[page]
        .widgets
        .iter()
        .filter_map(|w| match w.kind {
            WidgetKind::Button { function, .. } => function,
            _ => None,
        })
        .collect();
    let funcs: Vec<(u32, String, FunctionType)> = app
        .project
        .functions
        .iter()
        .filter(|f| !existing.contains(&f.id) && !f.name.contains(" – step "))
        .map(|f| (f.id, f.name.clone(), f.ftype()))
        .collect();
    let base_y = app.project.console.pages[page].widgets.iter().map(|w| w.y + w.h).fold(0.0f32, f32::max) + 10.0;
    for (i, (fid, name, ft)) in funcs.into_iter().enumerate() {
        let col = (i % 8) as f32;
        let row = (i / 8) as f32;
        let id = app.project.alloc_id();
        let color = match ft {
            FunctionType::Scene => None,
            FunctionType::Chaser => Some([40, 70, 120]),
            FunctionType::Effect => Some([90, 45, 110]),
            FunctionType::Collection => Some([40, 95, 70]),
            FunctionType::PixelMap => Some([110, 60, 40]),
        };
        app.project.console.pages[page].widgets.push(Widget {
            id,
            caption: name,
            x: 10.0 + col * 130.0,
            y: base_y + row * 70.0,
            w: 120.0,
            h: 60.0,
            color,
            hotkey: None,
            input: None,
            kind: WidgetKind::Button { action: ButtonAction::Toggle, function: Some(fid) },
        });
    }
    app.touch();
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if app.project.console.pages.is_empty() {
        app.project.console.pages.push(ConsolePage { name: "Page 1".into(), widgets: Vec::new() });
    }
    app.vc.page = app.vc.page.min(app.project.console.pages.len() - 1);
    toolbar(app, ui);
    ui.add_space(4.0);
    if app.vc.edit {
        egui::SidePanel::right("vc_props")
            .resizable(true)
            .default_width(310.0)
            .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::same(8)))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| properties(app, ui));
            });
    }
    canvas(app, ui);
    preset_help(app, ui.ctx());
    edit_keys(app, ui.ctx());
    track_history(app, ui.ctx());
}

fn toolbar(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let pages: Vec<String> = app.project.console.pages.iter().map(|p| p.name.clone()).collect();
        for (i, name) in pages.iter().enumerate() {
            let sel = app.vc.page == i;
            if ui
                .add(egui::Button::new(RichText::new(name).color(if sel { theme::ACCENT() } else { theme::TEXT() })).fill(if sel {
                    theme::CARD_HI()
                } else {
                    theme::CARD()
                }))
                .clicked()
            {
                app.vc.page = i;
                app.vc.selected = None;
            }
        }
        if app.vc.edit {
            if ui.button("+").on_hover_text(t("vc.add_page")).clicked() {
                let n = app.project.console.pages.len() + 1;
                app.project.console.pages.push(ConsolePage { name: format!("Page {n}"), widgets: Vec::new() });
                app.vc.page = n - 1;
                app.touch();
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if app.vc.edit { t("vc.done") } else { t("vc.edit") };
            let b = egui::Button::new(RichText::new(label).strong().color(if app.vc.edit { Color32::BLACK } else { theme::TEXT() }))
                .fill(if app.vc.edit { theme::ACCENT() } else { theme::CARD_HI() });
            if ui.add(b).on_hover_text(t("vc.edit_hint")).clicked() {
                app.vc.edit = !app.vc.edit;
                app.learn = None;
                app.capture_hotkey = None;
            }
        });
    });
    if app.vc.edit {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("vc.add")).color(theme::DIM()));
            if theme::tip(ui.button(t("widget.button")), &t("widget.button"), &t("widget.button_tip")).clicked() {
                new_widget(app, WidgetKind::Button { action: ButtonAction::Toggle, function: None });
            }
            if theme::tip(ui.button(t("widget.slider")), &t("widget.slider"), &t("widget.slider_tip")).clicked() {
                new_widget(app, WidgetKind::Slider { mode: SliderMode::Playback { function: None }, value: 0 });
            }
            if theme::tip(ui.button(t("widget.xypad")), &t("widget.xypad"), &t("widget.xypad_tip")).clicked() {
                let fx = fixtures_for(app, &[ChannelKind::Pan, ChannelKind::Tilt]);
                new_widget(app, WidgetKind::XyPad { fixtures: fx, x: 0.5, y: 0.5, spread: 0.0, spots: Vec::new() });
            }
            if theme::tip(ui.button(t("widget.color")), &t("widget.color"), &t("widget.color_tip")).clicked() {
                new_widget(app, WidgetKind::ColorPicker { fixtures: Vec::new(), color: [255, 0, 0] });
            }
            if theme::tip(ui.button(t("widget.cuelist")), &t("widget.cuelist"), &t("widget.cuelist_tip")).clicked() {
                new_widget(app, WidgetKind::CueList { chaser: None });
            }
            if theme::tip(ui.button(t("widget.label")), &t("widget.label"), &t("widget.label_tip")).clicked() {
                new_widget(app, WidgetKind::Label);
            }
            if theme::tip(ui.button(t("widget.speed")), &t("widget.speed"), &t("widget.speed_tip")).clicked() {
                new_widget(app, WidgetKind::SpeedDial);
            }
            if theme::tip(ui.button(t("widget.clock")), &t("widget.clock"), &t("widget.clock_tip")).clicked() {
                new_widget(app, WidgetKind::Clock { mode: ClockMode::Countdown, seconds: 300 });
            }
            if theme::tip(ui.button(t("widget.frame")), &t("widget.frame"), &t("widget.frame_tip")).clicked() {
                new_widget(app, WidgetKind::Frame { solo: false });
            }
            if theme::tip(ui.button(t("widget.preset")), &t("widget.preset"), &t("widget.preset_tip")).clicked() {
                let fx = fixtures_for(app, &[ChannelKind::Dimmer]);
                new_widget(app, WidgetKind::Preset { fixtures: fx, preset: PresetKind::Level(255) });
            }
            if theme::tip(ui.button(t("widget.palette")), &t("widget.palette"), &t("widget.palette_tip")).clicked() {
                let first = app.project.palettes.first().map(|p| (p.id, p.kind.group(), p.name.clone()));
                let (id, group, _) = first.clone().unwrap_or((0, 1, String::new()));
                new_widget(app, WidgetKind::Preset { fixtures: Vec::new(), preset: PresetKind::Palette { id, group } });
                if let Some((_, _, name)) = first {
                    let page = app.vc.page;
                    if let Some(w) = app.project.console.pages.get_mut(page).and_then(|p| p.widgets.last_mut()) {
                        w.caption = name;
                    }
                }
            }
            ui.separator();
            if ui.button(t("vc.quick")).on_hover_text(t("vc.quick_hint")).clicked() {
                quick_buttons(app);
            }
            preset_menu(app, ui);
            ui.separator();
            if theme::tip(ui.add_enabled(!app.vc.undo.is_empty(), egui::Button::new(t("vc.undo"))), &t("vc.undo"), "Ctrl+Z").clicked() {
                undo(app);
            }
            if theme::tip(ui.add_enabled(!app.vc.redo.is_empty(), egui::Button::new(t("vc.redo"))), &t("vc.redo"), "Ctrl+Y / Ctrl+Shift+Z")
                .clicked()
            {
                redo(app);
            }
            theme::hint(ui, &t("vc.edit_keys"));
            ui.separator();
            ui.label(RichText::new(t("vc.grid")).color(theme::DIM()));
            let mut g = app.project.console.grid;
            if ui.add(egui::DragValue::new(&mut g).range(1.0..=50.0).speed(1.0)).changed() {
                app.project.console.grid = g;
                app.touch();
            }
            ui.separator();
            let page = app.vc.page;
            let mut name = app.vc.rename.clone().unwrap_or_else(|| app.project.console.pages[page].name.clone());
            ui.label(RichText::new(t("vc.page_name")).color(theme::DIM()));
            let r = ui.add(egui::TextEdit::singleline(&mut name).desired_width(120.0));
            if r.changed() {
                app.vc.rename = Some(name.clone());
            }
            if r.lost_focus() {
                if let Some(n) = app.vc.rename.take() {
                    app.project.console.pages[page].name = n;
                    app.touch();
                }
            }
            if app.project.console.pages.len() > 1 && ui.button(t("vc.delete_page")).clicked() {
                app.project.console.pages.remove(page);
                app.vc.page = page.saturating_sub(1);
                app.touch();
            }
        });
    }
}

fn canvas(app: &mut App, ui: &mut egui::Ui) {
    let page = app.vc.page;
    let running: HashSet<u32> = app.engine.with(|s| s.running().into_iter().filter(|r| !r.releasing).map(|r| r.fid).collect());
    let blackout = app.engine.with(|s| s.blackout);
    let mut widgets = app.project.console.pages[page].widgets.clone();
    widgets.sort_by_key(|w| !matches!(w.kind, WidgetKind::Frame { .. }));
    let pan = app.vc.pan.get(&page).copied().unwrap_or(Vec2::ZERO);
    egui::Frame::new().fill(theme::BG()).stroke(Stroke::new(1.0_f32, theme::LINE())).show(ui, |ui| {
        let (rect, bg) = ui.allocate_exact_size(ui.available_size(), Sense::click());
        app.vc.view_w = rect.width();
        let origin = rect.min - pan;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            let painter = ui.painter().clone();
            if app.vc.edit {
                let g = app.project.console.grid.max(5.0) * 2.0;
                let mut y = rect.top() + (g - pan.y.rem_euclid(g)) % g;
                while y < rect.bottom() {
                    let mut x = rect.left() + (g - pan.x.rem_euclid(g)) % g;
                    while x < rect.right() {
                        painter.rect_filled(Rect::from_center_size(Pos2::new(x, y), Vec2::splat(1.0)), CornerRadius::ZERO, theme::LINE());
                        x += g;
                    }
                    y += g;
                }
                if bg.clicked() {
                    app.vc.selected = None;
                }
            }
            if widgets.is_empty() {
                painter.text(origin + Vec2::new(24.0, 24.0), Align2::LEFT_TOP, t("vc.empty"), FontId::proportional(15.0), theme::DIM());
            }
            for w in &widgets {
                let wr = Rect::from_min_size(origin + Vec2::new(w.x, w.y), Vec2::new(w.w, w.h));
                if !wr.intersects(rect.expand(4.0)) {
                    continue;
                }
                if app.vc.edit {
                    edit_widget(app, ui, w, wr);
                } else {
                    play_widget(app, ui, w, wr, &running, blackout);
                }
            }
        });
        let hovered = ui.rect_contains_pointer(rect);
        let (pressed, down, delta, scroll, shift) = ui.input(|i| {
            (
                i.pointer.button_pressed(egui::PointerButton::Secondary),
                i.pointer.secondary_down(),
                i.pointer.delta(),
                i.smooth_scroll_delta,
                i.modifiers.shift,
            )
        });
        let was_panning = app.vc.panning;
        if pressed && hovered {
            app.vc.panning = true;
        }
        if !down {
            app.vc.panning = false;
        }
        let mut np = pan;
        if app.vc.panning && was_panning {
            np -= delta;
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if hovered && scroll != Vec2::ZERO && !ui.input(|i| i.modifiers.ctrl) {
            if shift && scroll.x == 0.0 {
                np.x -= scroll.y;
            } else {
                np -= scroll;
            }
        }
        np.x = np.x.max(-200.0);
        np.y = np.y.max(-200.0);
        if np != pan {
            app.vc.pan.insert(page, np);
        }
        if pan != Vec2::ZERO {
            let br = Rect::from_min_size(rect.right_bottom() - Vec2::new(118.0, 30.0), Vec2::new(110.0, 22.0));
            let r = ui.interact(br, egui::Id::new(("vc_home", page)), Sense::click());
            ui.painter().rect_filled(br, theme::R, if r.hovered() { theme::CARD_HI() } else { theme::CARD() });
            ui.painter().rect_stroke(br, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
            ui.painter().text(br.center(), Align2::CENTER_CENTER, t("vc.back_to_start"), FontId::proportional(12.0), theme::TEXT());
            if r.on_hover_text(t("vc.pan_hint")).clicked() {
                app.vc.pan.remove(&page);
            }
        }
    });
}

fn fmt_clock(s: f64, tenths: bool) -> String {
    let s = s.max(0.0);
    let h = (s / 3600.0).floor() as u64;
    let m = ((s % 3600.0) / 60.0).floor() as u64;
    let sec = s % 60.0;
    let body = if h > 0 { format!("{h}:{m:02}:{:02}", sec.floor() as u64) } else { format!("{m:02}:{:02}", sec.floor() as u64) };
    if tenths {
        format!("{body}.{}", ((sec.fract() * 10.0).floor() as u64).min(9))
    } else {
        body
    }
}

fn frame_paint(p: &egui::Painter, wr: Rect, w: &Widget) {
    p.rect_filled(wr, theme::R, theme::BG().lerp_to_gamma(theme::CARD(), 0.35));
    p.rect_stroke(wr, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
    let bar = Rect::from_min_size(wr.min, Vec2::new(wr.width(), 22.0));
    p.rect_filled(
        bar,
        CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 },
        w.color.map(|c| theme::rgb(c).gamma_multiply(0.45)).unwrap_or(theme::CARD()),
    );
    p.text(
        bar.left_center() + Vec2::new(8.0, 0.0),
        Align2::LEFT_CENTER,
        w.caption.to_uppercase(),
        FontId::proportional(11.0),
        theme::TEXT(),
    );
    if let WidgetKind::Frame { solo: true } = w.kind {
        p.text(bar.right_center() - Vec2::new(8.0, 0.0), Align2::RIGHT_CENTER, "SOLO", FontId::proportional(10.0), theme::ACCENT());
    }
}

fn draw_frame(p: &egui::Painter, r: Rect, fill: Color32, stroke: Stroke) {
    p.rect_filled(r, theme::R, fill);
    p.rect_stroke(r, theme::R, stroke, StrokeKind::Inside);
}

fn color_strip(p: &egui::Painter, r: Rect, c: Option<[u8; 3]>) {
    let col = c.map(theme::rgb).unwrap_or(theme::LINE());
    p.rect_filled(Rect::from_min_size(r.min + Vec2::new(1.0, 1.0), Vec2::new(r.width() - 2.0, 3.0)), CornerRadius::ZERO, col);
}

fn edit_widget(app: &mut App, ui: &mut egui::Ui, w: &Widget, wr: Rect) {
    let sel = app.vc.selected == Some(w.id);
    let p = ui.painter().clone();
    let is_frame = matches!(w.kind, WidgetKind::Frame { .. });
    if is_frame {
        frame_paint(&p, wr, w);
        p.rect_stroke(
            wr,
            theme::R,
            Stroke::new(if sel { 2.0_f32 } else { 1.0 }, if sel { theme::ACCENT() } else { theme::LINE() }),
            StrokeKind::Inside,
        );
    } else {
        draw_frame(&p, wr, theme::CARD(), Stroke::new(if sel { 2.0_f32 } else { 1.0 }, if sel { theme::ACCENT() } else { theme::LINE() }));
        color_strip(&p, wr, w.color);
        let galley = p.layout(w.caption.clone(), FontId::proportional(12.5), theme::TEXT(), wr.width() - 10.0);
        p.galley(wr.center() - galley.size() / 2.0, galley, theme::TEXT());
        p.text(
            wr.left_top() + Vec2::new(5.0, 6.0),
            Align2::LEFT_TOP,
            t(w.kind.key()).to_uppercase(),
            FontId::proportional(9.5),
            theme::DIM(),
        );
    }
    let grab = if is_frame { Rect::from_min_size(wr.min, Vec2::new(wr.width(), 24.0)) } else { wr };
    let body = ui.interact(grab, egui::Id::new(("vcw", w.id)), Sense::click_and_drag());
    if body.drag_started_by(egui::PointerButton::Primary) || body.clicked() {
        app.vc.selected = Some(w.id);
    }
    if body.drag_started_by(egui::PointerButton::Primary) {
        app.vc.drag_start = Some((w.id, Vec2::new(w.x, w.y), Vec2::new(w.w, w.h)));
        app.vc.drag_accum = Vec2::ZERO;
        app.vc.frame_children.clear();
        if is_frame {
            let fr = Rect::from_min_size(Pos2::new(w.x, w.y), Vec2::new(w.w, w.h));
            let page = app.vc.page.min(app.project.console.pages.len().saturating_sub(1));
            for o in &app.project.console.pages[page].widgets {
                let or = Rect::from_min_size(Pos2::new(o.x, o.y), Vec2::new(o.w, o.h));
                if o.id != w.id && fr.contains_rect(or) {
                    app.vc.frame_children.push((o.id, Vec2::new(o.x, o.y)));
                }
            }
        }
    }
    let handle = Rect::from_min_max(wr.right_bottom() - Vec2::new(14.0, 14.0), wr.right_bottom());
    for k in [4.0, 8.0] {
        p.line_segment(
            [Pos2::new(handle.right() - k, handle.bottom() - 2.0), Pos2::new(handle.right() - 2.0, handle.bottom() - k)],
            Stroke::new(1.0_f32, theme::DIM()),
        );
    }
    let hr = ui.interact(handle, egui::Id::new(("vch", w.id)), Sense::drag());
    if hr.drag_started_by(egui::PointerButton::Primary) {
        app.vc.selected = Some(w.id);
        app.vc.drag_start = Some((w.id, Vec2::new(w.x, w.y), Vec2::new(w.w, w.h)));
        app.vc.drag_accum = Vec2::ZERO;
    }
    let g = app.project.console.grid;
    if let Some((id, pos, size)) = app.vc.drag_start {
        if id == w.id {
            if hr.dragged_by(egui::PointerButton::Primary) {
                app.vc.drag_accum += hr.drag_delta();
                let ns = Vec2::new(snap((size.x + app.vc.drag_accum.x).max(30.0), g), snap((size.y + app.vc.drag_accum.y).max(20.0), g));
                if let Some(m) = find_mut(app, w.id) {
                    m.w = ns.x;
                    m.h = ns.y;
                }
                app.touch();
            } else if body.dragged_by(egui::PointerButton::Primary) {
                app.vc.drag_accum += body.drag_delta();
                let np = Vec2::new(snap((pos.x + app.vc.drag_accum.x).max(0.0), g), snap((pos.y + app.vc.drag_accum.y).max(0.0), g));
                if let Some(m) = find_mut(app, w.id) {
                    m.x = np.x;
                    m.y = np.y;
                }
                let d = np - pos;
                for (cid, cpos) in app.vc.frame_children.clone() {
                    if let Some(m) = find_mut(app, cid) {
                        m.x = (cpos.x + d.x).max(0.0);
                        m.y = (cpos.y + d.y).max(0.0);
                    }
                }
                app.touch();
            }
            if hr.drag_stopped() || body.drag_stopped() {
                app.vc.drag_start = None;
            }
        }
    }
}

fn hotkey_badge(p: &egui::Painter, wr: Rect, w: &Widget, col: Color32) {
    let mut s = String::new();
    if let Some(h) = &w.hotkey {
        s.push_str(&h.label());
    }
    if w.input.is_some() {
        if !s.is_empty() {
            s.push_str("  ");
        }
        s.push_str("EXT");
    }
    if !s.is_empty() {
        p.text(wr.right_bottom() - Vec2::new(6.0, 4.0), Align2::RIGHT_BOTTOM, s, FontId::proportional(10.0), col.gamma_multiply(0.7));
    }
}

fn play_widget(app: &mut App, ui: &mut egui::Ui, w: &Widget, wr: Rect, running: &HashSet<u32>, blackout: bool) {
    let p = ui.painter().clone();
    match &w.kind {
        WidgetKind::Button { action, function } => {
            let active = match action {
                ButtonAction::Toggle | ButtonAction::Flash => function.map(|f| running.contains(&f)).unwrap_or(false),
                ButtonAction::Blackout => blackout,
                _ => false,
            };
            let r = ui.interact(wr, egui::Id::new(("vcp", w.id)), Sense::click_and_drag());
            let down = r.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
            let was = app.held.contains(&w.id);
            if down && !was {
                app.held.insert(w.id);
                trigger(app, w.id, true, None);
            } else if !down && was {
                app.held.remove(&w.id);
                trigger(app, w.id, false, None);
            } else if !down && !was && r.clicked() {
                trigger(app, w.id, true, None);
                trigger(app, w.id, false, None);
            }
            let tint = w.color.map(theme::rgb).unwrap_or(theme::ACCENT());
            let fill = if active {
                theme::CARD().lerp_to_gamma(tint, 0.38)
            } else if down {
                theme::CARD_HI().lerp_to_gamma(tint, 0.15)
            } else if r.hovered() {
                theme::CARD_HI()
            } else {
                theme::CARD()
            };
            draw_frame(&p, wr, fill, Stroke::new(1.0_f32, if active { tint } else { theme::LINE() }));
            color_strip(&p, wr, w.color);
            theme::led(
                &p,
                wr.left_top() + Vec2::new(9.0, 11.0),
                active,
                if *action == ButtonAction::Blackout { theme::RED } else { theme::GREEN },
            );
            let galley = p.layout(w.caption.clone(), FontId::proportional(12.5), theme::STRONG(), wr.width() - 12.0);
            p.galley(wr.center() - galley.size() / 2.0 + Vec2::new(0.0, 2.0), galley, theme::STRONG());
            hotkey_badge(&p, wr, w, theme::DIM());
        }
        WidgetKind::Slider { mode, value } => {
            draw_frame(&p, wr, theme::CARD(), Stroke::new(1.0_f32, theme::LINE()));
            color_strip(&p, wr, w.color);
            let track =
                Rect::from_min_max(Pos2::new(wr.center().x - 4.0, wr.top() + 26.0), Pos2::new(wr.center().x + 4.0, wr.bottom() - 30.0));
            let r = ui.interact(wr, egui::Id::new(("vcs", w.id)), Sense::click_and_drag());
            if (r.dragged_by(egui::PointerButton::Primary) || r.clicked()) && track.height() > 4.0 {
                if let Some(pos) = r.interact_pointer_pos() {
                    let f = 1.0 - ((pos.y - track.top()) / track.height()).clamp(0.0, 1.0);
                    let nv = (f * 255.0).round() as u8;
                    if nv != *value {
                        apply_slider(app, w.id, nv);
                    }
                }
            }
            let f = *value as f32 / 255.0;
            p.rect_filled(track, CornerRadius::ZERO, theme::BG());
            p.rect_stroke(track, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Outside);
            let fill = Rect::from_min_max(Pos2::new(track.left(), track.bottom() - track.height() * f), track.right_bottom());
            p.rect_filled(fill, CornerRadius::ZERO, w.color.map(theme::rgb).unwrap_or(theme::ACCENT()).gamma_multiply(0.85));
            let knob_y = track.bottom() - track.height() * f;
            let knob = Rect::from_center_size(Pos2::new(track.center().x, knob_y), Vec2::new((wr.width() - 16.0).min(34.0), 10.0));
            p.rect_filled(knob, theme::R, theme::n(200, 200, 204));
            p.line_segment(
                [Pos2::new(knob.left() + 3.0, knob_y), Pos2::new(knob.right() - 3.0, knob_y)],
                Stroke::new(1.0_f32, theme::BG()),
            );
            let shown = match mode {
                SliderMode::Bpm => format!("{:.0}", 60.0 + f * 140.0),
                SliderMode::EffectSpeed { .. } => format!("{:.2}x", 2f32.powf((*value as f32 - 128.0) / 64.0)),
                SliderMode::Level { .. } => format!("{value}"),
                _ => format!("{:.0}%", f * 100.0),
            };
            p.text(Pos2::new(wr.center().x, wr.top() + 8.0), Align2::CENTER_TOP, shown, FontId::monospace(11.5), theme::TEXT());
            let galley = p.layout(w.caption.clone(), FontId::proportional(11.0), theme::DIM(), wr.width() - 6.0);
            p.galley(Pos2::new(wr.center().x - galley.size().x / 2.0, wr.bottom() - 24.0), galley, theme::DIM());
            hotkey_badge(&p, wr, w, theme::DIM());
        }
        WidgetKind::XyPad { fixtures, x, y, spread, spots } => {
            draw_frame(&p, wr, theme::CARD(), Stroke::new(1.0_f32, theme::LINE()));
            p.text(wr.left_top() + Vec2::new(8.0, 5.0), Align2::LEFT_TOP, &w.caption, FontId::proportional(12.0), theme::DIM());
            let chips_h = if wr.height() > 150.0 { 24.0 } else { 0.0 };
            let area = wr.shrink2(Vec2::new(8.0, 8.0)).with_min_y(wr.top() + 24.0).with_max_y(wr.bottom() - 8.0 - chips_h);
            p.rect_filled(area, theme::R, theme::BG());
            for k in 1..4 {
                let fx = area.left() + area.width() * k as f32 / 4.0;
                let fy = area.top() + area.height() * k as f32 / 4.0;
                let col = if k == 2 { theme::LINE() } else { theme::LINE().gamma_multiply(0.4) };
                p.line_segment([Pos2::new(fx, area.top()), Pos2::new(fx, area.bottom())], Stroke::new(1.0_f32, col));
                p.line_segment([Pos2::new(area.left(), fy), Pos2::new(area.right(), fy)], Stroke::new(1.0_f32, col));
            }
            let r = ui.interact(area, egui::Id::new(("vcxy", w.id)), Sense::click_and_drag());
            let (mut nx, mut ny) = (*x, *y);
            let fine = ui.input(|i| i.modifiers.shift);
            if r.double_clicked() {
                release_xy(app, fixtures);
            } else if r.dragged_by(egui::PointerButton::Primary) && fine {
                let d = r.drag_delta();
                nx = (nx + d.x / area.width() * 0.15).clamp(0.0, 1.0);
                ny = (ny + d.y / area.height() * 0.15).clamp(0.0, 1.0);
            } else if r.dragged_by(egui::PointerButton::Primary) || r.clicked() {
                if let Some(pos) = r.interact_pointer_pos() {
                    nx = ((pos.x - area.left()) / area.width()).clamp(0.0, 1.0);
                    ny = ((pos.y - area.top()) / area.height()).clamp(0.0, 1.0);
                }
            }
            let mut recall = None;
            let mut store = false;
            if chips_h > 0.0 {
                let mut cx = wr.left() + 8.0;
                let cy = wr.bottom() - 8.0 - chips_h + 3.0;
                for (i, sp) in spots.iter().enumerate().take(8) {
                    let cr = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(22.0, 20.0));
                    let near = (sp[0] - nx).abs() < 0.004 && (sp[1] - ny).abs() < 0.004;
                    let cresp = ui.interact(cr, egui::Id::new(("vcxys", w.id, i)), Sense::click());
                    p.rect_filled(
                        cr,
                        theme::R,
                        if near {
                            theme::ACCENT_DIM()
                        } else if cresp.hovered() {
                            theme::CARD_HI()
                        } else {
                            theme::BG()
                        },
                    );
                    p.rect_stroke(
                        cr,
                        theme::R,
                        Stroke::new(1.0_f32, if near { theme::ACCENT() } else { theme::LINE() }),
                        StrokeKind::Inside,
                    );
                    p.text(cr.center(), Align2::CENTER_CENTER, (i + 1).to_string(), FontId::proportional(11.0), theme::TEXT());
                    if cresp.on_hover_text(t("vc.xy_spot_tip")).clicked() {
                        recall = Some(*sp);
                    }
                    cx += 26.0;
                }
                if spots.len() < 8 && cx + 22.0 < wr.right() - 8.0 {
                    let cr = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(22.0, 20.0));
                    let cresp = ui.interact(cr, egui::Id::new(("vcxyadd", w.id)), Sense::click());
                    p.rect_stroke(
                        cr,
                        theme::R,
                        Stroke::new(1.0_f32, if cresp.hovered() { theme::ACCENT() } else { theme::LINE() }),
                        StrokeKind::Inside,
                    );
                    p.text(cr.center(), Align2::CENTER_CENTER, "+", FontId::proportional(13.0), theme::DIM());
                    if cresp.on_hover_text(t("vc.xy_store_tip")).clicked() {
                        store = true;
                    }
                }
            }
            if let Some(sp) = recall {
                nx = sp[0];
                ny = sp[1];
            }
            if (nx, ny) != (*x, *y) || recall.is_some() || r.clicked() {
                apply_xy_spread(app, fixtures, nx, ny, *spread);
                if let Some(m) = find_mut(app, w.id) {
                    if let WidgetKind::XyPad { x, y, .. } = &mut m.kind {
                        *x = nx;
                        *y = ny;
                    }
                }
            }
            if store {
                if let Some(m) = find_mut(app, w.id) {
                    if let WidgetKind::XyPad { spots, .. } = &mut m.kind {
                        spots.push([nx, ny]);
                    }
                }
                app.touch();
            }
            let n = fixtures.len();
            if spread.abs() > 0.001 && n > 1 {
                for i in 0..n {
                    let off = spread * (i as f32 / (n - 1) as f32 - 0.5);
                    let d = Pos2::new(area.left() + (nx + off).clamp(0.0, 1.0) * area.width(), area.top() + ny * area.height());
                    p.circle_filled(d, 3.0, theme::ACCENT().gamma_multiply(0.6));
                }
            }
            let dot = Pos2::new(area.left() + nx * area.width(), area.top() + ny * area.height());
            p.line_segment(
                [Pos2::new(dot.x, area.top()), Pos2::new(dot.x, area.bottom())],
                Stroke::new(1.0_f32, theme::ACCENT().gamma_multiply(0.35)),
            );
            p.line_segment(
                [Pos2::new(area.left(), dot.y), Pos2::new(area.right(), dot.y)],
                Stroke::new(1.0_f32, theme::ACCENT().gamma_multiply(0.35)),
            );
            p.rect_filled(Rect::from_center_size(dot, Vec2::splat(11.0)), CornerRadius::same(1), theme::ACCENT());
            p.rect_stroke(
                Rect::from_center_size(dot, Vec2::splat(11.0)),
                CornerRadius::same(1),
                Stroke::new(1.0_f32, Color32::BLACK),
                StrokeKind::Inside,
            );
            p.text(
                area.right_bottom() - Vec2::new(4.0, 4.0),
                Align2::RIGHT_BOTTOM,
                format!("{:.0} / {:.0}", nx * 255.0, ny * 255.0),
                FontId::proportional(10.0),
                theme::DIM(),
            );
            if fixtures.is_empty() {
                p.text(area.center(), Align2::CENTER_CENTER, t("vc.xy_no_fixtures"), FontId::proportional(11.0), theme::YELLOW);
            }
            r.on_hover_text(t("vc.xy_tip"));
        }
        WidgetKind::SpeedDial => {
            draw_frame(&p, wr, theme::CARD(), Stroke::new(1.0_f32, theme::LINE()));
            p.text(wr.left_top() + Vec2::new(8.0, 5.0), Align2::LEFT_TOP, &w.caption, FontId::proportional(12.0), theme::DIM());
            let (bpm, phase) = app.engine.with(|s| (s.bpm, s.beat_phase()));
            let btn_h = 26.0;
            let dial = wr.shrink2(Vec2::new(10.0, 6.0)).with_min_y(wr.top() + 22.0).with_max_y(wr.bottom() - btn_h - 12.0);
            let rad = (dial.width().min(dial.height()) / 2.0 - 4.0).max(10.0);
            let c = dial.center();
            let start = 0.75 * std::f32::consts::PI;
            let sweep = 1.5 * std::f32::consts::PI;
            let f = ((bpm - 30.0) / 270.0).clamp(0.0, 1.0);
            let arc = |a0: f32, a1: f32| -> Vec<Pos2> {
                (0..=48)
                    .map(|k| {
                        let a = a0 + (a1 - a0) * k as f32 / 48.0;
                        c + Vec2::new(a.cos(), a.sin()) * rad
                    })
                    .collect()
            };
            p.add(egui::Shape::line(arc(start, start + sweep), Stroke::new(5.0_f32, theme::BG())));
            p.add(egui::Shape::line(arc(start, start + sweep * f), Stroke::new(5.0_f32, theme::ACCENT())));
            for k in 0..=9 {
                let a = start + sweep * k as f32 / 9.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * (rad - 12.0), c + d * (rad - 8.0)], Stroke::new(1.0_f32, theme::DIM()));
            }
            p.text(
                c - Vec2::new(0.0, 6.0),
                Align2::CENTER_CENTER,
                format!("{bpm:.1}"),
                FontId::monospace((rad * 0.42).clamp(12.0, 30.0)),
                theme::STRONG(),
            );
            p.text(c + Vec2::new(0.0, rad * 0.32), Align2::CENTER_CENTER, "BPM", FontId::proportional(10.5), theme::DIM());
            theme::led(&p, c + Vec2::new(0.0, rad * 0.58), phase.fract() < 0.15, theme::ACCENT());
            let dr = ui.interact(Rect::from_center_size(c, Vec2::splat(rad * 2.0)), egui::Id::new(("vcsd", w.id)), Sense::click_and_drag());
            let mut nb = bpm;
            if dr.dragged_by(egui::PointerButton::Primary) {
                let step = if ui.input(|i| i.modifiers.shift) { 0.05 } else { 0.25 };
                nb -= dr.drag_delta().y * step;
            }
            if dr.hovered() {
                let sc = ui.input(|i| i.raw_scroll_delta.y);
                if sc != 0.0 {
                    nb += if sc > 0.0 { 1.0 } else { -1.0 };
                }
            }
            let row =
                Rect::from_min_max(Pos2::new(wr.left() + 6.0, wr.bottom() - btn_h - 6.0), Pos2::new(wr.right() - 6.0, wr.bottom() - 6.0));
            let labels = ["½", "−", "TAP", "+", "×2"];
            let bw = (row.width() - 4.0 * 3.0) / 5.0;
            for (i, l) in labels.iter().enumerate() {
                let br = Rect::from_min_size(Pos2::new(row.left() + i as f32 * (bw + 3.0), row.top()), Vec2::new(bw, btn_h));
                let resp = ui.interact(br, egui::Id::new(("vcsdb", w.id, i)), Sense::click());
                p.rect_filled(
                    br,
                    theme::R,
                    if resp.is_pointer_button_down_on() {
                        theme::ACCENT_DIM()
                    } else if resp.hovered() {
                        theme::CARD_HI()
                    } else {
                        theme::BG()
                    },
                );
                p.rect_stroke(br, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
                p.text(br.center(), Align2::CENTER_CENTER, *l, FontId::proportional(12.0), theme::TEXT());
                if resp.clicked() {
                    match i {
                        0 => nb = bpm / 2.0,
                        1 => nb = bpm - 1.0,
                        2 => app.engine.with(|s| s.tap()),
                        3 => nb = bpm + 1.0,
                        _ => nb = bpm * 2.0,
                    }
                }
            }
            if (nb - bpm).abs() > 1e-4 {
                let nb = nb.clamp(30.0, 300.0);
                app.engine.with(|s| s.bpm = nb);
            }
            dr.on_hover_text(t("vc.speed_tip"));
        }
        WidgetKind::Clock { mode, seconds } => {
            draw_frame(&p, wr, theme::CARD(), Stroke::new(1.0_f32, theme::LINE()));
            p.text(wr.left_top() + Vec2::new(8.0, 5.0), Align2::LEFT_TOP, &w.caption, FontId::proportional(12.0), theme::DIM());
            let st = app.vc.clocks.get(&w.id).copied().unwrap_or((false, None, 0.0));
            let elapsed = st.2 + st.1.map(|s| s.elapsed().as_secs_f64()).unwrap_or(0.0);
            let (text, alarm) = match mode {
                ClockMode::Time => (chrono::Local::now().format("%H:%M:%S").to_string(), false),
                ClockMode::Stopwatch => (fmt_clock(elapsed, true), false),
                ClockMode::Countdown => {
                    let left = *seconds as f64 - elapsed;
                    (fmt_clock(left.max(0.0).ceil(), false), left <= 0.0 && st.0)
                }
            };
            let flash = alarm && (ui.input(|i| i.time) * 2.0).fract() < 0.5;
            if flash {
                p.rect_filled(wr.shrink(1.0), theme::R, theme::RED.gamma_multiply(0.35));
            }
            let size = (wr.height() * 0.42).clamp(14.0, 64.0).min(wr.width() / (text.len() as f32 * 0.62));
            p.text(
                wr.center() + Vec2::new(0.0, 6.0),
                Align2::CENTER_CENTER,
                &text,
                FontId::monospace(size),
                if alarm { theme::RED } else { theme::STRONG() },
            );
            if *mode != ClockMode::Time {
                let r = ui.interact(wr, egui::Id::new(("vcclk", w.id)), Sense::click());
                let rr = Rect::from_min_size(wr.right_top() + Vec2::new(-52.0, 4.0), Vec2::new(46.0, 18.0));
                let reset = ui.interact(rr, egui::Id::new(("vcclkr", w.id)), Sense::click());
                p.text(
                    rr.center(),
                    Align2::CENTER_CENTER,
                    t("vc.clock_reset"),
                    FontId::proportional(10.5),
                    if reset.hovered() { theme::TEXT() } else { theme::DIM() },
                );
                p.text(
                    wr.left_bottom() + Vec2::new(8.0, -5.0),
                    Align2::LEFT_BOTTOM,
                    if st.0 { t("vc.clock_running") } else { t("vc.clock_stopped") },
                    FontId::proportional(10.0),
                    if st.0 { theme::GREEN } else { theme::DIM() },
                );
                if reset.clicked() {
                    app.vc.clocks.remove(&w.id);
                } else if r.clicked() {
                    let e = app.vc.clocks.entry(w.id).or_insert((false, None, 0.0));
                    if e.0 {
                        e.2 += e.1.map(|s| s.elapsed().as_secs_f64()).unwrap_or(0.0);
                        e.1 = None;
                        e.0 = false;
                    } else {
                        e.1 = Some(std::time::Instant::now());
                        e.0 = true;
                    }
                }
                r.on_hover_text(t("vc.clock_tip"));
            }
        }
        WidgetKind::Frame { .. } => frame_paint(&p, wr, w),
        WidgetKind::ColorPicker { fixtures, .. } => {
            draw_frame(&p, wr, theme::CARD(), Stroke::new(1.0_f32, theme::LINE()));
            p.text(wr.left_top() + Vec2::new(8.0, 5.0), Align2::LEFT_TOP, &w.caption, FontId::proportional(12.0), theme::DIM());
            let area = wr.shrink(8.0).with_min_y(wr.top() + 24.0);
            let cols = 5usize;
            let n = PALETTE.len() + 1;
            let rows = n.div_ceil(cols);
            let cw = area.width() / cols as f32;
            let ch = area.height() / rows as f32;
            for i in 0..n {
                let cell = Rect::from_min_size(area.min + Vec2::new((i % cols) as f32 * cw, (i / cols) as f32 * ch), Vec2::new(cw, ch))
                    .shrink(3.0);
                let r = ui.interact(cell, egui::Id::new(("vcc", w.id, i)), Sense::click());
                if i < PALETTE.len() {
                    p.rect_filled(cell, theme::R, theme::rgb(PALETTE[i]));
                    if r.clicked() {
                        let fx = fixtures.clone();
                        apply_color(app, &fx, Some(PALETTE[i]));
                        if let Some(m) = find_mut(app, w.id) {
                            if let WidgetKind::ColorPicker { color, .. } = &mut m.kind {
                                *color = PALETTE[i];
                            }
                        }
                    }
                } else {
                    p.rect_stroke(cell, theme::R, Stroke::new(1.0_f32, theme::DIM()), StrokeKind::Inside);
                    p.text(cell.center(), Align2::CENTER_CENTER, t("vc.off"), FontId::proportional(11.0), theme::DIM());
                    if r.clicked() {
                        let fx = fixtures.clone();
                        apply_color(app, &fx, None);
                    }
                }
                if r.hovered() {
                    p.rect_stroke(cell, theme::R, Stroke::new(2.0_f32, theme::STRONG()), StrokeKind::Outside);
                }
            }
        }
        WidgetKind::CueList { chaser } => {
            draw_frame(&p, wr, theme::CARD(), Stroke::new(1.0_f32, theme::LINE()));
            let chaser = *chaser;
            let steps: Vec<(String, f32, f32, bool)> = match chaser.and_then(|c| app.project.function(c)).map(|f| &f.body) {
                Some(FunctionBody::Chaser { steps, .. }) => steps
                    .iter()
                    .map(|s| (if s.note.is_empty() { app.function_name(Some(s.function)) } else { s.note.clone() }, s.fade, s.hold, s.go))
                    .collect(),
                _ => Vec::new(),
            };
            let state = chaser.and_then(|c| app.engine.with(|s| s.cue_state(c)));
            let cur = state.map(|s| s.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(wr.shrink(8.0)), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&w.caption).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let txt = match (cur, steps.len()) {
                            (Some(c), n) => format!("{} / {}", c + 1, n),
                            (None, n) => format!("– / {n}"),
                        };
                        ui.label(RichText::new(txt).monospace().size(11.0).color(theme::DIM()));
                    });
                });
                ui.add_space(2.0);
                let bw = ui.available_width();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let go_w = (bw - 4.0 * 2.0 - 2.0 * 54.0).max(60.0);
                    let waiting = state.map(|s| s.2).unwrap_or(true);
                    let go = egui::Button::new(RichText::new(t("cue.go")).strong().size(15.0).color(Color32::WHITE))
                        .fill(if waiting { theme::GREEN } else { theme::GREEN.gamma_multiply(0.55) })
                        .min_size(Vec2::new(go_w, 32.0));
                    if ui.add(go).clicked() {
                        if let Some(c) = chaser {
                            start_function(app, c);
                            app.engine.with(|s| s.step(c, 1));
                        }
                    }
                    if ui.add(egui::Button::new(t("cue.back")).min_size(Vec2::new(54.0, 32.0))).clicked() {
                        if let Some(c) = chaser {
                            app.engine.with(|s| s.step(c, -1));
                        }
                    }
                    if ui.add(egui::Button::new(t("cue.stop")).min_size(Vec2::new(54.0, 32.0))).clicked() {
                        if let Some(c) = chaser {
                            app.engine.with(|s| s.stop(c));
                        }
                    }
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical().id_salt(("cue", w.id)).auto_shrink([false; 2]).show(ui, |ui| {
                    let row_w = ui.available_width();
                    for (i, (name, fade, hold, go)) in steps.iter().enumerate() {
                        let sel = cur == Some(i);
                        let next = cur.map(|c| (c + 1) % steps.len().max(1) == i).unwrap_or(i == 0);
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                        let pp = ui.painter_at(r);
                        let fill = if sel {
                            theme::ACCENT().gamma_multiply(0.22)
                        } else if resp.hovered() {
                            theme::CARD_HI()
                        } else {
                            Color32::TRANSPARENT
                        };
                        pp.rect_filled(r, CornerRadius::ZERO, fill);
                        if sel {
                            if let Some((_, prog, _)) = state {
                                pp.rect_filled(
                                    Rect::from_min_size(Pos2::new(r.left(), r.bottom() - 2.0), Vec2::new(r.width() * prog, 2.0)),
                                    CornerRadius::ZERO,
                                    theme::ACCENT(),
                                );
                            }
                            pp.rect_filled(Rect::from_min_size(r.min, Vec2::new(3.0, r.height())), CornerRadius::ZERO, theme::ACCENT());
                        } else if next {
                            pp.rect_filled(
                                Rect::from_min_size(r.min, Vec2::new(3.0, r.height())),
                                CornerRadius::ZERO,
                                theme::GREEN.gamma_multiply(0.7),
                            );
                        }
                        let col = if sel { theme::STRONG() } else { theme::TEXT() };
                        pp.text(
                            Pos2::new(r.left() + 10.0, r.center().y),
                            Align2::LEFT_CENTER,
                            format!("{}", i + 1),
                            FontId::monospace(11.0),
                            theme::DIM(),
                        );
                        let right = format!("{:.1} / {}", fade, if *go { t("cue.go") } else { format!("{hold:.1}") });
                        let rg = pp.text(
                            Pos2::new(r.right() - 6.0, r.center().y),
                            Align2::RIGHT_CENTER,
                            right,
                            FontId::monospace(10.5),
                            if *go { theme::GREEN } else { theme::DIM() },
                        );
                        let name_clip = Rect::from_min_max(Pos2::new(r.left() + 34.0, r.top()), Pos2::new(rg.left() - 6.0, r.bottom()));
                        ui.painter_at(name_clip).text(
                            Pos2::new(name_clip.left(), r.center().y),
                            Align2::LEFT_CENTER,
                            name,
                            FontId::proportional(12.5),
                            col,
                        );
                        if resp.clicked() {
                            if let Some(c) = chaser {
                                start_function(app, c);
                                app.engine.with(|s| s.goto_step(c, i));
                            }
                        }
                    }
                    if steps.is_empty() {
                        ui.label(RichText::new(t("vc.no_chaser")).color(theme::DIM()));
                    }
                });
            });
            if state.is_some() {
                ui.ctx().request_repaint();
            }
        }
        WidgetKind::Preset { preset, fixtures } => {
            let r = ui.interact(wr, egui::Id::new(("vcpr", w.id)), Sense::click());
            if r.clicked() {
                trigger(app, w.id, true, None);
            }
            let active = preset_active(app, w.id);
            let tint = match preset {
                PresetKind::Color(c) => theme::rgb(*c),
                _ => w.color.map(theme::rgb).unwrap_or(theme::ACCENT()),
            };
            let fill = if active {
                theme::CARD().lerp_to_gamma(theme::ACCENT(), 0.18)
            } else if r.hovered() {
                theme::CARD_HI()
            } else {
                theme::CARD()
            };
            draw_frame(&p, wr, fill, Stroke::new(if active { 2.0_f32 } else { 1.0 }, if active { theme::ACCENT() } else { theme::LINE() }));
            let inner = wr.shrink(6.0);
            match preset {
                PresetKind::Color(c) => {
                    let sw = Rect::from_min_max(inner.min, Pos2::new(inner.right(), inner.top() + inner.height() * 0.5));
                    p.rect_filled(sw, CornerRadius::same(2), theme::rgb(*c));
                }
                PresetKind::Level(v) => {
                    let bar = Rect::from_min_max(Pos2::new(inner.left(), inner.top() + 4.0), Pos2::new(inner.right(), inner.top() + 10.0));
                    p.rect_filled(bar, CornerRadius::same(1), theme::BG());
                    p.rect_filled(
                        Rect::from_min_size(bar.min, Vec2::new(bar.width() * *v as f32 / 255.0, bar.height())),
                        CornerRadius::same(1),
                        theme::n(230, 230, 236),
                    );
                }
                PresetKind::Position(x, y) => {
                    let bx = Rect::from_min_size(inner.min, Vec2::new(26.0, 20.0));
                    p.rect_stroke(bx, CornerRadius::same(1), Stroke::new(1.0_f32, theme::DIM()), StrokeKind::Inside);
                    p.circle_filled(Pos2::new(bx.left() + bx.width() * x, bx.top() + bx.height() * y), 2.5, theme::ACCENT());
                }
                PresetKind::Palette { id, .. } => match app.project.palette_swatch(*id) {
                    Some(c) => {
                        let sw = Rect::from_min_max(inner.min, Pos2::new(inner.right(), inner.top() + inner.height() * 0.5));
                        p.rect_filled(sw, CornerRadius::same(2), theme::rgb(c));
                    }
                    None => {
                        let tag = app.project.palette(*id).map(|pl| t(pl.kind.key())).unwrap_or_else(|| t("common.missing"));
                        p.text(inner.left_top(), Align2::LEFT_TOP, tag.to_uppercase(), FontId::proportional(9.5), theme::DIM());
                    }
                },
            }
            theme::led(&p, wr.right_top() + Vec2::new(-9.0, 11.0), active, theme::GREEN);
            let _ = tint;
            let galley = p.layout(w.caption.clone(), FontId::proportional(12.0), theme::STRONG(), wr.width() - 10.0);
            p.galley(Pos2::new(wr.center().x - galley.size().x / 2.0, wr.bottom() - 6.0 - galley.size().y), galley, theme::STRONG());
            let fixtures = &effective_fixtures(app, fixtures, preset);
            if fixtures.is_empty() {
                p.text(wr.left_bottom() + Vec2::new(5.0, -4.0), Align2::LEFT_BOTTOM, "!", FontId::proportional(11.0), theme::YELLOW);
            }
            hotkey_badge(&p, wr, w, theme::DIM());
            let n = fixtures.len();
            r.on_hover_text(if n == 0 { t("preset.no_fixtures") } else { tf("preset.fixture_count", &[("n", n.to_string())]) });
        }
        WidgetKind::Label => {
            if let Some(c) = w.color {
                p.rect_filled(Rect::from_min_size(wr.min, Vec2::new(3.0, wr.height())), CornerRadius::ZERO, theme::rgb(c));
            }
            p.text(
                wr.left_center() + Vec2::new(8.0, 0.0),
                Align2::LEFT_CENTER,
                w.caption.to_uppercase(),
                FontId::proportional(12.0),
                theme::DIM(),
            );
        }
    }
}

pub fn function_combo(ui: &mut egui::Ui, app: &App, id: &str, value: &mut Option<u32>, filter: Option<FunctionType>) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).width(230.0).selected_text(app.function_name(*value)).show_ui(ui, |ui| {
        if ui.selectable_label(value.is_none(), t("common.none")).clicked() {
            *value = None;
            changed = true;
        }
        for f in &app.project.functions {
            if filter.map(|ft| ft != f.ftype()).unwrap_or(false) {
                continue;
            }
            if ui.selectable_label(*value == Some(f.id), format!("{}  {}", f.ftype().icon(), f.name)).clicked() {
                *value = Some(f.id);
                changed = true;
            }
        }
    });
    changed
}

fn fixture_checklist(ui: &mut egui::Ui, app: &App, list: &mut Vec<u32>, need: &[ChannelKind]) -> bool {
    let mut changed = false;
    for f in &app.project.fixtures {
        if !need.is_empty() && !need.iter().any(|k| f.has(*k)) {
            continue;
        }
        let mut on = list.contains(&f.id);
        if ui.checkbox(&mut on, format!("{}  (U{} @{})", f.name, f.universe + 1, f.address)).changed() {
            if on {
                list.push(f.id);
            } else {
                list.retain(|x| *x != f.id);
            }
            changed = true;
        }
    }
    changed
}

fn effect_need(g: EffectGroup) -> &'static [ChannelKind] {
    match g {
        EffectGroup::Movement => &[ChannelKind::Pan, ChannelKind::Tilt],
        EffectGroup::Color => &[ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue],
        EffectGroup::Intensity => &[],
    }
}

fn effect_fixtures(app: &mut App, ui: &mut egui::Ui, fid: u32) {
    let Some(FunctionBody::Effect(e)) = app.project.function(fid).map(|f| f.body.clone()) else { return };
    let group = e.kind.group();
    let need = effect_need(group);
    let mut list = e.fixtures.clone();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(t(if group == EffectGroup::Movement { "vc.effect_movers" } else { "vc.effect_fixtures" }));
        theme::hint(ui, &t("vc.effect_fixtures_hint"));
    });
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui.small_button(t("fx.all")).clicked() {
            list = crate::templates::fitting(&app.project, group);
            changed = true;
        }
        if ui.small_button(t("fx.none")).clicked() {
            list.clear();
            changed = true;
        }
    });
    changed |= fixture_checklist(ui, app, &mut list, need);
    if app.project.fixtures.iter().all(|f| !need.is_empty() && !need.iter().any(|k| f.has(*k))) {
        theme::note(ui, &t("preset.none_fitting"));
    }
    let all_key = match group {
        EffectGroup::Movement => "vc.effect_all_movement",
        EffectGroup::Color => "vc.effect_all_color",
        EffectGroup::Intensity => "vc.effect_all_intensity",
    };
    let mut targets = vec![fid];
    if theme::tip(ui.button(t(all_key)), &t(all_key), &t("vc.effect_all_tip")).clicked() {
        let page = app.vc.page.min(app.project.console.pages.len() - 1);
        for w in &app.project.console.pages[page].widgets {
            if let WidgetKind::Button { function: Some(f), .. } = w.kind {
                if let Some(FunctionBody::Effect(o)) = app.project.function(f).map(|x| &x.body) {
                    if o.kind.group() == group {
                        targets.push(f);
                    }
                }
            }
        }
        changed = true;
    }
    if changed {
        for f in app.project.functions.iter_mut().filter(|f| targets.contains(&f.id)) {
            if let FunctionBody::Effect(o) = &mut f.body {
                o.fixtures = list.clone();
            }
        }
        app.touch();
    }
}

fn properties(app: &mut App, ui: &mut egui::Ui) {
    let Some(id) = app.vc.selected else {
        theme::note(ui, &t("vc.select_hint"));
        return;
    };
    let Some(mut w) = find(app, id) else {
        app.vc.selected = None;
        return;
    };
    let before = w.clone();
    let mut row_copy: Option<(u8, Vec<u32>)> = None;
    ui.heading(t(w.kind.key()));
    ui.add_space(4.0);
    egui::Grid::new("vcprops").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label(t("vc.caption"));
        ui.text_edit_singleline(&mut w.caption);
        ui.end_row();
        ui.label(t("vc.color"));
        ui.horizontal(|ui| {
            let mut has = w.color.is_some();
            if ui.checkbox(&mut has, "").changed() {
                w.color = if has { Some([60, 70, 90]) } else { None };
            }
            if let Some(c) = w.color.as_mut() {
                egui::color_picker::color_edit_button_srgb(ui, c);
            }
        });
        ui.end_row();
        ui.label(t("vc.position"));
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut w.x).range(0.0..=5000.0).prefix("X "));
            ui.add(egui::DragValue::new(&mut w.y).range(0.0..=5000.0).prefix("Y "));
        });
        ui.end_row();
        ui.label(t("vc.size"));
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut w.w).range(30.0..=3000.0).prefix("W "));
            ui.add(egui::DragValue::new(&mut w.h).range(20.0..=3000.0).prefix("H "));
        });
        ui.end_row();
    });
    ui.separator();
    match &mut w.kind {
        WidgetKind::Button { action, function } => {
            ui.label(t("vc.action"));
            egui::ComboBox::from_id_salt("btn_action").selected_text(t(action.key())).show_ui(ui, |ui| {
                for a in ButtonAction::ALL {
                    ui.selectable_value(action, a, t(a.key()));
                }
            });
            if action.needs_function() {
                ui.label(t("vc.function"));
                let filter = matches!(action, ButtonAction::NextStep | ButtonAction::PrevStep).then_some(FunctionType::Chaser);
                function_combo(ui, app, "btn_fn", function, filter);
                if let Some(fid) = *function {
                    effect_fixtures(app, ui, fid);
                }
            }
        }
        WidgetKind::Slider { mode, .. } => {
            ui.label(t("vc.slider_mode"));
            let cur = mode.key();
            egui::ComboBox::from_id_salt("sl_mode").selected_text(t(cur)).show_ui(ui, |ui| {
                let opts = [
                    SliderMode::Playback { function: None },
                    SliderMode::Level { channels: Vec::new() },
                    SliderMode::GrandMaster,
                    SliderMode::Bpm,
                    SliderMode::EffectSpeed { function: None },
                ];
                for o in opts {
                    if ui.selectable_label(o.key() == cur, t(o.key())).clicked() && o.key() != cur {
                        *mode = o;
                    }
                }
            });
            match mode {
                SliderMode::Playback { function } => {
                    ui.label(t("vc.function"));
                    function_combo(ui, app, "sl_fn", function, None);
                }
                SliderMode::EffectSpeed { function } => {
                    ui.label(t("vc.function"));
                    function_combo(ui, app, "sl_fx", function, Some(FunctionType::Effect));
                }
                SliderMode::Level { channels } => {
                    ui.label(t("vc.level_channels"));
                    for f in &app.project.fixtures {
                        egui::CollapsingHeader::new(format!("{} (U{} @{})", f.name, f.universe + 1, f.address))
                            .id_salt(("lvl", f.id))
                            .show(ui, |ui| {
                                for (i, c) in f.channels.iter().enumerate() {
                                    let key = (f.id, i as u16);
                                    let mut on = channels.contains(&key);
                                    if ui.checkbox(&mut on, format!("{}: {}", i + 1, c.name)).changed() {
                                        if on {
                                            channels.push(key);
                                        } else {
                                            channels.retain(|k| *k != key);
                                        }
                                    }
                                }
                            });
                    }
                }
                _ => {}
            }
        }
        WidgetKind::XyPad { fixtures, spread, spots, .. } => {
            ui.label(t("vc.fixtures_move"));
            fixture_checklist(ui, app, fixtures, &[ChannelKind::Pan, ChannelKind::Tilt]);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(t("vc.xy_spread"));
                ui.add(egui::Slider::new(spread, -1.0..=1.0).fixed_decimals(2));
                theme::hint(ui, &t("vc.xy_spread_hint"));
            });
            ui.add_space(4.0);
            ui.label(t("vc.xy_spots"));
            let mut remove = None;
            for (i, sp) in spots.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}   {:.0} / {:.0}", i + 1, sp[0] * 255.0, sp[1] * 255.0));
                    if ui.small_button("×").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                spots.remove(i);
            }
            if spots.is_empty() {
                ui.label(RichText::new(t("vc.xy_spots_hint")).size(12.0).color(theme::DIM()));
            }
        }
        WidgetKind::SpeedDial => {
            ui.label(RichText::new(t("vc.speed_tip")).size(12.0).color(theme::DIM()));
        }
        WidgetKind::Clock { mode, seconds } => {
            ui.label(t("vc.clock_mode"));
            egui::ComboBox::from_id_salt("clk_mode")
                .selected_text(t(match mode {
                    ClockMode::Time => "vc.clock_time",
                    ClockMode::Stopwatch => "vc.clock_stopwatch",
                    ClockMode::Countdown => "vc.clock_countdown",
                }))
                .show_ui(ui, |ui| {
                    ui.selectable_value(mode, ClockMode::Time, t("vc.clock_time"));
                    ui.selectable_value(mode, ClockMode::Stopwatch, t("vc.clock_stopwatch"));
                    ui.selectable_value(mode, ClockMode::Countdown, t("vc.clock_countdown"));
                });
            if *mode == ClockMode::Countdown {
                ui.horizontal(|ui| {
                    ui.label(t("vc.clock_length"));
                    let mut m = *seconds / 60;
                    let mut s2 = *seconds % 60;
                    let a = ui.add(egui::DragValue::new(&mut m).range(0..=600).suffix(" min")).changed();
                    let b = ui.add(egui::DragValue::new(&mut s2).range(0..=59).suffix(" s")).changed();
                    if a || b {
                        *seconds = m * 60 + s2;
                    }
                });
            }
            ui.label(RichText::new(t("vc.clock_tip")).size(12.0).color(theme::DIM()));
        }
        WidgetKind::Frame { solo } => {
            ui.checkbox(solo, t("vc.frame_solo"));
            ui.label(RichText::new(t("vc.frame_hint")).size(12.0).color(theme::DIM()));
        }
        WidgetKind::ColorPicker { fixtures, .. } => {
            ui.label(t("vc.fixtures_color"));
            fixture_checklist(ui, app, fixtures, &[ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue]);
        }
        WidgetKind::CueList { chaser } => {
            ui.label(t("vc.chaser"));
            function_combo(ui, app, "cue_ch", chaser, Some(FunctionType::Chaser));
        }
        WidgetKind::Label => {}
        WidgetKind::Preset { fixtures, preset } => {
            ui.label(t("preset.value"));
            match preset {
                PresetKind::Level(v) => {
                    let mut pct = *v as f32 / 2.55;
                    if ui.add(egui::Slider::new(&mut pct, 0.0..=100.0).suffix(" %").fixed_decimals(0)).changed() {
                        *v = (pct * 2.55).round() as u8;
                    }
                }
                PresetKind::Color(c) => {
                    egui::color_picker::color_edit_button_srgb(ui, c);
                }
                PresetKind::Position(x, y) => {
                    ui.add(egui::Slider::new(x, 0.0..=1.0).text("Pan"));
                    ui.add(egui::Slider::new(y, 0.0..=1.0).text("Tilt"));
                }
                PresetKind::Palette { id, group } => {
                    let name = app.project.palette(*id).map(|p| p.name.clone()).unwrap_or_else(|| t("common.missing"));
                    egui::ComboBox::from_id_salt("pal_pick").width(200.0).selected_text(name).show_ui(ui, |ui| {
                        for pl in &app.project.palettes {
                            if ui.selectable_label(pl.id == *id, format!("{}  ·  {}", pl.name, t(pl.kind.key()))).clicked() {
                                *id = pl.id;
                                *group = pl.kind.group();
                            }
                        }
                    });
                    if app.project.palettes.is_empty() {
                        theme::note(ui, &t("pal.none_yet"));
                    }
                }
            }
            let is_palette = matches!(preset, PresetKind::Palette { .. });
            if is_palette {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(tf("preset.fixture_count", &[("n", effective_fixtures(app, fixtures, preset).len().to_string())]))
                        .color(theme::DIM()),
                );
            }
            ui.add_space(4.0);
            if !is_palette {
                ui.horizontal(|ui| {
                    ui.label(t("preset.fixtures"));
                    theme::hint(ui, &t("preset.fixtures_hint"));
                });
                let need = preset_need(preset);
                ui.horizontal(|ui| {
                    if ui.small_button(t("fx.all")).clicked() {
                        *fixtures = fixtures_for(app, need);
                    }
                    if ui.small_button(t("fx.none")).clicked() {
                        fixtures.clear();
                    }
                });
                fixture_checklist(ui, app, fixtures, need);
                if app.project.fixtures.iter().all(|f| !need.iter().any(|k| f.has(*k))) {
                    theme::note(ui, &t("preset.none_fitting"));
                }
                ui.add_space(4.0);
                if theme::tip(ui.button(t("preset.use_for_row")), &t("preset.use_for_row"), &t("preset.use_for_row_tip")).clicked() {
                    row_copy = Some((preset.group(), fixtures.clone()));
                }
            }
        }
    }
    if let Some((g, list)) = row_copy.take() {
        let page = app.vc.page;
        for o in app.project.console.pages[page].widgets.iter_mut() {
            if let WidgetKind::Preset { fixtures, preset } = &mut o.kind {
                if preset.group() == g {
                    *fixtures = list.clone();
                }
            }
        }
        app.touch();
    }
    ui.separator();
    ui.label(t("vc.hotkey"));
    ui.horizontal(|ui| {
        let capturing = app.capture_hotkey == Some(HotkeyTarget::Widget(id));
        let txt = if capturing { t("vc.press_key") } else { w.hotkey.as_ref().map(|h| h.label()).unwrap_or_else(|| t("common.none")) };
        if ui
            .add(egui::Button::new(RichText::new(txt).color(if capturing { theme::ACCENT() } else { theme::TEXT() })))
            .on_hover_text(t("vc.hotkey_hint"))
            .clicked()
        {
            app.capture_hotkey = Some(HotkeyTarget::Widget(id));
        }
        if w.hotkey.is_some() && ui.button("✖").clicked() {
            w.hotkey = None;
        }
    });
    ui.label(t("vc.external"));
    ui.horizontal(|ui| {
        let learning = app.learn == Some(id);
        let txt = if learning { t("vc.learning") } else { w.input.as_ref().map(|i| i.label()).unwrap_or_else(|| t("common.none")) };
        if ui
            .add(egui::Button::new(RichText::new(txt).color(if learning { theme::ACCENT() } else { theme::TEXT() })))
            .on_hover_text(t("vc.learn_hint"))
            .clicked()
        {
            app.learn = if learning { None } else { Some(id) };
        }
        if w.input.is_some() && ui.button("✖").clicked() {
            w.input = None;
        }
    });
    ui.separator();
    let mut delete = false;
    let mut dup = false;
    ui.horizontal(|ui| {
        if ui.button(t("vc.duplicate")).on_hover_text("Ctrl+D").clicked() {
            dup = true;
        }
        if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::RED))).on_hover_text(t("vc.delete_key")).clicked() {
            delete = true;
        }
    });
    if w != before && find(app, id).map(|cur| cur.hotkey == before.hotkey).unwrap_or(true) {
        if let Some(m) = find_mut(app, id) {
            *m = w.clone();
        }
        app.touch();
    }
    if dup {
        let nid = app.project.alloc_id();
        let mut c = w.clone();
        c.id = nid;
        c.x += 20.0;
        c.y += 20.0;
        c.hotkey = None;
        let page = app.vc.page;
        app.project.console.pages[page].widgets.push(c);
        app.vc.selected = Some(nid);
        app.touch();
    }
    if delete {
        for p in app.project.console.pages.iter_mut() {
            p.widgets.retain(|x| x.id != id);
        }
        app.vc.selected = None;
        app.touch();
    }
}
