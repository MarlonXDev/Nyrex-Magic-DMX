use crate::effects;
use crate::fixtures::ChannelKind;
use crate::io::{ControlEvent, InputManager, OutputManager, SharedInput};
use crate::model::{EffectGroup, FunctionBody, Project, RunOrder, SceneValue};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
struct FixtureIndex {
    universe: usize,
    base: usize,
    len: usize,
    dimmers: Vec<usize>,
    red: Option<usize>,
    green: Option<usize>,
    blue: Option<usize>,
    white: Option<usize>,
    pan: Option<usize>,
    pan_fine: Option<usize>,
    tilt: Option<usize>,
    tilt_fine: Option<usize>,
}

struct Compiled {
    project: Arc<Project>,
    fixtures: HashMap<u32, FixtureIndex>,
    htp: Vec<[bool; 512]>,
}

impl Compiled {
    fn new(project: Arc<Project>) -> Self {
        let mut htp = vec![[true; 512]; project.universes.len()];
        let mut fixtures = HashMap::new();
        for f in &project.fixtures {
            if f.universe >= project.universes.len() || f.address == 0 {
                continue;
            }
            let base = f.address as usize - 1;
            let mut idx = FixtureIndex { universe: f.universe, base, len: f.channels.len(), ..Default::default() };
            for (i, c) in f.channels.iter().enumerate() {
                if base + i < 512 {
                    htp[f.universe][base + i] = c.kind.is_htp() || c.kind == ChannelKind::Generic && f.channels.len() == 1;
                }
                match c.kind {
                    ChannelKind::Dimmer => idx.dimmers.push(i),
                    ChannelKind::Red => idx.red = idx.red.or(Some(i)),
                    ChannelKind::Green => idx.green = idx.green.or(Some(i)),
                    ChannelKind::Blue => idx.blue = idx.blue.or(Some(i)),
                    ChannelKind::White => idx.white = idx.white.or(Some(i)),
                    ChannelKind::Pan => idx.pan = idx.pan.or(Some(i)),
                    ChannelKind::PanFine => idx.pan_fine = idx.pan_fine.or(Some(i)),
                    ChannelKind::Tilt => idx.tilt = idx.tilt.or(Some(i)),
                    ChannelKind::TiltFine => idx.tilt_fine = idx.tilt_fine.or(Some(i)),
                    _ => {}
                }
            }
            fixtures.insert(f.id, idx);
        }
        Self { project, fixtures, htp }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RunState {
    On,
    Releasing { from: f32, since: f64 },
}

#[derive(Clone, Debug)]
struct Run {
    fid: u32,
    order: u64,
    start: f64,
    state: RunState,
    level: f32,
    parent: Option<u32>,
    flash: bool,
    step: usize,
    prev_step: Option<usize>,
    step_start: f64,
    dir: i32,
    show_level: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct ShowState {
    pub id: u32,
    pub playing: bool,
    origin: f64,
    pos: f64,
}

#[derive(Clone, Debug, Default)]
pub struct RunInfo {
    pub fid: u32,
    pub releasing: bool,
}

pub struct Shared {
    compiled: Option<Compiled>,
    runs: Vec<Run>,
    order: u64,
    programmer: Vec<[i16; 512]>,
    pub grand_master: f32,
    pub blackout: bool,
    pub bpm: f32,
    taps: Vec<f64>,
    beat_origin: f64,
    intensity: HashMap<u32, f32>,
    speed_mul: HashMap<u32, f32>,
    pub output: Vec<[u8; 512]>,
    pub fps: f32,
    pub rate: f32,
    pub osc_control_port: Option<u16>,
    pub sent_packets: u64,
    pub active_outputs: usize,
    pub input_packets: u64,
    origin: Instant,
    loopback: Vec<[u8; 512]>,
    rng: u64,
    last_project: Option<Arc<Project>>,
    pub show: Option<ShowState>,
    pub last_cue: Option<u32>,
}

impl Shared {
    pub fn time(&self) -> f64 {
        self.origin.elapsed().as_secs_f64()
    }

    pub fn beat_phase(&self) -> f64 {
        let t = self.time();
        ((t - self.beat_origin) * self.bpm as f64 / 60.0).max(0.0)
    }

    fn rand(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn function_body(&self, fid: u32) -> Option<(f32, f32, FunctionBody)> {
        let c = self.compiled.as_ref()?;
        let f = c.project.function(fid)?;
        Some((f.fade_in, f.fade_out, f.body.clone()))
    }

    pub fn is_running(&self, fid: u32) -> bool {
        self.runs.iter().any(|r| r.fid == fid && matches!(r.state, RunState::On))
    }

    pub fn start(&mut self, fid: u32) {
        self.start_inner(fid, None, false, 0);
    }

    fn start_inner(&mut self, fid: u32, parent: Option<u32>, flash: bool, depth: u8) {
        if depth > 8 {
            return;
        }
        let Some((_, _, body)) = self.function_body(fid) else { return };
        let t = self.time();
        self.order += 1;
        let order = self.order;
        if let Some(r) = self.runs.iter_mut().find(|r| r.fid == fid) {
            if let RunState::Releasing { .. } = r.state {
                r.state = RunState::On;
                r.start = t;
            }
            r.order = order;
            r.flash = flash;
            r.parent = parent.or(r.parent);
        } else {
            let first = match &body {
                FunctionBody::Chaser { steps, order: ro, .. } if *ro == RunOrder::Random && !steps.is_empty() => {
                    (self.rand() % steps.len() as u64) as usize
                }
                _ => 0,
            };
            self.runs.push(Run {
                fid,
                order,
                start: t,
                state: RunState::On,
                level: if flash { 1.0 } else { 0.0 },
                parent,
                flash,
                step: first,
                prev_step: None,
                step_start: t,
                dir: 1,
                show_level: None,
            });
        }
        if let FunctionBody::Collection { members } = body {
            for m in members {
                if m != fid {
                    self.start_inner(m, Some(fid), flash, depth + 1);
                }
            }
        }
    }

    pub fn stop(&mut self, fid: u32) {
        self.stop_inner(fid, false, 0);
    }

    fn stop_inner(&mut self, fid: u32, instant: bool, depth: u8) {
        if depth > 8 {
            return;
        }
        let t = self.time();
        let fade_out = self.function_body(fid).map(|f| f.1).unwrap_or(0.0);
        for r in self.runs.iter_mut().filter(|r| r.fid == fid) {
            if instant || fade_out <= 0.0 || r.flash {
                r.level = 0.0;
                r.state = RunState::Releasing { from: 0.0, since: t };
            } else if r.state == RunState::On {
                r.state = RunState::Releasing { from: r.level, since: t };
            }
        }
        let children: Vec<u32> = self.runs.iter().filter(|r| r.parent == Some(fid)).map(|r| r.fid).collect();
        for c in children {
            self.stop_inner(c, instant, depth + 1);
        }
    }

    pub fn toggle(&mut self, fid: u32) {
        if self.is_running(fid) {
            self.stop(fid);
        } else {
            self.start(fid);
        }
    }

    pub fn flash(&mut self, fid: u32, on: bool) {
        if on {
            self.start_inner(fid, None, true, 0);
        } else {
            self.stop_inner(fid, true, 0);
        }
    }

    pub fn show_position(&self, id: u32) -> Option<f64> {
        let s = self.show.as_ref().filter(|s| s.id == id)?;
        Some(if s.playing { self.time() - s.origin } else { s.pos })
    }

    pub fn show_playing(&self) -> Option<u32> {
        self.show.as_ref().filter(|s| s.playing).map(|s| s.id)
    }

    pub fn show_play(&mut self, id: u32, pos: f64) {
        let t = self.time();
        self.runs.retain(|r| r.show_level.is_none());
        self.show = Some(ShowState { id, playing: true, origin: t - pos.max(0.0), pos: pos.max(0.0) });
    }

    pub fn show_pause(&mut self) {
        let t = self.time();
        if let Some(s) = self.show.as_mut() {
            if s.playing {
                s.pos = t - s.origin;
                s.playing = false;
            }
        }
    }

    pub fn show_seek(&mut self, id: u32, pos: f64) {
        let t = self.time();
        let pos = pos.max(0.0);
        self.runs.retain(|r| r.show_level.is_none());
        match self.show.as_mut().filter(|s| s.id == id) {
            Some(s) => {
                s.pos = pos;
                s.origin = t - pos;
            }
            None => self.show = Some(ShowState { id, playing: false, origin: t - pos, pos }),
        }
    }

    pub fn cue_go(&mut self, delta: i32) {
        let fid = self
            .last_cue
            .filter(|f| self.is_running(*f))
            .or_else(|| {
                let p = self.last_project.clone()?;
                self.runs
                    .iter()
                    .rev()
                    .find(|r| r.parent.is_none() && matches!(p.function(r.fid).map(|f| &f.body), Some(FunctionBody::Chaser { .. })))
                    .map(|r| r.fid)
            })
            .or(self.last_cue);
        if let Some(f) = fid {
            self.step(f, delta);
        }
    }

    pub fn cue_state(&self, fid: u32) -> Option<(usize, f32, bool)> {
        let r = self.runs.iter().find(|r| r.fid == fid)?;
        let p = self.last_project.as_ref()?;
        let Some(FunctionBody::Chaser { steps, bpm_mode, .. }) = p.function(fid).map(|f| &f.body) else { return None };
        let st = steps.get(r.step.min(steps.len().saturating_sub(1)))?;
        let scale = if *bpm_mode { 60.0 / self.bpm.max(1.0) } else { 1.0 };
        let dur = if st.go { st.fade.max(0.0) } else { st.fade.max(0.0) + st.hold.max(0.0) } * scale;
        let el = (self.time() - r.step_start) as f32;
        let prog = if dur > 0.0 { (el / dur).clamp(0.0, 1.0) } else { 1.0 };
        let waiting = (st.go || dur <= 0.0) && el >= st.fade.max(0.0) * scale;
        Some((r.step, prog, waiting))
    }

    pub fn show_nudge(&mut self, id: u32, pos: f64) {
        let t = self.time();
        if let Some(s) = self.show.as_mut().filter(|s| s.id == id && s.playing) {
            s.origin = t - pos.max(0.0);
        }
    }

    pub fn show_stop(&mut self) {
        self.show = None;
        self.runs.retain(|r| r.show_level.is_none());
    }

    fn show_tick(&mut self, project: &Project, t: f64) {
        let Some(st) = self.show.clone() else {
            self.runs.retain(|r| r.show_level.is_none());
            return;
        };
        let Some(show) = project.shows.iter().find(|s| s.id == st.id) else {
            self.show_stop();
            return;
        };
        let pos = if st.playing { t - st.origin } else { st.pos };
        if st.playing && pos >= show.length {
            self.show_stop();
            return;
        }
        let mut want: Vec<(u32, f32, f64)> = Vec::new();
        fn add(project: &Project, want: &mut Vec<(u32, f32, f64)>, fid: u32, level: f32, start: f64, depth: u8) {
            if depth > 8 {
                return;
            }
            if let Some(FunctionBody::Collection { members }) = project.function(fid).map(|f| &f.body) {
                for m in members {
                    if *m != fid {
                        add(project, want, *m, level, start, depth + 1);
                    }
                }
                return;
            }
            match want.iter_mut().find(|w| w.0 == fid) {
                Some(w) => w.1 = w.1.max(level),
                None => want.push((fid, level, start)),
            }
        }
        for tr in show.tracks.iter().filter(|tr| !tr.mute) {
            for c in &tr.clips {
                if pos >= c.start && pos < c.end() {
                    add(project, &mut want, c.function, c.level_at(pos), t - (pos - c.start), 0);
                }
            }
        }
        self.runs.retain(|r| r.show_level.is_none() || want.iter().any(|w| w.0 == r.fid));
        for (fid, level, start) in want {
            match self.runs.iter_mut().find(|r| r.fid == fid) {
                Some(r) => {
                    if r.show_level.is_some() {
                        r.show_level = Some(level);
                    }
                }
                None => {
                    self.order += 1;
                    self.runs.push(Run {
                        fid,
                        order: self.order,
                        start,
                        state: RunState::On,
                        level,
                        parent: None,
                        flash: false,
                        step: 0,
                        prev_step: None,
                        step_start: start,
                        dir: 1,
                        show_level: Some(level),
                    });
                }
            }
        }
    }

    pub fn stop_all(&mut self) {
        self.show_stop();
        let ids: Vec<u32> = self.runs.iter().map(|r| r.fid).collect();
        for id in ids {
            self.stop(id);
        }
    }

    pub fn set_intensity(&mut self, fid: u32, v: f32) {
        self.intensity.insert(fid, v.clamp(0.0, 1.0));
    }

    pub fn set_speed(&mut self, fid: u32, v: f32) {
        self.speed_mul.insert(fid, v.clamp(0.05, 8.0));
    }

    pub fn step(&mut self, fid: u32, delta: i32) {
        let t = self.time();
        let Some((_, _, FunctionBody::Chaser { steps, .. })) = self.function_body(fid) else { return };
        if steps.is_empty() {
            return;
        }
        self.last_cue = Some(fid);
        if !self.is_running(fid) {
            self.start(fid);
            return;
        }
        let n = steps.len() as i32;
        if let Some(r) = self.runs.iter_mut().find(|r| r.fid == fid) {
            r.prev_step = Some(r.step);
            r.step = ((r.step as i32 + delta).rem_euclid(n)) as usize;
            r.step_start = t;
        }
    }

    pub fn goto_step(&mut self, fid: u32, step: usize) {
        self.last_cue = Some(fid);
        if !self.is_running(fid) {
            self.start(fid);
        }
        let t = self.time();
        if let Some(r) = self.runs.iter_mut().find(|r| r.fid == fid) {
            r.prev_step = Some(r.step);
            r.step = step;
            r.step_start = t;
        }
    }

    pub fn set_programmer(&mut self, universe: usize, channel: usize, value: Option<u8>) {
        if universe >= self.programmer.len() || channel >= 512 {
            return;
        }
        self.programmer[universe][channel] = value.map(|v| v as i16).unwrap_or(-1);
    }

    pub fn programmer(&self, universe: usize, channel: usize) -> Option<u8> {
        let v = *self.programmer.get(universe)?.get(channel)?;
        (v >= 0).then_some(v as u8)
    }

    pub fn clear_programmer(&mut self, universe: Option<usize>) {
        for (i, u) in self.programmer.iter_mut().enumerate() {
            if universe.is_none() || universe == Some(i) {
                *u = [-1; 512];
            }
        }
    }

    pub fn tap(&mut self) {
        let t = self.time();
        if self.taps.last().map(|l| t - l > 2.0).unwrap_or(false) {
            self.taps.clear();
        }
        self.taps.push(t);
        if self.taps.len() > 5 {
            self.taps.remove(0);
        }
        if self.taps.len() >= 2 {
            let span = self.taps.last().unwrap() - self.taps.first().unwrap();
            let avg = span / (self.taps.len() - 1) as f64;
            if avg > 0.1 {
                self.bpm = (60.0 / avg).clamp(30.0, 300.0) as f32;
            }
        }
        self.beat_origin = t;
    }

    pub fn running(&self) -> Vec<RunInfo> {
        self.runs.iter().map(|r| RunInfo { fid: r.fid, releasing: matches!(r.state, RunState::Releasing { .. }) }).collect()
    }

    pub fn stop_last(&mut self) {
        let last = self
            .runs
            .iter()
            .filter(|r| r.parent.is_none() && !matches!(r.state, RunState::Releasing { .. }))
            .max_by_key(|r| r.order)
            .map(|r| r.fid);
        if let Some(f) = last {
            self.stop(f);
        }
    }

    pub fn current_step(&self, fid: u32) -> Option<usize> {
        self.runs.iter().find(|r| r.fid == fid && r.state == RunState::On).map(|r| r.step)
    }

    fn set_project(&mut self, p: Arc<Project>) {
        let n = p.universes.len();
        self.programmer.resize(n, [-1; 512]);
        self.output.resize(n, [0; 512]);
        let alive: Vec<u32> = p.functions.iter().map(|f| f.id).collect();
        self.runs.retain(|r| alive.contains(&r.fid));
        self.last_project = Some(p.clone());
        self.compiled = Some(Compiled::new(p));
    }

    fn recover(&mut self) {
        crate::diag::error(crate::diag::Category::App, "engine error, running functions were stopped".to_string());
        self.runs.clear();
        if self.compiled.is_none() {
            self.compiled = self.last_project.clone().map(Compiled::new);
        }
    }

    pub(crate) fn tick(&mut self, inputs: &[Option<[u8; 512]>]) {
        let t = self.time();
        let Some(compiled) = self.compiled.take() else { return };
        let project = compiled.project.clone();
        let nu = project.universes.len();
        let mut out = vec![[0f32; 512]; nu];
        let mut touched = vec![[false; 512]; nu];
        let mut fallback: Vec<(u32, f32, EffectGroup, bool)> = Vec::new();
        self.show_tick(&project, t);
        for r in self.runs.iter_mut() {
            if let Some(l) = r.show_level {
                r.level = l;
                continue;
            }
            let (fi, fo) = project.function(r.fid).map(|f| (f.fade_in, f.fade_out)).unwrap_or((0.0, 0.0));
            match r.state {
                RunState::On => {
                    r.level = if r.flash || fi <= 0.0 { 1.0 } else { (((t - r.start) / fi as f64) as f32).clamp(r.level, 1.0) };
                }
                RunState::Releasing { from, since } => {
                    r.level = if fo <= 0.0 { 0.0 } else { from * (1.0 - ((t - since) / fo as f64) as f32).max(0.0) };
                }
            }
        }
        self.runs.retain(|r| r.show_level.is_some() || !(matches!(r.state, RunState::Releasing { .. }) && r.level <= 0.0));
        self.runs.sort_by_key(|r| r.order);
        let beat = ((t - self.beat_origin) * self.bpm as f64 / 60.0).max(0.0);
        let bpm = self.bpm.max(1.0);
        let mut finished = Vec::new();
        let mut rand_steps = Vec::new();
        for ri in 0..self.runs.len() {
            let r = self.runs[ri].clone();
            let Some(func) = project.function(r.fid) else { continue };
            let gain = self.intensity.get(&r.fid).copied().unwrap_or(1.0);
            let level = r.level;
            match &func.body {
                FunctionBody::Scene { values, palettes } => {
                    let values = project.resolve_scene(values, palettes);
                    write_scene(&compiled, &mut out, &mut touched, &values, level, gain, None, 1.0);
                }
                FunctionBody::Chaser { steps, order, bpm_mode } => {
                    if steps.is_empty() {
                        continue;
                    }
                    let scale = if *bpm_mode { 60.0 / bpm } else { 1.0 };
                    let cur = r.step.min(steps.len() - 1);
                    let st = &steps[cur];
                    let elapsed = (t - r.step_start) as f32;
                    let fade = st.fade.max(0.0) * scale;
                    let dur = fade + st.hold.max(0.0) * scale;
                    let a = if fade > 0.0 { (elapsed / fade).clamp(0.0, 1.0) } else { 1.0 };
                    let cur_vals = scene_values(&project, st.function);
                    let prev_vals = r.prev_step.and_then(|p| steps.get(p)).map(|s| scene_values(&project, s.function));
                    match prev_vals {
                        Some(pv) if a < 1.0 => write_scene(&compiled, &mut out, &mut touched, &cur_vals, level, gain, Some(&pv), a),
                        _ => write_scene(&compiled, &mut out, &mut touched, &cur_vals, level, gain, None, 1.0),
                    }
                    if r.state == RunState::On && !st.go && dur > 0.0 && elapsed >= dur {
                        let n = steps.len();
                        let run = &mut self.runs[ri];
                        run.prev_step = Some(cur);
                        run.step_start = t;
                        match order {
                            RunOrder::Loop => run.step = (cur + 1) % n,
                            RunOrder::SingleShot => {
                                if cur + 1 >= n {
                                    finished.push(r.fid);
                                    run.prev_step = None;
                                } else {
                                    run.step = cur + 1;
                                }
                            }
                            RunOrder::PingPong => {
                                if n == 1 {
                                    run.step = 0;
                                } else {
                                    let mut d = run.dir;
                                    let next = cur as i32 + d;
                                    if next < 0 || next >= n as i32 {
                                        d = -d;
                                    }
                                    run.dir = d;
                                    run.step = (cur as i32 + d).clamp(0, n as i32 - 1) as usize;
                                }
                            }
                            RunOrder::Random => rand_steps.push((ri, n, cur)),
                        }
                    }
                }
                FunctionBody::Effect(p) => {
                    let phase = if p.bpm_sync {
                        beat / p.beats.max(0.0625) as f64 * self.speed_mul.get(&r.fid).copied().unwrap_or(1.0) as f64
                    } else {
                        (t - r.start) * p.speed as f64 * self.speed_mul.get(&r.fid).copied().unwrap_or(1.0) as f64
                    };
                    let n = p.fixtures.len();
                    for (i, fid) in p.fixtures.iter().enumerate() {
                        let Some(fx) = compiled.fixtures.get(fid) else { continue };
                        let s = effects::sample(p, phase, i, n);
                        write_sample(fx, &mut out, &mut touched, s, p, level, gain);
                        fallback.push((*fid, level * gain, p.kind.group(), p.open_dimmer));
                    }
                }
                FunctionBody::Collection { .. } => {}
                FunctionBody::PixelMap(pm) => {
                    let ph = crate::pixelmap::phase(pm, (t - r.start) * self.speed_mul.get(&r.fid).copied().unwrap_or(1.0) as f64, beat);
                    let img = if pm.pattern == crate::model::PixelPattern::Image { crate::pixelmap::image(&pm.image) } else { None };
                    let mut ep = crate::model::EffectParams::new(crate::model::EffectKind::Rainbow);
                    ep.use_white = pm.use_white;
                    for row in 0..pm.rows as usize {
                        for col in 0..pm.cols as usize {
                            let Some(fid) = pm.cell(col, row) else { continue };
                            let Some(fx) = compiled.fixtures.get(&fid) else { continue };
                            let c = crate::pixelmap::sample(pm, col, row, ph, img.as_deref());
                            let s = effects::Sample { intensity: pm.open_dimmer.then_some(1.0), rgb: Some(c), pan: None, tilt: None };
                            write_sample(fx, &mut out, &mut touched, s, &ep, level, gain);
                        }
                    }
                }
            }
        }
        for (fid, level, group, open) in fallback {
            let Some(fx) = compiled.fixtures.get(&fid) else { continue };
            if fx.universe >= nu {
                continue;
            }
            let free = |touched: &Vec<[bool; 512]>, ch: Option<usize>| {
                ch.map(|c| fx.base + c).filter(|a| *a < 512).map(|a| !touched[fx.universe][a])
            };
            if open || group == EffectGroup::Movement {
                for d in &fx.dimmers {
                    if free(&touched, Some(*d)) == Some(true) {
                        let a = fx.base + d;
                        out[fx.universe][a] = out[fx.universe][a].max(255.0 * level);
                    }
                }
            }
            if group != EffectGroup::Color {
                let rgb = [fx.red, fx.green, fx.blue];
                let any = rgb.iter().any(|c| c.is_some());
                let untouched = rgb.iter().all(|c| free(&touched, *c) != Some(false));
                if any && untouched && (group == EffectGroup::Movement || !fx.dimmers.is_empty()) {
                    for c in rgb.into_iter().flatten() {
                        let a = fx.base + c;
                        if a < 512 {
                            out[fx.universe][a] = out[fx.universe][a].max(255.0 * level);
                        }
                    }
                } else if !any && group == EffectGroup::Movement {
                    if let Some(w) = fx.white {
                        if free(&touched, Some(w)) == Some(true) {
                            let a = fx.base + w;
                            out[fx.universe][a] = out[fx.universe][a].max(255.0 * level);
                        }
                    }
                }
            }
        }
        for (ri, n, cur) in rand_steps {
            let mut next = (self.rand() % n as u64) as usize;
            if n > 1 && next == cur {
                next = (next + 1) % n;
            }
            self.runs[ri].step = next;
        }
        for f in finished {
            self.stop(f);
        }
        for (u, inp) in inputs.iter().enumerate() {
            if let (Some(d), Some(o)) = (inp, out.get_mut(u)) {
                for c in 0..512 {
                    o[c] = o[c].max(d[c] as f32);
                }
            }
        }
        for u in 0..nu {
            for c in 0..512 {
                let p = self.programmer[u][c];
                if p >= 0 {
                    out[u][c] = p as f32;
                }
            }
        }
        let gm = self.grand_master.clamp(0.0, 1.0);
        for u in 0..nu {
            for c in 0..512 {
                if compiled.htp[u][c] {
                    if self.blackout {
                        out[u][c] = 0.0;
                    } else {
                        out[u][c] *= gm;
                    }
                }
            }
        }
        self.output.resize(nu, [0; 512]);
        for u in 0..nu {
            for c in 0..512 {
                self.output[u][c] = out[u][c].round().clamp(0.0, 255.0) as u8;
            }
        }
        self.compiled = Some(compiled);
    }
}

fn scene_values(project: &Project, fid: u32) -> Vec<SceneValue> {
    match project.function(fid).map(|f| &f.body) {
        Some(FunctionBody::Scene { values, palettes }) => project.resolve_scene(values, palettes).into_owned(),
        _ => Vec::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn write_scene(
    c: &Compiled,
    out: &mut [[f32; 512]],
    touched: &mut [[bool; 512]],
    values: &[SceneValue],
    level: f32,
    gain: f32,
    from: Option<&[SceneValue]>,
    a: f32,
) {
    let lookup = |vals: &[SceneValue], fixture: u32, ch: u16| -> Option<u8> {
        vals.iter().find(|v| v.fixture == fixture && v.channel == ch).map(|v| v.value)
    };
    let mut emit = |fixture: u32, ch: u16, value: f32| {
        let Some(fx) = c.fixtures.get(&fixture) else { return };
        if ch as usize >= fx.len {
            return;
        }
        let addr = fx.base + ch as usize;
        if addr >= 512 || fx.universe >= out.len() {
            return;
        }
        touched[fx.universe][addr] = true;
        let slot = &mut out[fx.universe][addr];
        if c.htp[fx.universe][addr] {
            *slot = slot.max(value * level * gain);
        } else {
            *slot += (value - *slot) * level;
        }
    };
    match from {
        None => {
            for v in values {
                emit(v.fixture, v.channel, v.value as f32);
            }
        }
        Some(prev) => {
            for v in values {
                let p = lookup(prev, v.fixture, v.channel).unwrap_or(0) as f32;
                emit(v.fixture, v.channel, p + (v.value as f32 - p) * a);
            }
            for p in prev {
                if lookup(values, p.fixture, p.channel).is_none() {
                    emit(p.fixture, p.channel, p.value as f32 * (1.0 - a));
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn put(
    out: &mut [[f32; 512]],
    touched: &mut [[bool; 512]],
    fx: &FixtureIndex,
    ch: Option<usize>,
    v: f32,
    htp: bool,
    level: f32,
    gain: f32,
) {
    let Some(ch) = ch else { return };
    let addr = fx.base + ch;
    if addr >= 512 || fx.universe >= out.len() {
        return;
    }
    touched[fx.universe][addr] = true;
    let slot = &mut out[fx.universe][addr];
    if htp {
        *slot = slot.max(v * level * gain);
    } else {
        *slot += (v - *slot) * level;
    }
}

fn write_sample(
    fx: &FixtureIndex,
    out: &mut [[f32; 512]],
    touched: &mut [[bool; 512]],
    s: effects::Sample,
    p: &crate::model::EffectParams,
    level: f32,
    gain: f32,
) {
    let has_rgb = fx.red.is_some() || fx.green.is_some() || fx.blue.is_some();
    let mut rgb = s.rgb;
    if let Some(i) = s.intensity {
        if !fx.dimmers.is_empty() {
            for d in &fx.dimmers {
                put(out, touched, fx, Some(*d), i * 255.0, true, level, gain);
            }
            if rgb.is_none() && has_rgb && p.kind.group() == EffectGroup::Intensity && p.color_a != [255, 255, 255] {
                rgb = Some([p.color_a[0] as f32 / 255.0, p.color_a[1] as f32 / 255.0, p.color_a[2] as f32 / 255.0]);
            }
        } else if has_rgb {
            let base = rgb.unwrap_or([p.color_a[0] as f32 / 255.0, p.color_a[1] as f32 / 255.0, p.color_a[2] as f32 / 255.0]);
            rgb = Some([base[0] * i, base[1] * i, base[2] * i]);
        } else if let Some(w) = fx.white {
            put(out, touched, fx, Some(w), i * 255.0, true, level, gain);
        }
    }
    if let Some(mut c) = rgb {
        if p.use_white && fx.white.is_some() {
            let w = c[0].min(c[1]).min(c[2]);
            c = [c[0] - w, c[1] - w, c[2] - w];
            put(out, touched, fx, fx.white, w * 255.0, true, level, gain);
        }
        put(out, touched, fx, fx.red, c[0] * 255.0, true, level, gain);
        put(out, touched, fx, fx.green, c[1] * 255.0, true, level, gain);
        put(out, touched, fx, fx.blue, c[2] * 255.0, true, level, gain);
    }
    for (v, coarse, fine) in [(s.pan, fx.pan, fx.pan_fine), (s.tilt, fx.tilt, fx.tilt_fine)] {
        if let Some(v) = v {
            let full = (v.clamp(0.0, 1.0) * 65535.0).round();
            let hi = (full / 256.0).floor();
            let lo = full - hi * 256.0;
            if fine.is_some() {
                put(out, touched, fx, coarse, hi, false, level, 1.0);
                put(out, touched, fx, fine, lo, false, level, 1.0);
            } else {
                put(out, touched, fx, coarse, v * 255.0, false, level, 1.0);
            }
        }
    }
}

pub struct Engine {
    pub shared: Arc<Mutex<Shared>>,
    pub input: SharedInput,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Engine {
    pub fn start(project: Arc<Project>) -> (Engine, Receiver<ControlEvent>) {
        let (tx, rx) = channel();
        let mut inputs = InputManager::new(tx);
        let input = inputs.state.clone();
        let mut shared = Shared {
            compiled: None,
            runs: Vec::new(),
            order: 0,
            programmer: Vec::new(),
            grand_master: 1.0,
            blackout: false,
            bpm: project.bpm,
            taps: Vec::new(),
            beat_origin: 0.0,
            intensity: HashMap::new(),
            speed_mul: HashMap::new(),
            output: Vec::new(),
            fps: 0.0,
            rate: 44.0,
            osc_control_port: None,
            sent_packets: 0,
            active_outputs: 0,
            input_packets: 0,
            origin: Instant::now(),
            loopback: Vec::new(),
            rng: 0x2545_F491_4F6C_DD1D ^ crate::diag::now_secs(),
            last_project: None,
            show: None,
            last_cue: None,
        };
        shared.set_project(project);
        let shared = Arc::new(Mutex::new(shared));
        let stop = Arc::new(AtomicBool::new(false));
        let (s2, stop2) = (shared.clone(), stop.clone());
        let thread = std::thread::Builder::new()
            .name("dmx-engine".into())
            .spawn(move || {
                let mut outputs = OutputManager::default();
                let mut next = Instant::now();
                let mut frames = 0u32;
                let mut fps_t = Instant::now();
                while !stop2.load(Ordering::Relaxed) {
                    let (universes, osc_port, rate) = {
                        let s = s2.lock().unwrap_or_else(|e| e.into_inner());
                        let u = s.compiled.as_ref().map(|c| c.project.universes.clone()).unwrap_or_default();
                        (u, s.osc_control_port, s.rate)
                    };
                    outputs.configure(&universes);
                    inputs.configure(&universes, osc_port);
                    let mut ins: Vec<Option<[u8; 512]>> = vec![None; universes.len()];
                    let mut in_packets = 0;
                    if let Ok(st) = inputs.state.lock() {
                        in_packets = st.packets;
                        for (i, u) in universes.iter().enumerate() {
                            if let Some(cfg) = u.input.as_ref().filter(|c| c.enabled && c.passthrough) {
                                if cfg.protocol != crate::model::Protocol::Loopback {
                                    if st.seen.get(i).copied().flatten().is_some() {
                                        ins[i] = st.data.get(i).copied();
                                    }
                                }
                            }
                        }
                    }
                    let frame;
                    let mut loopback;
                    {
                        let mut s = s2.lock().unwrap_or_else(|e| e.into_inner());
                        for (i, u) in universes.iter().enumerate() {
                            if let Some(cfg) = u.input.as_ref().filter(|c| c.enabled && c.passthrough) {
                                if cfg.protocol == crate::model::Protocol::Loopback {
                                    ins[i] = s.loopback.get(cfg.universe as usize).copied();
                                }
                            }
                        }
                        let ok = crate::crash::guard(|| s.tick(&ins));
                        if ok.is_none() {
                            s.recover();
                        }
                        frame = s.output.clone();
                        loopback = std::mem::take(&mut s.loopback);
                    }
                    outputs.send(&frame, &mut loopback);
                    {
                        let mut s = s2.lock().unwrap_or_else(|e| e.into_inner());
                        s.loopback = loopback;
                        s.sent_packets = outputs.sent_packets;
                        s.active_outputs = outputs.active;
                        s.input_packets = in_packets;
                        frames += 1;
                        let el = fps_t.elapsed().as_secs_f32();
                        if el >= 1.0 {
                            s.fps = frames as f32 / el;
                            frames = 0;
                            fps_t = Instant::now();
                        }
                    }
                    let period = Duration::from_secs_f32(1.0 / rate.clamp(10.0, 100.0));
                    next += period;
                    let now = Instant::now();
                    if next > now {
                        std::thread::sleep(next - now);
                    } else {
                        next = now;
                    }
                }
            })
            .expect("engine thread");
        (Engine { shared, input, stop, thread: Some(thread) }, rx)
    }

    pub fn set_project(&self, p: Arc<Project>) {
        if let Ok(mut s) = self.shared.lock() {
            s.set_project(p);
        }
    }

    pub fn with<R>(&self, f: impl FnOnce(&mut Shared) -> R) -> R {
        let mut s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut s)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
pub fn test_shared(project: Project) -> Shared {
    let mut s = Shared {
        compiled: None,
        runs: Vec::new(),
        order: 0,
        programmer: Vec::new(),
        grand_master: 1.0,
        blackout: false,
        bpm: 120.0,
        taps: Vec::new(),
        beat_origin: 0.0,
        intensity: HashMap::new(),
        speed_mul: HashMap::new(),
        output: Vec::new(),
        fps: 0.0,
        rate: 44.0,
        osc_control_port: None,
        sent_packets: 0,
        active_outputs: 0,
        input_packets: 0,
        origin: Instant::now(),
        loopback: Vec::new(),
        rng: 1,
        last_project: None,
        show: None,
        last_cue: None,
    };
    s.set_project(Arc::new(project));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::builtin_library;
    use crate::model::*;

    fn project() -> Project {
        let mut p = Project::default();
        let lib = builtin_library();
        let rgb = lib.iter().find(|d| d.model == "RGB").unwrap();
        let head = lib.iter().find(|d| d.model == "Moving Head Wash RGBW").unwrap();
        p.fixtures.push(Fixture {
            id: 1,
            name: "Par".into(),
            manufacturer: "Generic".into(),
            model: "RGB".into(),
            mode: rgb.modes[1].name.clone(),
            universe: 0,
            address: 1,
            channels: rgb.modes[1].channels.clone(),
        });
        p.fixtures.push(Fixture {
            id: 2,
            name: "Head".into(),
            manufacturer: "Generic".into(),
            model: head.model.clone(),
            mode: head.modes[1].name.clone(),
            universe: 0,
            address: 10,
            channels: head.modes[1].channels.clone(),
        });
        p.functions.push(Function {
            id: 10,
            name: "Red".into(),
            fade_in: 0.0,
            fade_out: 0.0,
            body: FunctionBody::Scene {
                values: vec![SceneValue { fixture: 1, channel: 0, value: 255 }, SceneValue { fixture: 1, channel: 1, value: 200 }],
                palettes: Vec::new(),
            },
        });
        p.functions.push(Function {
            id: 11,
            name: "Dim".into(),
            fade_in: 0.0,
            fade_out: 0.0,
            body: FunctionBody::Scene { values: vec![SceneValue { fixture: 1, channel: 0, value: 100 }], palettes: Vec::new() },
        });
        let mut fx = EffectParams::new(EffectKind::Circle);
        fx.fixtures = vec![2];
        p.functions.push(Function { id: 12, name: "Circle".into(), fade_in: 0.0, fade_out: 0.0, body: FunctionBody::Effect(fx) });
        p
    }

    #[test]
    fn chaser_waits_for_go() {
        let mut p = project();
        let st = |function: u32, go: bool| ChaserStep { function, fade: 0.0, hold: 0.01, note: String::new(), go };
        p.functions.push(Function {
            id: 20,
            name: "Cues".into(),
            fade_in: 0.0,
            fade_out: 0.0,
            body: FunctionBody::Chaser { steps: vec![st(10, false), st(11, true), st(10, false)], order: RunOrder::Loop, bpm_mode: false },
        });
        let mut s = test_shared(p);
        s.step(20, 1);
        s.tick(&[]);
        assert_eq!(s.current_step(20), Some(0));
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.tick(&[]);
        assert_eq!(s.current_step(20), Some(1));
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.tick(&[]);
        assert_eq!(s.current_step(20), Some(1));
        assert!(s.cue_state(20).unwrap().2);
        s.cue_go(1);
        s.tick(&[]);
        assert_eq!(s.current_step(20), Some(2));
        s.cue_go(-1);
        assert_eq!(s.current_step(20), Some(1));
    }

    #[test]
    fn pixel_map_paints_grid() {
        let mut p = project();
        let mut f3 = p.fixtures[0].clone();
        f3.id = 3;
        f3.address = 40;
        p.fixtures.push(f3);
        let mut pm = PixelMapParams::default();
        pm.resize(2, 1);
        pm.cells = vec![Some(1), Some(3)];
        pm.pattern = PixelPattern::Rainbow;
        pm.speed = 0.0;
        p.functions.push(Function { id: 30, name: "PX".into(), fade_in: 0.0, fade_out: 0.0, body: FunctionBody::PixelMap(pm) });
        let mut s = test_shared(p);
        s.start(30);
        s.tick(&[]);
        let a: Vec<u8> = s.output[0][0..4].to_vec();
        let b: Vec<u8> = s.output[0][39..43].to_vec();
        assert!(a.iter().any(|v| *v > 0), "{a:?}");
        assert!(b.iter().any(|v| *v > 0), "{b:?}");
        assert_ne!(a, b);
    }

    #[test]
    fn scene_and_htp() {
        let mut s = test_shared(project());
        s.start(10);
        s.start(11);
        s.tick(&[]);
        assert_eq!(s.output[0][0], 255);
        assert_eq!(s.output[0][1], 200);
        s.stop(10);
        s.tick(&[]);
        assert_eq!(s.output[0][0], 100);
        assert_eq!(s.output[0][1], 0);
    }

    #[test]
    fn grand_master_blackout_programmer() {
        let mut s = test_shared(project());
        s.start(10);
        s.grand_master = 0.5;
        s.tick(&[]);
        assert_eq!(s.output[0][0], 128);
        s.set_programmer(0, 300, Some(42));
        s.blackout = true;
        s.tick(&[]);
        assert_eq!(s.output[0][0], 0);
        assert_eq!(s.output[0][300], 0);
        s.blackout = false;
        s.grand_master = 1.0;
        s.tick(&[]);
        assert_eq!(s.output[0][300], 42);
    }

    #[test]
    fn effect_writes_16bit_position() {
        let mut s = test_shared(project());
        s.start(12);
        s.tick(&[]);
        let pan = s.output[0][9] as u32 * 256 + s.output[0][10] as u32;
        assert!(pan > 40000 && pan < 50000, "pan {pan}");
    }

    #[test]
    fn effects_stay_visible() {
        let mut p = project();
        let head = p.fixtures.iter().find(|f| f.id == 2).unwrap().clone();
        let base = head.address as usize - 1;
        let idx = |k: ChannelKind| base + head.channels.iter().position(|c| c.kind == k).unwrap();
        let mut chase = EffectParams::new(EffectKind::Pulse);
        chase.fixtures = vec![1];
        p.functions.push(Function { id: 13, name: "Pulse".into(), fade_in: 0.0, fade_out: 0.0, body: FunctionBody::Effect(chase) });
        let mut s = test_shared(p);
        s.start(12);
        s.tick(&[]);
        assert_eq!(s.output[0][idx(ChannelKind::Dimmer)], 255);
        assert_eq!(s.output[0][idx(ChannelKind::Red)], 255);
        assert_eq!(s.output[0][idx(ChannelKind::Blue)], 255);
        s.set_programmer(0, idx(ChannelKind::Dimmer), Some(0));
        s.tick(&[]);
        assert_eq!(s.output[0][idx(ChannelKind::Dimmer)], 0);
        s.stop(12);
        s.start(10);
        s.start(13);
        s.tick(&[]);
        assert_eq!(s.output[0][1], 200);
        assert_eq!(s.output[0][2], 0);
    }

    #[test]
    fn show_plays_clips() {
        let mut p = project();
        p.shows.push(Show {
            id: 50,
            name: "Show".into(),
            length: 60.0,
            tracks: vec![Track {
                name: "T".into(),
                mute: false,
                lock: false,
                clips: vec![Clip { id: 51, function: 10, start: 5.0, duration: 10.0, fade_in: 2.0, fade_out: 0.0, color: None }],
            }],
            audio: None,
        });
        let mut s = test_shared(p);
        s.show_seek(50, 1.0);
        s.tick(&[]);
        assert_eq!(s.output[0][0], 0);
        s.show_seek(50, 6.0);
        s.tick(&[]);
        assert!(s.output[0][0] > 100 && s.output[0][0] < 160, "{}", s.output[0][0]);
        s.show_seek(50, 10.0);
        s.tick(&[]);
        assert_eq!(s.output[0][0], 255);
        s.show_seek(50, 20.0);
        s.tick(&[]);
        assert_eq!(s.output[0][0], 0);
        s.show_seek(50, 10.0);
        s.stop_all();
        s.tick(&[]);
        assert_eq!(s.output[0][0], 0);
    }

    #[test]
    fn tap_tempo() {
        let mut s = test_shared(project());
        s.taps = vec![0.0, 0.5, 1.0];
        s.origin = Instant::now() - Duration::from_millis(1500);
        s.tap();
        assert!((s.bpm - 120.0).abs() < 3.0, "bpm {}", s.bpm);
    }
}
