use super::{console, App};
use crate::i18n::{self, logical};
use crate::model::{ButtonAction, ClockMode, FunctionBody, PresetKind, SliderMode, WidgetKind};
use crate::web::{Cmd, Server};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct State {
    pub server: Option<Server>,
    pub error: Option<String>,
    cfg: Option<(u16, String)>,
    last_publish: Option<Instant>,
    layout_key: Option<(u64, String, u8)>,
    layout_rev: u64,
    rev: u64,
}

const STRINGS: &[&str] = &[
    "web.console",
    "web.cues",
    "web.show",
    "web.master",
    "web.settings",
    "web.design",
    "web.layout",
    "web.layout_grid",
    "web.layout_original",
    "web.pin_title",
    "web.pin_text",
    "web.pin_wrong",
    "web.offline",
    "web.no_widgets",
    "web.no_cues",
    "web.no_shows",
    "web.fullscreen",
    "web.connected",
    "web.release",
    "web.global_cue",
    "cue.go",
    "cue.back",
    "cue.stop",
    "theme.light",
    "theme.dark",
    "theme.midnight",
    "master.blackout",
    "master.stop_all",
    "master.tap",
    "web.gm",
    "web.bpm",
    "show.play",
    "show.pause",
    "show.stop",
    "show.audio",
    "web.ok",
    "vc.off",
];

fn rgb(c: [u8; 3]) -> Value {
    json!([c[0], c[1], c[2]])
}

fn action_name(a: ButtonAction) -> &'static str {
    match a {
        ButtonAction::Toggle => "toggle",
        ButtonAction::Flash => "flash",
        ButtonAction::Blackout => "blackout",
        ButtonAction::StopAll => "stop_all",
        ButtonAction::TapTempo => "tap",
        ButtonAction::NextStep => "next",
        ButtonAction::PrevStep => "prev",
    }
}

