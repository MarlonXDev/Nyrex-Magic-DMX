use super::render3d::{Beam, Body, Frame, Light, Renderer, MAX_LIGHTS};
use super::{theme, App};
use crate::fixtures::ChannelKind;
use crate::i18n::{t, tf};
use crate::model::*;
use crate::scene3d::MeshData;
use eframe::egui_glow;
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Vec2};
use glam::{Mat4, Vec3, Vec4};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Copy)]
struct Cam {
    target: Vec3,
    yaw: f32,
    pitch: f32,
    dist: f32,
}

impl Cam {
    fn eye(&self) -> Vec3 {
        self.target + Vec3::new(self.pitch.cos() * self.yaw.sin(), self.pitch.sin(), self.pitch.cos() * self.yaw.cos()) * self.dist
    }
}

pub struct State {
    pub window: bool,
    pub window_focused: bool,
    renderer: Arc<Mutex<Renderer>>,
    job: Option<(String, Receiver<Result<Arc<MeshData>, String>>)>,
    loaded: Option<String>,
    info: Option<(usize, Vec3, Vec3)>,
    error: Option<String>,
    pub selected: Option<u32>,
    cam: Option<Cam>,
    cam_win: Option<Cam>,
    fps: (Option<Instant>, u32, f32),
    window_full: bool,
    mesh: Option<Arc<MeshData>>,
    pw_needed: bool,
    pw_input: String,
    pw_remember: bool,
    pw_try: Option<String>,
    export: Option<ExportForm>,
    test: std::collections::HashSet<u32>,
}

#[derive(Clone, Default)]
struct ExportForm {
    name: String,
    author: String,
    use_pw: bool,
    pw: String,
    pw2: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            window: false,
            window_focused: false,
            renderer: Arc::new(Mutex::new(Renderer::default())),
            job: None,
            loaded: None,
            info: None,
            error: None,
            selected: None,
            cam: None,
            cam_win: None,
            fps: (None, 0, 0.0),
            window_full: false,
            mesh: None,
            pw_needed: false,
            pw_input: String::new(),
            pw_remember: true,
            pw_try: None,
            export: None,
            test: Default::default(),
        }
    }
}

fn read(out: &[[u8; 512]], f: &Fixture, k: ChannelKind) -> Option<f32> {
    let i = f.find(k)?;
    let a = f.address as usize - 1 + i;
    out.get(f.universe)?.get(a).map(|v| *v as f32 / 255.0)
}

fn read16(out: &[[u8; 512]], f: &Fixture, k: ChannelKind, fine: ChannelKind) -> Option<f32> {
    let c = read(out, f, k)?;
    let fv = read(out, f, fine).unwrap_or(0.0);
    Some(((c * 255.0).round() * 256.0 + (fv * 255.0).round()) / 65535.0)
}

fn is_mover(f: &Fixture) -> bool {
    f.has(ChannelKind::Pan) || f.has(ChannelKind::Tilt)
}

fn default_place(app: &App, f: &Fixture) -> StageFixture {
    let mover = is_mover(f);
    let same: Vec<u32> = app.project.fixtures.iter().filter(|x| is_mover(x) == mover).map(|x| x.id).collect();
    let n = same.len().max(1) as f32;
    let i = same.iter().position(|x| *x == f.id).unwrap_or(0) as f32;
    let spacing = if mover { 1.6 } else { 1.1 };
    let x = (i - (n - 1.0) / 2.0) * spacing;
    if mover {
        StageFixture { beam: 12.0, hanging: true, ..StageFixture::at(f.id, [x, 6.0, -2.0]) }
    } else {
        StageFixture { rot: [0.0, -30.0, 0.0], beam: 28.0, hanging: true, ..StageFixture::at(f.id, [x, 5.0, 1.0]) }
    }
}

fn placement(app: &App, f: &Fixture) -> StageFixture {
    app.project.stage.fixtures.iter().find(|s| s.fixture == f.id).cloned().unwrap_or_else(|| default_place(app, f))
}

struct Lamp {
    id: u32,
    pos: Vec3,
    head: Vec3,
    dir: Vec3,
    color: Vec3,
    angle: f32,
    rot: Mat4,
    mover: bool,
}

fn lamps(app: &App, out: &[[u8; 512]]) -> Vec<Lamp> {
    let mut v = Vec::with_capacity(app.project.fixtures.len());
    for f in &app.project.fixtures {
        let main = placement(app, f);
        let mover = is_mover(f);
        let pan = read16(out, f, ChannelKind::Pan, ChannelKind::PanFine).unwrap_or(0.5);
        let tilt = read16(out, f, ChannelKind::Tilt, ChannelKind::TiltFine).unwrap_or(0.5);
        let rgb = [ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue].map(|k| read(out, f, k));
        let cmy = [ChannelKind::Cyan, ChannelKind::Magenta, ChannelKind::Yellow].map(|k| read(out, f, k));
        let mut color = if rgb.iter().any(|x| x.is_some()) {
            Vec3::new(rgb[0].unwrap_or(0.0), rgb[1].unwrap_or(0.0), rgb[2].unwrap_or(0.0))
        } else if cmy.iter().any(|x| x.is_some()) {
            Vec3::new(1.0 - cmy[0].unwrap_or(0.0), 1.0 - cmy[1].unwrap_or(0.0), 1.0 - cmy[2].unwrap_or(0.0))
        } else {
            Vec3::ONE
        };
        if rgb.iter().any(|x| x.is_some()) {
            color += Vec3::splat(read(out, f, ChannelKind::White).unwrap_or(0.0));
            color += Vec3::new(1.0, 0.6, 0.0) * read(out, f, ChannelKind::Amber).unwrap_or(0.0);
            color += Vec3::new(0.35, 0.0, 0.8) * read(out, f, ChannelKind::Uv).unwrap_or(0.0);
            color += Vec3::new(0.7, 1.0, 0.0) * read(out, f, ChannelKind::Lime).unwrap_or(0.0);
        }
        let dim = read(out, f, ChannelKind::Dimmer).unwrap_or(if rgb.iter().any(|x| x.is_some()) { 1.0 } else { 0.0 });
        let color = (color * dim).min(Vec3::splat(2.0));
        let copies: Vec<StageFixture> = main.copies.iter().map(|c| main.copy_at(c)).collect();
        for s in std::iter::once(&main).chain(&copies) {
            let rot = s.turn();
            let pos = Vec3::from(s.pos);
            let dir = if mover { s.beam_dir(pan, tilt) } else { rot.transform_vector3(Vec3::Y) };
            v.push(Lamp {
                id: f.id,
                pos,
                head: pos + rot.transform_vector3(Vec3::Y * if mover { 0.28 } else { 0.12 }),
                dir: dir.normalize_or(Vec3::NEG_Y),
                color,
                angle: s.beam.clamp(1.0, 80.0),
                rot,
                mover,
            });
        }
    }
    v
}

fn model_matrix(m: &StageModel) -> Mat4 {
    Mat4::from_translation(Vec3::from(m.offset))
        * Mat4::from_rotation_y(m.rotation.to_radians())
        * Mat4::from_scale(Vec3::splat(m.scale.max(0.0001)))
}

fn default_cam(app: &App) -> Cam {
    if let Some(c) = app.project.stage.camera {
        return Cam { target: Vec3::from(c.target), yaw: c.yaw, pitch: c.pitch, dist: c.dist };
    }
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    if let (Some((_, a, b)), Some(m)) = (app.stage_ui.info, &app.project.stage.model) {
        let mm = model_matrix(m);
        for c in 0..8 {
            let p = Vec3::new(if c & 1 == 0 { a.x } else { b.x }, if c & 2 == 0 { a.y } else { b.y }, if c & 4 == 0 { a.z } else { b.z });
            let w = mm.transform_point3(p);
            lo = lo.min(w);
            hi = hi.max(w);
        }
    }
    for f in &app.project.fixtures {
        let p = Vec3::from(placement(app, f).pos);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    if lo.x <= hi.x {
        lo = lo.min(Vec3::new(lo.x, 0.0, lo.z));
        let size = (hi - lo).max_element().max(4.0);
        return Cam { target: (lo + hi) * 0.5, yaw: 0.35, pitch: 0.3, dist: size * 1.35 };
    }
    Cam { target: Vec3::new(0.0, 2.5, -1.0), yaw: 0.25, pitch: 0.18, dist: 17.0 }
}

fn poll_model(app: &mut App) {
    if let Some((path, rx)) = &app.stage_ui.job {
        match rx.try_recv() {
            Ok(Ok(mesh)) => {
                if let Some(pw) = app.stage_ui.pw_try.take() {
                    if app.stage_ui.pw_remember {
                        app.settings.stage_passwords.insert(path.clone(), pw);
                        app.settings.save();
                    }
                }
                app.stage_ui.pw_needed = false;
                app.stage_ui.pw_input.clear();
                app.stage_ui.mesh = Some(mesh.clone());
                let b = mesh.bounds().unwrap_or((Vec3::ZERO, Vec3::ZERO));
                app.stage_ui.info = Some((mesh.triangles(), b.0, b.1));
                app.stage_ui.loaded = Some(path.clone());
                app.stage_ui.error = None;
                if let Ok(mut r) = app.stage_ui.renderer.lock() {
                    r.set_mesh(Some(mesh));
                }
                app.stage_ui.job = None;
                app.stage_ui.cam = None;
                app.stage_ui.cam_win = None;
            }
            Ok(Err(e)) => {
                if e == crate::scene3d::NEED_PASSWORD || e == crate::scene3d::WRONG_PASSWORD {
                    app.stage_ui.pw_needed = true;
                    app.settings.stage_passwords.remove(path);
                    app.stage_ui.error = (e == crate::scene3d::WRONG_PASSWORD).then(|| t("stage.pw_wrong"));
                    if e == crate::scene3d::WRONG_PASSWORD {
                        app.stage_ui.pw_input.clear();
                    }
                    app.stage_ui.pw_try = None;
                    app.stage_ui.loaded = Some(path.clone());
                    app.stage_ui.job = None;
                    if let Ok(mut r) = app.stage_ui.renderer.lock() {
                        r.set_mesh(None);
                    }
                    app.stage_ui.mesh = None;
                    app.stage_ui.info = None;
                    return;
                }
                crate::diag::warn(crate::diag::Category::App, format!("3D model could not be loaded: {e}"));
                app.stage_ui.error = Some(e);
                app.stage_ui.loaded = Some(path.clone());
                app.stage_ui.job = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(_) => app.stage_ui.job = None,
        }
        return;
    }
    let want = app.project.stage.model.as_ref().map(|m| m.path.clone());
    if want == app.stage_ui.loaded {
        return;
    }
    match want {
        Some(path) => {
            let (tx, rx) = std::sync::mpsc::channel();
            let p = path.clone();
            let pw = app.stage_ui.pw_try.clone().or_else(|| app.settings.stage_passwords.get(&path).cloned());
            let _ = std::thread::Builder::new().name("model-loader".into()).spawn(move || {
                let r = crate::crash::guard(|| crate::scene3d::load_with(std::path::Path::new(&p), pw.as_deref()).map(Arc::new))
                    .unwrap_or_else(|| Err("the file could not be read".into()));
                let _ = tx.send(r);
            });
            app.stage_ui.job = Some((path, rx));
        }
        None => {
            if let Ok(mut r) = app.stage_ui.renderer.lock() {
                r.set_mesh(None);
            }
            app.stage_ui.loaded = None;
            app.stage_ui.info = None;
            app.stage_ui.error = None;
            app.stage_ui.mesh = None;
            app.stage_ui.pw_needed = false;
        }
    }
}

fn store_mut(app: &mut App, id: u32) -> Option<&mut StageFixture> {
    if !app.project.stage.fixtures.iter().any(|s| s.fixture == id) {
        let f = app.project.fixture(id)?.clone();
        let d = default_place(app, &f);
        app.project.stage.fixtures.push(d);
    }
    app.project.stage.fixtures.iter_mut().find(|s| s.fixture == id)
}

fn matrices(cam: &Cam, rect: Rect) -> (Mat4, Vec3) {
    let aspect = (rect.width() / rect.height().max(1.0)).max(0.1);
    let eye = cam.eye();
    let near = (cam.dist * 0.002).clamp(0.02, 1.0);
    let proj = Mat4::perspective_rh_gl(50f32.to_radians(), aspect, near, (cam.dist * 40.0).max(400.0));
    let view = Mat4::look_at_rh(eye, cam.target, Vec3::Y);
    (proj * view, eye)
}

fn project(vp: &Mat4, rect: Rect, p: Vec3) -> Option<Pos2> {
    let c = *vp * Vec4::new(p.x, p.y, p.z, 1.0);
    if c.w <= 0.01 {
        return None;
    }
    let n = c / c.w;
    Some(Pos2::new(rect.left() + (n.x * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - n.y * 0.5) * rect.height()))
}

fn ray(vp: &Mat4, rect: Rect, q: Pos2) -> (Vec3, Vec3) {
    let inv = vp.inverse();
    let nx = (q.x - rect.left()) / rect.width() * 2.0 - 1.0;
    let ny = 1.0 - (q.y - rect.top()) / rect.height() * 2.0;
    let a = inv * Vec4::new(nx, ny, -1.0, 1.0);
    let b = inv * Vec4::new(nx, ny, 1.0, 1.0);
    let a = a.truncate() / a.w;
    let b = b.truncate() / b.w;
    (a, (b - a).normalize_or(Vec3::NEG_Z))
}

pub fn view(app: &mut App, ui: &mut egui::Ui, own_window: bool) {
    poll_model(app);
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    let resp = ui.interact(rect, ui.id().with("stage_view"), Sense::click_and_drag());
    let mut cam = if own_window { app.stage_ui.cam_win } else { app.stage_ui.cam }.unwrap_or_else(|| default_cam(app));
    let (vp, eye) = matrices(&cam, rect);
    let out: Vec<[u8; 512]> = app.engine.with(|e| e.output.clone());
    let lamps = lamps(app, &out);

    let (shift, alt) = ui.input(|i| (i.modifiers.shift, i.modifiers.alt));
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let pick = |q: Pos2| -> Option<u32> {
        let mut best = None;
        let mut bd = 18.0f32;
        for l in &lamps {
            if let Some(s) = project(&vp, rect, l.pos) {
                let d = s.distance(q);
                if d < bd {
                    bd = d;
                    best = Some(l.id);
                }
            }
        }
        best
    };
    if resp.clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            app.stage_ui.selected = pick(q);
        }
    }
    if resp.double_clicked() {
        if let Some(id) = resp.interact_pointer_pos().and_then(pick) {
            if let Some(l) = lamps.iter().find(|l| l.id == id) {
                cam.target = l.pos;
                cam.dist = cam.dist.min(8.0);
            }
        }
    }
    if resp.dragged_by(egui::PointerButton::Primary) {
        let d = resp.drag_delta();
        let sel = app.stage_ui.selected;
        if let (true, Some(id), Some(q)) = (shift || alt, sel, resp.interact_pointer_pos()) {
            if let Some(cur) = lamps.iter().find(|l| l.id == id).map(|l| l.pos) {
                let new_pos = if alt {
                    Some(cur + Vec3::Y * (-d.y * cam.dist * 0.0016))
                } else {
                    let (o, dir) = ray(&vp, rect, q);
                    if dir.y.abs() > 1e-4 {
                        let tt = (cur.y - o.y) / dir.y;
                        (tt > 0.0).then(|| o + dir * tt)
                    } else {
                        None
                    }
                };
                if let Some(np) = new_pos {
                    if let Some(s) = store_mut(app, id) {
                        s.pos = [(np.x * 20.0).round() / 20.0, (np.y * 20.0).round() / 20.0, (np.z * 20.0).round() / 20.0];
                    }
                    app.touch();
                }
            }
        } else {
            cam.yaw -= d.x * 0.008;
            cam.pitch = (cam.pitch + d.y * 0.008).clamp(-1.45, 1.52);
        }
    }
    if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
        let d = resp.drag_delta();
        let fwd = (cam.target - eye).normalize_or(Vec3::NEG_Z);
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(fwd);
        cam.target += (-right * d.x + up * d.y) * cam.dist * 0.0016;
    }
    if resp.hovered() {
        let s = ui.input(|i| i.smooth_scroll_delta.y);
        if s != 0.0 {
            cam.dist = (cam.dist * (-s * 0.0018).exp()).clamp(0.4, 2000.0);
        }
    }
    if own_window {
        app.stage_ui.cam_win = Some(cam);
    } else {
        app.stage_ui.cam = Some(cam);
    }
    let (vp, eye) = matrices(&cam, rect);

    let stage = &app.project.stage;
    let mut frame = Frame {
        view_proj: vp,
        cam: eye,
        model: stage.model.as_ref().map(model_matrix).unwrap_or(Mat4::IDENTITY),
        brightness: stage.model.as_ref().map(|m| m.brightness).unwrap_or(1.0),
        floor: stage.floor,
        haze: stage.haze,
        ..Default::default()
    };
    let mut lit: Vec<&Lamp> = lamps.iter().filter(|l| l.color.max_element() > 0.01).collect();
    lit.sort_by(|a, b| b.color.length_squared().total_cmp(&a.color.length_squared()));
    for l in lit.iter().take(MAX_LIGHTS) {
        frame.lights.push(Light { pos: l.head, dir: l.dir, color: l.color, cos: (l.angle.to_radians() * 0.5 * 1.1).cos() });
    }
    if stage.beams {
        for l in lit.iter().take(512) {
            let mut len = 30.0f32;
            if stage.floor && l.dir.y < -0.01 && l.head.y > 0.0 {
                len = len.min(l.head.y / -l.dir.y);
            }
            frame.beams.push(Beam { pos: l.head, dir: l.dir, color: l.color, angle: l.angle, length: len.max(0.05) });
        }
    }
    for l in &lamps {
        let sel = app.stage_ui.selected == Some(l.id);
        let body_tint = if sel { Vec3::new(1.0, 0.55, 0.15) } else { Vec3::splat(0.22) };
        if l.mover {
            frame.bodies.push(Body {
                m: Mat4::from_translation(l.pos) * l.rot * Mat4::from_scale(Vec3::new(0.42, 0.14, 0.42)),
                tint: body_tint,
                unlit: false,
            });
        }
        let arc = Mat4::from_quat(glam::Quat::from_rotation_arc(Vec3::Z, l.dir));
        frame.bodies.push(Body {
            m: Mat4::from_translation(l.head) * arc * Mat4::from_scale(Vec3::new(0.26, 0.26, 0.34)),
            tint: body_tint * 1.2,
            unlit: false,
        });
        let lens = if l.color.max_element() > 0.01 { l.color.min(Vec3::ONE) } else { Vec3::splat(0.07) };
        frame.bodies.push(Body {
            m: Mat4::from_translation(l.head + l.dir * 0.175) * arc * Mat4::from_scale(Vec3::new(0.2, 0.2, 0.012)),
            tint: lens,
            unlit: true,
        });
    }
    let renderer = app.stage_ui.renderer.clone();
    let frame = Arc::new(frame);
    let cb = egui_glow::CallbackFn::new(move |_info, painter| {
        let gl = painter.gl();
        let sv = egui_glow::ShaderVersion::get(gl);
        if let Ok(mut r) = renderer.lock() {
            if !sv.is_new_shader_interface() {
                if r.error.is_none() {
                    r.error = Some("OpenGL 3 is needed for the 3D view".into());
                }
                return;
            }
            let mut header = sv.version_declaration().to_string();
            if sv.is_embedded() {
                header.push_str("\nprecision highp float;\n");
            }
            r.paint(gl, &header, &frame);
        }
    });
    ui.painter().add(egui::PaintCallback { rect, callback: Arc::new(cb) });

    let p = ui.painter_at(rect);
    if app.project.stage.names {
        for l in &lamps {
            if Some(l.id) == app.stage_ui.selected {
                continue;
            }
            if let Some(sp) = project(&vp, rect, l.pos) {
                let name = app.project.fixture(l.id).map(|f| f.name.clone()).unwrap_or_default();
                p.text(sp + Vec2::new(0.0, -14.0), Align2::CENTER_BOTTOM, name, FontId::proportional(10.5), Color32::from_white_alpha(170));
            }
        }
    }
    if let Some(id) = app.stage_ui.selected {
        if let Some(l) = lamps.iter().find(|l| l.id == id) {
            for (axis, col, lbl) in [
                (Vec3::X, Color32::from_rgb(230, 80, 80), "X"),
                (Vec3::Y, Color32::from_rgb(90, 210, 110), "Y"),
                (Vec3::Z, Color32::from_rgb(90, 140, 250), "Z"),
            ] {
                if let (Some(a), Some(b)) = (project(&vp, rect, l.pos), project(&vp, rect, l.pos + axis)) {
                    p.line_segment([a, b], egui::Stroke::new(2.0_f32, col));
                    p.text(b, Align2::CENTER_CENTER, lbl, FontId::proportional(10.0), col);
                }
            }
        }
    }
    {
        let c = rect.right_bottom() - Vec2::new(40.0, 40.0);
        let view_rot = Mat4::look_at_rh(eye, cam.target, Vec3::Y);
        for (axis, col, lbl) in [
            (Vec3::X, Color32::from_rgb(230, 80, 80), "X"),
            (Vec3::Y, Color32::from_rgb(90, 210, 110), "Y"),
            (Vec3::Z, Color32::from_rgb(90, 140, 250), "Z"),
        ] {
            let d = view_rot.transform_vector3(axis);
            let e = c + Vec2::new(d.x, -d.y) * 22.0;
            p.line_segment([c, e], egui::Stroke::new(2.0_f32, col));
            p.text(e + Vec2::new(d.x, -d.y) * 7.0, Align2::CENTER_CENTER, lbl, FontId::proportional(10.0), col);
        }
    }
    if app.project.stage.model.is_none() && !own_window {
        let card =
            Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 64.0), Vec2::new(520.0_f32.min(rect.width() - 20.0), 40.0));
        p.rect_filled(card, theme::R, Color32::from_black_alpha(170));
        p.text(
            card.center(),
            Align2::CENTER_CENTER,
            if app.ses.is_guest() { t("ses.stage_on_host") } else { t("stage.empty_hint") },
            FontId::proportional(12.0),
            Color32::from_white_alpha(210),
        );
    }
    if resp.hovered() || resp.has_focus() {
        if let Some(id) = app.stage_ui.selected {
            let fast = ui.input(|i| i.modifiers.shift);
            let step = if fast { 0.5 } else { 0.1 };
            let mut d = Vec3::ZERO;
            ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowLeft) {
                    d.x -= step;
                }
                if i.key_pressed(egui::Key::ArrowRight) {
                    d.x += step;
                }
                if i.key_pressed(egui::Key::ArrowUp) {
                    d.z -= step;
                }
                if i.key_pressed(egui::Key::ArrowDown) {
                    d.z += step;
                }
                if i.key_pressed(egui::Key::PageUp) {
                    d.y += step;
                }
                if i.key_pressed(egui::Key::PageDown) {
                    d.y -= step;
                }
            });
            if d != Vec3::ZERO {
                if let Some(s) = store_mut(app, id) {
                    for k in 0..3 {
                        s.pos[k] = ((s.pos[k] + d[k]) * 100.0).round() / 100.0;
                    }
                }
                app.touch();
            }
        }
    }
    if let Some(id) = app.stage_ui.selected {
        if let Some(l) = lamps.iter().find(|l| l.id == id) {
            if let Some(s) = project(&vp, rect, l.pos) {
                let name = app.project.fixture(id).map(|f| f.name.clone()).unwrap_or_default();
                p.circle_stroke(s, 12.0, egui::Stroke::new(1.5_f32, theme::ACCENT()));
                p.text(s + Vec2::new(16.0, -10.0), Align2::LEFT_BOTTOM, name, FontId::proportional(12.0), Color32::WHITE);
            }
        }
    }
    if let Some(q) = pointer.filter(|q| rect.contains(*q)) {
        if let Some(id) = pick(q) {
            if Some(id) != app.stage_ui.selected {
                if let Some(s) = lamps.iter().find(|l| l.id == id).and_then(|l| project(&vp, rect, l.pos)) {
                    let name = app.project.fixture(id).map(|f| f.name.clone()).unwrap_or_default();
                    p.text(
                        s + Vec2::new(14.0, -8.0),
                        Align2::LEFT_BOTTOM,
                        name,
                        FontId::proportional(11.5),
                        Color32::from_white_alpha(200),
                    );
                }
            }
        }
    }
    let err = app.stage_ui.renderer.lock().ok().and_then(|r| r.error.clone());
    if let Some(e) = err {
        p.text(rect.center(), Align2::CENTER_CENTER, format!("{}\n{e}", t("stage.gl_error")), FontId::proportional(13.0), theme::YELLOW);
    }
    if app.stage_ui.job.is_some() {
        p.text(rect.center(), Align2::CENTER_CENTER, t("stage.loading"), FontId::proportional(16.0), Color32::WHITE);
    }
    let now = Instant::now();
    let (start, n, fps) = app.stage_ui.fps;
    let n = if own_window && app.tab == super::Tab::Stage { n.saturating_sub(1) } else { n };
    let start = start.unwrap_or(now);
    if now.duration_since(start).as_secs_f32() >= 1.0 {
        app.stage_ui.fps = (Some(now), 0, (n + 1) as f32 / now.duration_since(start).as_secs_f32());
    } else {
        app.stage_ui.fps = (Some(start), n + 1, fps);
    }
    p.text(
        rect.right_top() + Vec2::new(-10.0, 8.0),
        Align2::RIGHT_TOP,
        format!("{:.0} fps", app.stage_ui.fps.2),
        FontId::monospace(10.5),
        Color32::from_white_alpha(120),
    );
    p.text(
        rect.left_bottom() + Vec2::new(10.0, -8.0),
        Align2::LEFT_BOTTOM,
        t("stage.mouse_hint"),
        FontId::proportional(11.0),
        Color32::from_white_alpha(130),
    );

    let bar = Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new(rect.width() - 100.0, 26.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
    for (key, yaw, pitch) in [
        ("stage.view_front", 0.0f32, 0.12f32),
        ("stage.view_top", 0.0, 1.5),
        ("stage.view_side", 1.5708, 0.15),
        ("stage.view_angle", 0.7, 0.45),
    ] {
        if child.add(egui::Button::new(RichText::new(t(key)).size(12.0)).fill(Color32::from_black_alpha(150))).clicked() {
            let base = default_cam(app);
            let c = Some(Cam { yaw, pitch, ..base });
            if own_window {
                app.stage_ui.cam_win = c;
            } else {
                app.stage_ui.cam = c;
            }
        }
    }
    if own_window {
        let label = if app.stage_ui.window_full { t("stage.leave_full") } else { t("stage.full") };
        if child.add(egui::Button::new(RichText::new(label).size(12.0)).fill(Color32::from_black_alpha(150))).on_hover_text("F11").clicked()
        {
            app.stage_ui.window_full = !app.stage_ui.window_full;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(app.stage_ui.window_full));
        }
    } else if child
        .add(
            egui::Button::new(RichText::new(if app.stage_ui.window { t("stage.close_window") } else { t("stage.open_window") }).size(12.0))
                .fill(Color32::from_black_alpha(150)),
        )
        .on_hover_text(t("stage.window_tip"))
        .clicked()
    {
        app.stage_ui.window = !app.stage_ui.window;
    }
    let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
    let moving = app.last_moving.elapsed().as_millis() < 700;
    if !focused && !own_window {
        return;
    }
    let wait = crate::perf::stage_delay(focused, app.settings.vrchat_mode.active(), app.settings.stage_fps);
    ui.ctx().request_repaint_after(if moving { wait } else { wait.max(std::time::Duration::from_millis(200)) });
}