fn chaser_steps(app: &App, chaser: Option<u32>) -> Vec<Value> {
    match chaser.and_then(|c| app.project.function(c)).map(|f| &f.body) {
        Some(FunctionBody::Chaser { steps, .. }) => steps
            .iter()
            .map(|s| {
                let name = if s.note.is_empty() { app.function_name(Some(s.function)) } else { s.note.clone() };
                json!({"name": name, "go": s.go, "fade": s.fade, "hold": s.hold})
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn build_layout(app: &App, rev: u64) -> String {
    let mut strings = Map::new();
    for k in STRINGS {
        strings.insert((*k).to_string(), Value::String(logical(k)));
    }
    let code = i18n::current_code();
    let mut pages = Vec::new();
    for pg in &app.project.console.pages {
        let mut ws = Vec::new();
        let (mut pw, mut ph) = (0.0f32, 0.0f32);
        for w in &pg.widgets {
            pw = pw.max(w.x + w.w);
            ph = ph.max(w.y + w.h);
            let mut o = json!({
                "id": w.id, "cap": w.caption, "x": w.x, "y": w.y, "w": w.w, "h": w.h,
                "color": w.color.map(rgb),
            });
            let m = o.as_object_mut().expect("object");
            match &w.kind {
                WidgetKind::Button { action, .. } => {
                    m.insert("kind".into(), json!("button"));
                    m.insert("action".into(), json!(action_name(*action)));
                }
                WidgetKind::Slider { mode, .. } => {
                    m.insert("kind".into(), json!("slider"));
                    let mname = match mode {
                        SliderMode::Level { .. } => "level",
                        SliderMode::Playback { .. } => "playback",
                        SliderMode::GrandMaster => "gm",
                        SliderMode::Bpm => "bpm",
                        SliderMode::EffectSpeed { .. } => "speed",
                    };
                    m.insert("mode".into(), json!(mname));
                }
                WidgetKind::XyPad { .. } => {
                    m.insert("kind".into(), json!("xy"));
                }
                WidgetKind::ColorPicker { .. } => {
                    m.insert("kind".into(), json!("colors"));
                    m.insert("palette".into(), Value::Array(console::PALETTE.iter().map(|c| rgb(*c)).collect()));
                }
                WidgetKind::CueList { chaser } => {
                    m.insert("kind".into(), json!("cue"));
                    m.insert("steps".into(), Value::Array(chaser_steps(app, *chaser)));
                }
                WidgetKind::Label => {
                    m.insert("kind".into(), json!("label"));
                }
                WidgetKind::Preset { preset, .. } => {
                    m.insert("kind".into(), json!("preset"));
                    let sw = match preset {
                        PresetKind::Color(c) => Some(*c),
                        PresetKind::Palette { id, .. } => app.project.palette_swatch(*id),
                        _ => None,
                    };
                    m.insert("swatch".into(), sw.map(rgb).unwrap_or(Value::Null));
                }
                WidgetKind::SpeedDial => {
                    m.insert("kind".into(), json!("speed"));
                }
                WidgetKind::Clock { mode, .. } => {
                    m.insert("kind".into(), json!("clock"));
                    m.insert("time".into(), json!(*mode == ClockMode::Time));
                }
                WidgetKind::Frame { .. } => {
                    m.insert("kind".into(), json!("frame"));
                }
            }
            ws.push(o);
        }
        pages.push(json!({"name": pg.name, "w": pw, "h": ph, "widgets": ws}));
    }
    let shows: Vec<Value> =
        app.project.shows.iter().map(|s| json!({"id": s.id, "name": s.name, "len": s.length, "audio": s.audio.is_some()})).collect();
    json!({
        "rev": rev,
        "project": app.project.name,
        "lang": code,
        "dir": if crate::rtl::is_rtl(&code) { "rtl" } else { "ltr" },
        "version": env!("CARGO_PKG_VERSION"),
        "theme": app.settings.theme.index(),
        "strings": strings,
        "pages": pages,
        "shows": shows,
    })
    .to_string()
}

fn build_state(app: &App, rev: u64, layout_rev: u64) -> String {
    let running: HashSet<u32> = app.engine.with(|s| s.running().into_iter().filter(|r| !r.releasing).map(|r| r.fid).collect());
    let (bpm, gm, blackout, show) = app.engine.with(|s| {
        let show = s.show.as_ref().map(|st| (st.id, st.playing, s.show_position(st.id).unwrap_or(0.0)));
        (s.bpm, s.grand_master, s.blackout, show)
    });
    let mut w = Map::new();
    for pg in &app.project.console.pages {
        for wd in &pg.widgets {
            let mut o = Map::new();
            if console::widget_active(app, wd, &running, blackout) {
                o.insert("on".into(), json!(true));
            }
            match &wd.kind {
                WidgetKind::Slider { value, mode } => {
                    let v = match mode {
                        SliderMode::GrandMaster => gm,
                        _ => *value as f32 / 255.0,
                    };
                    o.insert("v".into(), json!((v * 1000.0).round() / 1000.0));
                }
                WidgetKind::XyPad { x, y, .. } => {
                    o.insert("x".into(), json!(x));
                    o.insert("y".into(), json!(y));
                }
                WidgetKind::ColorPicker { color, .. } => {
                    o.insert("c".into(), rgb(*color));
                }
                WidgetKind::CueList { chaser: Some(c) } => {
                    if let Some((cur, prog, wait)) = app.engine.with(|s| s.cue_state(*c)) {
                        o.insert("cur".into(), json!(cur));
                        o.insert("prog".into(), json!((prog * 100.0).round() / 100.0));
                        o.insert("wait".into(), json!(wait));
                    }
                }
                WidgetKind::Clock { mode, seconds } => {
                    let (txt, alarm, run) = console::clock_text(app, wd.id, *mode, *seconds);
                    o.insert("txt".into(), json!(txt));
                    if alarm {
                        o.insert("alarm".into(), json!(true));
                    }
                    if run {
                        o.insert("run".into(), json!(true));
                    }
                }
                _ => {}
            }
            if !o.is_empty() {
                w.insert(wd.id.to_string(), Value::Object(o));
            }
        }
    }
    let show_v = show
        .and_then(|(id, playing, pos)| {
            let s = app.project.shows.iter().find(|s| s.id == id)?;
            Some(json!({"id": id, "name": s.name, "playing": playing, "pos": (pos * 100.0).round() / 100.0, "len": s.length}))
        })
        .unwrap_or(Value::Null);
    json!({
        "rev": rev,
        "layout": layout_rev,
        "bpm": (bpm * 10.0).round() / 10.0,
        "gm": (gm * 1000.0).round() / 1000.0,
        "blackout": blackout,
        "w": w,
        "show": show_v,
    })
    .to_string()
}

fn widget(app: &App, id: u32) -> Option<crate::model::Widget> {
    app.project.console.pages.iter().flat_map(|p| p.widgets.iter()).find(|w| w.id == id).cloned()
}

fn apply(app: &mut App, cmd: Cmd) {
    match cmd {
        Cmd::Press { id, down } => {
            let Some(w) = widget(app, id) else { return };
            match w.kind {
                WidgetKind::Button { .. } => console::trigger(app, id, down, None),
                WidgetKind::Clock { mode, .. } if down && mode != ClockMode::Time => console::clock_toggle(app, id),
                WidgetKind::SpeedDial if down => app.engine.with(|s| s.tap()),
                WidgetKind::Preset { .. } | WidgetKind::ColorPicker { .. } if down => console::trigger(app, id, true, None),
                _ => {}
            }
        }
        Cmd::Slider { id, v } => {
            if matches!(widget(app, id).map(|w| w.kind), Some(WidgetKind::Slider { .. })) {
                console::apply_slider(app, id, (v.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        Cmd::Xy { id, x, y } => console::web_xy(app, id, x, y),
        Cmd::XyRelease { id } => console::web_xy_release(app, id),
        Cmd::Color { id, c } => console::web_color(app, id, c),
        Cmd::CueGoto { id, step } => {
            if let Some(WidgetKind::CueList { chaser: Some(c) }) = widget(app, id).map(|w| w.kind) {
                console::start_function(app, c);
                app.engine.with(|s| s.goto_step(c, step));
            }
        }
        Cmd::CueGo { id } | Cmd::CueBack { id } | Cmd::CueStop { id } => {
            let delta = match cmd {
                Cmd::CueGo { .. } => 1,
                Cmd::CueBack { .. } => -1,
                _ => 0,
            };
            let chaser = match widget(app, id).map(|w| w.kind) {
                Some(WidgetKind::CueList { chaser }) => chaser,
                _ => None,
            };
            match (chaser, delta) {
                (Some(c), 0) => app.engine.with(|s| s.stop(c)),
                (Some(c), d) => {
                    if d > 0 {
                        console::start_function(app, c);
                    }
                    app.engine.with(|s| s.step(c, d));
                }
                (None, 0) => {}
                (None, d) => app.engine.with(|s| s.cue_go(d)),
            }
        }
        Cmd::Global { action } => match action.as_str() {
            "blackout" => app.engine.with(|s| s.blackout = !s.blackout),
            "stop_all" => {
                app.engine.with(|s| s.stop_all());
                console::release_all_presets(app);
            }
            "tap" => app.engine.with(|s| s.tap()),
            "go" => app.engine.with(|s| s.cue_go(1)),
            "back" => app.engine.with(|s| s.cue_go(-1)),
            "release" => {
                console::release_all_presets(app);
                app.engine.with(|s| s.clear_programmer(None));
            }
            _ => {}
        },
        Cmd::Gm { v } => app.engine.with(|s| s.grand_master = v.clamp(0.0, 1.0)),
        Cmd::Bpm { v } => app.engine.with(|s| s.bpm = v.clamp(30.0, 300.0)),
        Cmd::Show { action, id, pos } => {
            let cur = app.engine.with(|s| s.show.as_ref().map(|x| x.id));
            let id = id.or(cur).or_else(|| app.project.shows.first().map(|s| s.id));
            let Some(id) = id else { return };
            if !app.project.shows.iter().any(|s| s.id == id) {
                return;
            }
            match action.as_str() {
                "play" => {
                    let p = pos.unwrap_or_else(|| app.engine.with(|s| s.show_position(id).unwrap_or(0.0)));
                    let len = app.project.shows.iter().find(|s| s.id == id).map(|s| s.length).unwrap_or(0.0);
                    let p = if p >= len { 0.0 } else { p };
                    app.engine.with(|s| s.show_play(id, p));
                }
                "pause" => app.engine.with(|s| s.show_pause()),
                "stop" => app.engine.with(|s| s.show_stop()),
                "seek" => {
                    let p = pos.unwrap_or(0.0);
                    let playing = app.engine.with(|s| s.show_playing()) == Some(id);
                    app.engine.with(|s| if playing { s.show_play(id, p) } else { s.show_seek(id, p) });
                }
                _ => {}
            }
        }
    }
}

pub fn tick(app: &mut App, ctx: &egui::Context) {
    let want = app.settings.web_enabled.then(|| (app.settings.web_port, app.settings.web_pin.trim().to_string()));
    if want != app.remote.cfg {
        app.remote.server = None;
        app.remote.error = None;
        app.remote.cfg = want.clone();
        app.remote.layout_key = None;
        if let Some((port, pin)) = want {
            let c = ctx.clone();
            match Server::start(port, pin, move || c.request_repaint()) {
                Ok(s) => {
                    crate::diag::info(crate::diag::Category::Network, format!("web remote on port {port}"));
                    app.remote.server = Some(s);
                }
                Err(e) => app.remote.error = Some(e),
            }
        }
    }
    let Some(server) = app.remote.server.as_ref() else { return };
    let cmds: Vec<Cmd> = server.rx.try_iter().take(500).collect();
    for c in cmds {
        apply(app, c);
    }
    let due = app.remote.last_publish.map(|t| t.elapsed() >= Duration::from_millis(60)).unwrap_or(true);
    if !due {
        return;
    }
    app.remote.last_publish = Some(Instant::now());
    let key = (app.rev, i18n::current_code(), app.settings.theme.index());
    if app.remote.layout_key.as_ref() != Some(&key) {
        app.remote.layout_rev += 1;
        app.remote.layout_key = Some(key);
        let layout = build_layout(app, app.remote.layout_rev);
        let code = i18n::current_code();
        let ping = json!({
            "lang": code,
            "dir": if crate::rtl::is_rtl(&code) { "rtl" } else { "ltr" },
            "theme": app.settings.theme.index(),
            "strings": {
                "web.pin_title": logical("web.pin_title"),
                "web.pin_text": logical("web.pin_text"),
                "web.pin_wrong": logical("web.pin_wrong"),
                "web.ok": logical("web.ok"),
                "web.offline": logical("web.offline"),
            }
        })
        .to_string();
        if let Some(s) = app.remote.server.as_ref() {
            if let Ok(mut p) = s.published.lock() {
                p.layout = layout;
                p.layout_rev = app.remote.layout_rev;
                p.ping = ping;
            }
        }
    }
    app.remote.rev += 1;
    let state = build_state(app, app.remote.rev, app.remote.layout_rev);
    if let Some(s) = app.remote.server.as_ref() {
        if let Ok(mut p) = s.published.lock() {
            p.state = state;
        }
    }
}