fn step_title(ui: &mut egui::Ui, n: u8, title: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
        ui.painter().rect_filled(r, theme::R, theme::ACCENT_DIM());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, n.to_string(), FontId::proportional(12.0), theme::STRONG());
        ui.label(RichText::new(title).size(14.0).strong().color(theme::STRONG()));
    });
    ui.add_space(4.0);
}

fn small(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).size(11.5).color(theme::DIM())).wrap());
}

fn pick_model(app: &mut App) {
    let filter = [crate::scene3d::STAGE_EXT, "fbx", "glb", "gltf", "obj"];
    if let Some(path) = rfd::FileDialog::new().add_filter(t("stage.model_files"), &filter).pick_file() {
        let old = app.project.stage.model.take();
        app.project.stage.model = Some(StageModel {
            path: path.to_string_lossy().to_string(),
            scale: old.as_ref().map(|m| m.scale).unwrap_or(1.0),
            offset: old.as_ref().map(|m| m.offset).unwrap_or_default(),
            rotation: old.as_ref().map(|m| m.rotation).unwrap_or(0.0),
            brightness: old.as_ref().map(|m| m.brightness).unwrap_or(1.0),
        });
        app.stage_ui.loaded = None;
        app.stage_ui.pw_try = None;
        app.stage_ui.pw_needed = false;
        app.touch();
    }
}

fn export_box(app: &mut App, ui: &mut egui::Ui) {
    let Some(mesh) = app.stage_ui.mesh.clone() else { return };
    if mesh.protected.is_some() {
        return;
    }
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(theme::CARD())
        .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t("stage.protect_title")).strong().color(theme::STRONG()));
            small(ui, t("stage.protect_text"));
            if app.stage_ui.export.is_none() {
                ui.add_space(4.0);
                if ui.button(t("stage.protect_start")).clicked() {
                    let name = app
                        .project
                        .stage
                        .model
                        .as_ref()
                        .and_then(|m| std::path::Path::new(&m.path).file_stem().map(|s| s.to_string_lossy().to_string()))
                        .unwrap_or_default();
                    app.stage_ui.export = Some(ExportForm { name, author: "NyrexFur".into(), ..Default::default() });
                }
                return;
            }
            let mut close = false;
            let mut save = false;
            if let Some(e) = app.stage_ui.export.as_mut() {
                ui.add_space(4.0);
                egui::Grid::new("stage_export").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new(t("stage.protect_name")).color(theme::DIM()));
                    ui.add(egui::TextEdit::singleline(&mut e.name).desired_width(170.0));
                    ui.end_row();
                    ui.label(RichText::new(t("stage.protect_author")).color(theme::DIM()));
                    ui.add(egui::TextEdit::singleline(&mut e.author).desired_width(170.0));
                    ui.end_row();
                    ui.label(RichText::new(t("stage.protect_password")).color(theme::DIM()));
                    ui.checkbox(&mut e.use_pw, t("stage.protect_use_pw"));
                    ui.end_row();
                    if e.use_pw {
                        ui.label("");
                        ui.add(egui::TextEdit::singleline(&mut e.pw).password(true).hint_text(t("stage.password")).desired_width(170.0));
                        ui.end_row();
                        ui.label("");
                        ui.add(
                            egui::TextEdit::singleline(&mut e.pw2).password(true).hint_text(t("stage.password_again")).desired_width(170.0),
                        );
                        ui.end_row();
                    }
                });
                if e.use_pw {
                    small(ui, t("stage.protect_pw_hint"));
                }
                let ok = !e.use_pw || (e.pw.chars().count() >= 4 && e.pw == e.pw2);
                if e.use_pw && !ok {
                    ui.label(RichText::new(t("stage.password_mismatch")).size(11.5).color(theme::YELLOW));
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(ok, theme::primary(t("stage.protect_save"))).clicked() {
                        save = true;
                    }
                    if ui.button(t("common.cancel")).clicked() {
                        close = true;
                    }
                });
            }
            if save {
                let e = app.stage_ui.export.clone().unwrap_or_default();
                let file = format!("{}.{}", if e.name.trim().is_empty() { "Stage" } else { e.name.trim() }, crate::scene3d::STAGE_EXT);
                if let Some(path) =
                    rfd::FileDialog::new().set_file_name(file).add_filter(t("stage.stage_file"), &[crate::scene3d::STAGE_EXT]).save_file()
                {
                    let pw = e.use_pw.then(|| e.pw.clone());
                    match crate::scene3d::save_stage(&path, &mesh, e.name.trim(), e.author.trim(), pw.as_deref()) {
                        Ok(()) => {
                            let p = path.to_string_lossy().to_string();
                            if let Some(pw) = pw {
                                app.settings.stage_passwords.insert(p.clone(), pw);
                                app.settings.save();
                            }
                            if let Some(m) = app.project.stage.model.as_mut() {
                                m.path = p;
                            }
                            app.stage_ui.loaded = None;
                            app.touch();
                            app.message = Some((t("stage.protect_title"), t("stage.protect_done")));
                            close = true;
                        }
                        Err(err) => app.message = Some((t("stage.protect_title"), tf("stage.load_error", &[("e", err)]))),
                    }
                }
            }
            if close {
                app.stage_ui.export = None;
            }
        });
}

fn model_panel(app: &mut App, ui: &mut egui::Ui) {
    step_title(ui, 1, &t("stage.step_model"));
    if app.ses.is_guest() {
        small(ui, t("ses.stage_on_host"));
        return;
    }
    small(ui, t("stage.step_model_text"));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.add(theme::primary(t("stage.load_model"))).on_hover_text(t("stage.load_tip")).clicked() {
            pick_model(app);
        }
        if app.project.stage.model.is_some() && ui.button(t("stage.remove_model")).clicked() {
            app.project.stage.model = None;
            app.touch();
        }
    });
    if app.stage_ui.pw_needed {
        ui.add_space(6.0);
        ui.label(RichText::new(t("stage.pw_needed")).color(theme::YELLOW));
        let mut go = false;
        ui.horizontal(|ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut app.stage_ui.pw_input).password(true).hint_text(t("stage.password")).desired_width(150.0),
            );
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                go = true;
            }
            if ui.button(t("stage.pw_open")).clicked() {
                go = true;
            }
        });
        ui.checkbox(&mut app.stage_ui.pw_remember, t("stage.pw_remember"));
        if go && !app.stage_ui.pw_input.is_empty() {
            app.stage_ui.pw_try = Some(app.stage_ui.pw_input.clone());
            app.stage_ui.loaded = None;
            app.stage_ui.pw_needed = false;
        }
    } else if let Some(e) = &app.stage_ui.error {
        ui.label(RichText::new(tf("stage.load_error", &[("e", e.clone())])).size(12.0).color(theme::YELLOW));
    }
    let info = app.stage_ui.info;
    let loading = app.stage_ui.job.is_some();
    let prot = app.stage_ui.mesh.as_ref().and_then(|m| m.protected.clone());
    if app.project.stage.model.is_none() {
        small(ui, t("stage.no_model"));
        return;
    }
    let path = app.project.stage.model.as_ref().map(|m| m.path.clone()).unwrap_or_default();
    let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(&name).strong().color(theme::STRONG()));
        if let Some(p) = &prot {
            let tag = if p.locked { t("stage.badge_locked") } else { t("stage.badge_protected") };
            ui.label(RichText::new(tag).size(11.0).color(theme::GREEN));
        }
    });
    if let Some(p) = &prot {
        if !p.name.is_empty() || !p.author.is_empty() {
            small(
                ui,
                tf("stage.protected_by", &[("n", p.name.clone()), ("a", if p.author.is_empty() { "–".into() } else { p.author.clone() })]),
            );
        }
    }
    if loading {
        small(ui, t("stage.loading"));
    } else if let (Some((tris, lo, hi)), Some(m)) = (info, &app.project.stage.model) {
        let size = (hi - lo) * m.scale;
        small(
            ui,
            tf(
                "stage.model_info",
                &[
                    ("t", format!("{:.1}", tris as f32 / 1000.0)),
                    ("x", format!("{:.1}", size.x)),
                    ("y", format!("{:.1}", size.y)),
                    ("z", format!("{:.1}", size.z)),
                ],
            ),
        );
        if size.max_element() > 400.0 {
            ui.label(RichText::new(t("stage.too_big")).size(11.5).color(theme::YELLOW));
        } else if size.max_element() < 0.5 {
            ui.label(RichText::new(t("stage.too_small")).size(11.5).color(theme::YELLOW));
        }
    }
    if app.stage_ui.pw_needed {
        return;
    }
    let Some(m) = app.project.stage.model.as_mut() else { return };
    let before = m.clone();
    egui::CollapsingHeader::new(RichText::new(t("stage.placement")).color(theme::TEXT())).id_salt("stage_place").default_open(true).show(
        ui,
        |ui| {
            egui::Grid::new("model_grid").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label(RichText::new(t("stage.scale")).color(theme::DIM()));
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut m.scale).range(0.0001..=1000.0).speed(0.01).max_decimals(4));
                    if ui.small_button("×0.01").on_hover_text(t("stage.cm_tip")).clicked() {
                        m.scale *= 0.01;
                    }
                    if ui.small_button("×100").clicked() {
                        m.scale *= 100.0;
                    }
                });
                ui.end_row();
                ui.label(RichText::new(t("stage.rotation")).color(theme::DIM()));
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut m.rotation).range(-360.0..=360.0).speed(1.0).suffix("°"));
                    if ui.small_button("+90°").clicked() {
                        m.rotation = (m.rotation + 90.0) % 360.0;
                    }
                });
                ui.end_row();
                ui.label(RichText::new(t("stage.offset")).color(theme::DIM()));
                ui.horizontal(|ui| {
                    for (v, l) in m.offset.iter_mut().zip(["X", "Y", "Z"]) {
                        ui.add(egui::DragValue::new(v).speed(0.05).max_decimals(2).prefix(format!("{l} ")));
                    }
                });
                ui.end_row();
                ui.label(RichText::new(t("stage.brightness")).color(theme::DIM()));
                ui.add(egui::Slider::new(&mut m.brightness, 0.0..=3.0).show_value(false));
                ui.end_row();
            });
        },
    );
    if *m != before {
        app.touch();
    }
    if prot.is_none() && !loading {
        export_box(app, ui);
    }
}

fn view_panel(app: &mut App, ui: &mut egui::Ui) {
    step_title(ui, 3, &t("stage.step_view"));
    let s = &mut app.project.stage;
    let before = (s.beams, s.floor, s.haze, s.names);
    egui::Grid::new("stage_view_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(RichText::new(t("stage.beams")).color(theme::DIM()));
        theme::switch(ui, &mut s.beams);
        ui.end_row();
        ui.label(RichText::new(t("stage.floor")).color(theme::DIM()));
        theme::switch(ui, &mut s.floor);
        ui.end_row();
        ui.label(RichText::new(t("stage.names")).color(theme::DIM()));
        theme::switch(ui, &mut s.names);
        ui.end_row();
        ui.label(RichText::new(t("stage.haze")).color(theme::DIM()));
        ui.add(egui::Slider::new(&mut s.haze, 0.0..=1.5).show_value(false)).on_hover_text(t("stage.haze_tip"));
        ui.end_row();
    });
    if (s.beams, s.floor, s.haze, s.names) != before {
        app.touch();
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("stage.save_view")).on_hover_text(t("stage.save_view_tip")).clicked() {
            if let Some(c) = app.stage_ui.cam {
                app.project.stage.camera = Some(StageCamera { target: c.target.to_array(), yaw: c.yaw, pitch: c.pitch, dist: c.dist });
                app.touch();
            }
        }
        if app.project.stage.camera.is_some() && ui.button(t("stage.saved_view")).clicked() {
            app.stage_ui.cam = None;
        }
    });
}

fn release_test(app: &App, f: &Fixture) {
    for (i, c) in f.channels.iter().enumerate() {
        if matches!(
            c.kind,
            ChannelKind::Dimmer
                | ChannelKind::White
                | ChannelKind::Red
                | ChannelKind::Green
                | ChannelKind::Blue
                | ChannelKind::Pan
                | ChannelKind::PanFine
                | ChannelKind::Tilt
                | ChannelKind::TiltFine
        ) {
            let a = f.address as usize - 1 + i;
            app.engine.with(|s| s.set_programmer(f.universe, a, None));
        }
    }
}

fn set_test(app: &App, f: &Fixture, center: bool) {
    let has_white = f.has(ChannelKind::White);
    for (i, c) in f.channels.iter().enumerate() {
        let a = f.address as usize - 1 + i;
        let v = match c.kind {
            ChannelKind::Dimmer => Some(255),
            ChannelKind::White => Some(255),
            ChannelKind::Red | ChannelKind::Green | ChannelKind::Blue if !has_white => Some(255),
            ChannelKind::Pan | ChannelKind::Tilt if center => Some(128),
            ChannelKind::PanFine | ChannelKind::TiltFine if center => Some(0),
            _ => None,
        };
        if let Some(v) = v {
            app.engine.with(|s| s.set_programmer(f.universe, a, Some(v)));
        }
    }
}

fn lights_panel(app: &mut App, ui: &mut egui::Ui, out: &[[u8; 512]]) {
    step_title(ui, 2, &t("stage.step_lights"));
    small(ui, t("stage.step_lights_text"));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("stage.arrange")).on_hover_text(t("stage.arrange_tip")).clicked() {
            let list: Vec<StageFixture> = app.project.fixtures.iter().map(|f| default_place(app, f)).collect();
            app.project.stage.fixtures = list;
            app.touch();
        }
    });
    ui.add_space(4.0);
    let lamps = lamps(app, out);
    let placed: Vec<u32> = app.project.stage.fixtures.iter().map(|s| s.fixture).collect();
    egui::ScrollArea::vertical().id_salt("stage_fx").max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
        for (group, mover) in [(t("stage.group_movers"), true), (t("stage.group_other"), false)] {
            let ids: Vec<(u32, String)> =
                app.project.fixtures.iter().filter(|f| is_mover(f) == mover).map(|f| (f.id, f.name.clone())).collect();
            if ids.is_empty() {
                continue;
            }
            ui.label(RichText::new(group).size(11.0).color(theme::DIM()));
            for (id, name) in ids {
                let sel = app.stage_ui.selected == Some(id);
                let col = lamps.iter().find(|l| l.id == id).map(|l| l.color).unwrap_or(Vec3::ZERO);
                let r = ui
                    .horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        let on = col.max_element() > 0.01;
                        let c = col.min(Vec3::ONE);
                        ui.painter().circle_filled(
                            ir.center(),
                            5.0,
                            if on {
                                Color32::from_rgb((c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8)
                            } else {
                                theme::n(50, 50, 56)
                            },
                        );
                        ui.painter().circle_stroke(ir.center(), 5.0, egui::Stroke::new(1.0_f32, theme::LINE()));
                        let r = ui.selectable_label(sel, name.as_str());
                        if !placed.contains(&id) {
                            ui.label(RichText::new(t("stage.auto")).size(10.5).color(theme::DIM()));
                        }
                        if app.stage_ui.test.contains(&id) {
                            ui.label(RichText::new(t("stage.test_on")).size(10.5).color(theme::ACCENT()));
                        }
                        r
                    })
                    .inner;
                if r.clicked() {
                    app.stage_ui.selected = if sel { None } else { Some(id) };
                }
            }
        }
    });
    let Some(id) = app.stage_ui.selected else {
        ui.add_space(4.0);
        small(ui, t("stage.select_hint"));
        return;
    };
    let Some(f) = app.project.fixture(id).cloned() else {
        app.stage_ui.selected = None;
        return;
    };
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(theme::CARD())
        .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(&f.name).strong().color(theme::STRONG()));
            let mut s = placement(app, &f);
            let before = s.clone();
            egui::Grid::new("stage_fx_grid").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label(RichText::new(t("stage.position")).color(theme::DIM())).on_hover_text(t("stage.position_tip"));
                ui.horizontal(|ui| {
                    for (v, l) in s.pos.iter_mut().zip(["X", "Y", "Z"]) {
                        ui.add(egui::DragValue::new(v).speed(0.05).max_decimals(2).prefix(format!("{l} ")));
                    }
                });
                ui.end_row();
                ui.label(RichText::new(t("stage.rotate")).color(theme::DIM())).on_hover_text(t("stage.rotate_tip"));
                ui.horizontal(|ui| {
                    for v in s.rot.iter_mut() {
                        ui.add(egui::DragValue::new(v).speed(1.0).range(-360.0..=360.0).suffix("°"));
                    }
                });
                ui.end_row();
                ui.label(RichText::new(t("stage.hanging")).color(theme::DIM()));
                theme::switch(ui, &mut s.hanging);
                ui.end_row();
                ui.label(RichText::new(t("stage.beam_angle")).color(theme::DIM())).on_hover_text(t("stage.beam_tip"));
                ui.add(egui::DragValue::new(&mut s.beam).range(1.0..=80.0).speed(0.2).suffix("°"));
                ui.end_row();
                if is_mover(&f) {
                    ui.label(RichText::new(t("stage.pan_range")).color(theme::DIM())).on_hover_text(t("stage.range_tip"));
                    ui.add(egui::DragValue::new(&mut s.pan_range).range(90.0..=720.0).speed(1.0).suffix("°"));
                    ui.end_row();
                    ui.label(RichText::new(t("stage.tilt_range")).color(theme::DIM())).on_hover_text(t("stage.range_tip"));
                    ui.add(egui::DragValue::new(&mut s.tilt_range).range(90.0..=360.0).speed(1.0).suffix("°"));
                    ui.end_row();
                    ui.label(RichText::new(t("stage.invert_pan")).color(theme::DIM()));
                    theme::switch(ui, &mut s.invert_pan);
                    ui.end_row();
                    ui.label(RichText::new(t("stage.invert_tilt")).color(theme::DIM()));
                    theme::switch(ui, &mut s.invert_tilt);
                    ui.end_row();
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let on = app.stage_ui.test.contains(&id);
                if ui.selectable_label(on, t("stage.test")).on_hover_text(t("stage.test_tip")).clicked() {
                    if on {
                        app.stage_ui.test.remove(&id);
                        release_test(app, &f);
                    } else {
                        app.stage_ui.test.insert(id);
                        set_test(app, &f, false);
                    }
                }
                if is_mover(&f) && ui.button(t("stage.center")).on_hover_text(t("stage.center_tip")).clicked() {
                    app.stage_ui.test.insert(id);
                    set_test(app, &f, true);
                }
                if ui.button(t("stage.reset_light")).clicked() {
                    app.project.stage.fixtures.retain(|x| x.fixture != id);
                    app.touch();
                }
            });
            small(ui, t("stage.keys_hint"));
            if s != before {
                if let Some(m) = store_mut(app, id) {
                    *m = s;
                }
                app.touch();
            }
        });
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let out: Vec<[u8; 512]> = app.engine.with(|e| e.output.clone());
    egui::SidePanel::right("stage_panel")
        .resizable(true)
        .default_width(330.0)
        .width_range(280.0..=480.0)
        .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::same(10)))
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                model_panel(app, ui);
                ui.add_space(14.0);
                lights_panel(app, ui, &out);
                ui.add_space(14.0);
                view_panel(app, ui);
            });
        });
    egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::BLACK)).show_inside(ui, |ui| view(app, ui, false));
}

pub fn window(app: &mut App, ctx: &egui::Context) {
    app.stage_ui.window_focused = false;
    if !app.stage_ui.window {
        return;
    }
    let builder = egui::ViewportBuilder::default()
        .with_title(t("stage.window_title"))
        .with_inner_size([1280.0, 720.0])
        .with_min_inner_size([480.0, 270.0]);
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("nmdx_stage"), builder, |ctx, _class| {
        app.stage_ui.window_focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            app.stage_ui.window_full = !app.stage_ui.window_full;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(app.stage_ui.window_full));
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && app.stage_ui.window_full {
            app.stage_ui.window_full = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::BLACK)).show(ctx, |ui| view(app, ui, true));
        if ctx.input(|i| i.viewport().close_requested()) {
            app.stage_ui.window = false;
            app.stage_ui.window_full = false;
        }
    });
}
