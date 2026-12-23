use crate::fixtures::{ChannelDef, ChannelKind};
use crate::model::*;
use glam::{EulerRot, Mat3, Quat, Vec3};
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const FILE_EXT: &str = "nmdxunity";
pub const SCRIPT: &str = include_str!("../assets/unity/NyrexMagicDmxExport.cs");
pub const SCRIPT_NAME: &str = "NyrexMagicDmxExport.cs";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Light {
    pub name: String,
    pub prefab: String,
    pub kind: String,
    pub size: u16,
    pub channels: Vec<String>,
    pub channel: i64,
    pub universe: i64,
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub pan: f32,
    pub tilt: f32,
    pub pan_offset: f32,
    pub tilt_offset: f32,
    pub invert_pan: bool,
    pub invert_tilt: bool,
    pub cone: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            name: String::new(),
            prefab: String::new(),
            kind: String::new(),
            size: 0,
            channels: Vec::new(),
            channel: 1,
            universe: 1,
            pos: [0.0; 3],
            rot: [0.0, 0.0, 0.0, 1.0],
            pan: 180.0,
            tilt: -180.0,
            pan_offset: 0.0,
            tilt_offset: 90.0,
            invert_pan: false,
            invert_tilt: false,
            cone: 2.5,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct File {
    format: String,
    version: u32,
    pub scene: String,
    #[serde(default)]
    model: String,
    pub lights: Vec<Light>,
    #[serde(skip)]
    pub model_path: Option<PathBuf>,
}

pub fn load(path: &Path) -> Result<File, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut f: File = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if f.format != "nyrex-unity-stage" {
        return Err("this is not a Magic DMX export from Unity".into());
    }
    if f.version > 1 {
        return Err("the file was written by a newer export script, please update the program".into());
    }
    let name = crate::session::rights::file_name(&f.model);
    f.model_path = path.parent().map(|d| d.join(name)).filter(|p| !f.model.is_empty() && p.is_file());
    Ok(f)
}

fn channel_kind(name: &str) -> ChannelKind {
    match name.trim().to_ascii_lowercase().as_str() {
        "pan" => ChannelKind::Pan,
        "fine pan" | "pan fine" => ChannelKind::PanFine,
        "tilt" => ChannelKind::Tilt,
        "fine tilt" | "tilt fine" => ChannelKind::TiltFine,
        "zoom" | "width" | "flatness" | "length" | "beam thickness" => ChannelKind::Beam,
        "dimmer" | "intensity" => ChannelKind::Dimmer,
        "strobe" => ChannelKind::Shutter,
        "red" => ChannelKind::Red,
        "green" => ChannelKind::Green,
        "blue" => ChannelKind::Blue,
        "white" => ChannelKind::White,
        "gobo select" | "gobo" => ChannelKind::Gobo,
        "gobo spin" | "spin speed" | "movement speed" => ChannelKind::Speed,
        "beam count" => ChannelKind::Effect,
        _ => ChannelKind::Generic,
    }
}

const MOVER: [&str; 13] =
    ["Pan", "Pan fine", "Tilt", "Tilt fine", "Zoom", "Dimmer", "Strobe", "Red", "Green", "Blue", "Gobo spin", "Gobo", "Movement speed"];
const FIVE: [&str; 5] = ["Dimmer", "Red", "Green", "Blue", "Strobe"];

fn has(l: &Light, words: &[&str]) -> bool {
    let text = format!("{} {} {}", l.prefab, l.kind, l.name).to_ascii_lowercase();
    words.iter().any(|w| text.contains(w))
}

pub fn is_mover(l: &Light) -> bool {
    has(l, &["mover", "spotlight", "washlight", "moving"])
}

fn definition(l: &Light) -> (String, Vec<ChannelDef>) {
    let named = |v: &[&str]| v.iter().map(|n| ChannelDef::new(n, channel_kind(n))).collect::<Vec<_>>();
    let from_file = || l.channels.iter().map(|n| ChannelDef::new(n, channel_kind(n))).collect::<Vec<_>>();
    if has(l, &["laser"]) && l.channels.len() > 1 {
        return ("VRSL Laser".into(), from_file());
    }
    if is_mover(l) {
        return ("VRSL Moving Head".into(), named(&MOVER));
    }
    match (l.size, l.channels.len()) {
        (1, _) => ("VRSL Flasher".into(), named(&FIVE[..1])),
        (5, _) => ("VRSL Static Light".into(), named(&FIVE)),
        (0, n) if n > 0 && l.channels != ["Unknown"] => {
            (format!("VRSL {}", if l.kind.is_empty() { "Light" } else { &l.kind }), from_file())
        }
        (n, d) if n > 13 && d == n as usize => (format!("VRSL {}", l.kind), from_file()),
        (n, _) if n > 13 => ("VRSL Light".into(), crate::fixtures::generic_channels(n)),
        _ => {
            let mut c = named(&MOVER);
            for i in [0usize, 1, 2, 3, 4, 10, 11, 12] {
                c[i] = ChannelDef::new("Unused", ChannelKind::Generic);
            }
            ("VRSL Static Light".into(), c)
        }
    }
}

pub fn place(l: &Light) -> StagePlace {
    let q = Quat::from_xyzw(l.rot[0], l.rot[1], l.rot[2], l.rot[3]);
    let turn = Mat3::from_quat(if q.length_squared() > 0.01 { q.normalize() } else { Quat::IDENTITY });
    let mirror = Mat3::from_diagonal(Vec3::new(-1.0, 1.0, 1.0));
    let mut out = StagePlace { pos: [-l.pos[0], l.pos[1], l.pos[2]].map(|v| (v * 1000.0).round() / 1000.0), ..Default::default() };
    let r = if is_mover(l) {
        let sp = if l.invert_pan { -1.0 } else { 1.0 };
        let st = if l.invert_tilt { -1.0 } else { 1.0 };
        out.invert_pan = sp * l.pan > 0.0;
        out.invert_tilt = st * l.tilt < 0.0;
        out.tilt_offset = st * l.tilt_offset - 90.0;
        let axes = Mat3::from_cols(Vec3::X, Vec3::Z, Vec3::NEG_Y);
        mirror * turn * axes * mirror * Mat3::from_rotation_y(-(sp * l.pan_offset).to_radians())
    } else {
        mirror * turn * mirror
    };
    out.hanging = (r * Vec3::Y).y < 0.0;
    let r = if out.hanging { r * Mat3::from_rotation_x(-std::f32::consts::PI) } else { r };
    let (a, b, c) = r.to_euler(EulerRot::YXZ);
    out.rot = [a, b, c].map(|v| (v.to_degrees() * 100.0).round() / 100.0);
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub new: usize,
    pub known: usize,
    pub copies: usize,
    pub skipped: usize,
}

fn address(l: &Light) -> Option<(usize, u16)> {
    let u = usize::try_from(l.universe - 1).ok().filter(|u| *u < 64)?;
    let c = u16::try_from(l.channel).ok().filter(|c| (1..=512).contains(c))?;
    Some((u, c))
}

pub fn apply(p: &mut Project, f: &File, with_model: bool) -> Plan {
    let mut plan = Plan::default();
    let mut done: Vec<u32> = Vec::new();
    for l in &f.lights {
        let Some((universe, addr)) = address(l) else {
            plan.skipped += 1;
            continue;
        };
        let (model, channels) = definition(l);
        if addr as usize + channels.len() > 513 {
            plan.skipped += 1;
            continue;
        }
        while p.universes.len() <= universe {
            let n = p.universes.len();
            let outputs = p
                .universes
                .first()
                .map(|u| u.outputs.iter().cloned().map(|o| OutputCfg { universe: o.universe + n as u16, ..o }).collect())
                .unwrap_or_else(|| vec![OutputCfg::artnet_local(n as u16)]);
            p.universes.push(Universe { name: format!("Universe {}", n + 1), outputs, input: None });
        }
        let at = place(l);
        let id = match p.fixtures.iter().find(|x| x.universe == universe && x.address == addr) {
            Some(x) if done.contains(&x.id) => {
                if let Some(s) = p.stage.fixtures.iter_mut().find(|s| s.fixture == x.id) {
                    s.copies.push(at);
                }
                plan.copies += 1;
                continue;
            }
            Some(x) => {
                plan.known += 1;
                x.id
            }
            None => {
                plan.new += 1;
                let id = p.alloc_id();
                let name = unique(p, if l.name.trim().is_empty() { &model } else { l.name.trim() });
                p.fixtures.push(Fixture {
                    id,
                    name,
                    manufacturer: "VRSL".into(),
                    model,
                    mode: format!("{} Channel", channels.len()),
                    universe,
                    address: addr,
                    channels,
                });
                id
            }
        };
        done.push(id);
        p.stage.fixtures.retain(|s| s.fixture != id);
        let mover = is_mover(l);
        p.stage.fixtures.push(StageFixture {
            rot: at.rot,
            hanging: at.hanging,
            invert_pan: at.invert_pan,
            invert_tilt: at.invert_tilt,
            tilt_offset: at.tilt_offset,
            pan_range: l.pan.abs().clamp(90.0, 720.0),
            tilt_range: l.tilt.abs().clamp(90.0, 360.0),
            beam: if mover { (l.cone * 5.0).clamp(4.0, 50.0) } else { 45.0 },
            ..StageFixture::at(id, at.pos)
        });
    }
    if let Some(m) = f.model_path.as_ref().filter(|_| with_model) {
        p.stage.model =
            Some(StageModel { path: m.to_string_lossy().to_string(), scale: 1.0, offset: [0.0; 3], rotation: 0.0, brightness: 1.0 });
        p.stage.camera = None;
    }
    plan
}

fn unique(p: &Project, name: &str) -> String {
    let base: String = name.chars().take(48).collect();
    let taken = |n: &str| p.fixtures.iter().any(|f| f.name == n);
    if !taken(&base) {
        return base;
    }
    (2..).map(|i| format!("{base} {i}")).find(|n| !taken(n)).unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vrsl_direction(l: &Light, pan: f32, tilt: f32) -> Vec3 {
        let sp = if l.invert_pan { -1.0 } else { 1.0 };
        let st = if l.invert_tilt { -1.0 } else { 1.0 };
        let (mp, mt) = (l.pan / 2.0, l.tilt / 2.0);
        let y = (sp * (l.pan_offset + mp * 2.0 * pan - mp)).to_radians();
        let x = (st * (l.tilt_offset + mt * 2.0 * tilt - mt)).to_radians();
        let ry = Mat3::from_cols(Vec3::new(y.cos(), y.sin(), 0.0), Vec3::new(-y.sin(), y.cos(), 0.0), Vec3::Z);
        let rx = Mat3::from_cols(Vec3::X, Vec3::new(0.0, x.cos(), x.sin()), Vec3::new(0.0, -x.sin(), x.cos()));
        let q = Quat::from_xyzw(l.rot[0], l.rot[1], l.rot[2], l.rot[3]).normalize();
        let w = q * (ry * rx * Vec3::Y);
        Vec3::new(-w.x, w.y, w.z)
    }

    #[test]
    fn movers_point_where_vrsl_points() {
        let rots = [[0.7071068, 0.0, 0.0, 0.7071068], [0.0, 0.0, 0.0, 1.0], [0.3, -0.5, 0.2, 0.79], [-0.7071068, 0.0, 0.0, 0.7071068]];
        for rot in rots {
            for (ip, it, po, to) in
                [(false, false, 0.0, 90.0), (true, false, 30.0, 90.0), (false, true, 0.0, 90.0), (true, true, -45.0, 70.0)]
            {
                let l = Light {
                    prefab: "VRSL-DMX-Mover-Spotlight-H-13CH".into(),
                    rot,
                    invert_pan: ip,
                    invert_tilt: it,
                    pan_offset: po,
                    tilt_offset: to,
                    ..Default::default()
                };
                let s = place(&l);
                let f = StageFixture {
                    rot: s.rot,
                    hanging: s.hanging,
                    invert_pan: s.invert_pan,
                    invert_tilt: s.invert_tilt,
                    tilt_offset: s.tilt_offset,
                    pan_range: 180.0,
                    tilt_range: 180.0,
                    ..StageFixture::at(1, s.pos)
                };
                for pan in [0.0f32, 0.2, 0.5, 0.9] {
                    for tilt in [0.0f32, 0.35, 0.5, 1.0] {
                        let want = vrsl_direction(&l, pan, tilt);
                        let got = f.beam_dir(pan, tilt);
                        assert!((want - got).length() < 0.003, "{rot:?} {ip} {it}: {want} {got}");
                    }
                }
            }
        }
    }

    #[test]
    fn prefab_mover_shines_down() {
        let l = Light { prefab: "VRSL-DMX-Mover-Spotlight-H-13CH".into(), rot: [0.7071068, 0.0, 0.0, 0.7071068], ..Default::default() };
        assert!((vrsl_direction(&l, 0.5, 0.5) - Vec3::NEG_Y).length() < 0.001);
        assert!(place(&l).hanging);
    }

    #[test]
    fn import_patches_places_and_groups() {
        let mut p = Project::default();
        let mover = |name: &str, channel, x| Light {
            name: name.into(),
            prefab: "VRSL-DMX-Mover-Spotlight-H-13CH".into(),
            size: 13,
            channel,
            universe: 2,
            pos: [x, 4.0, 1.0],
            ..Default::default()
        };
        let f = File {
            format: String::new(),
            version: 1,
            scene: "Club".into(),
            model: String::new(),
            lights: vec![
                mover("Mover", 1, 1.0),
                mover("Mover", 14, 2.0),
                mover("Mover (1)", 1, -1.0),
                Light {
                    name: "Par".into(),
                    prefab: "VRSL-DMX-Static-ParLight-H-5CH".into(),
                    size: 5,
                    channel: 40,
                    universe: 6,
                    ..Default::default()
                },
                Light { channel: 508, prefab: "Mover".into(), ..Default::default() },
            ],
            model_path: None,
        };
        let plan = apply(&mut p, &f, true);
        assert_eq!(plan, Plan { new: 3, known: 0, copies: 1, skipped: 1 });
        assert_eq!(p.universes.len(), 6);
        assert_eq!(
            p.fixtures.iter().map(|f| (f.name.as_str(), f.universe, f.address, f.channels.len())).collect::<Vec<_>>(),
            [("Mover", 1, 1, 13), ("Mover 2", 1, 14, 13), ("Par", 5, 40, 5)]
        );
        assert_eq!(p.stage.fixtures[0].copies.len(), 1);
        assert_eq!(p.stage.fixtures[0].pos, [-1.0, 4.0, 1.0]);
        let again = apply(&mut p, &f, false);
        assert_eq!(again, Plan { new: 0, known: 3, copies: 1, skipped: 1 });
        assert_eq!((p.fixtures.len(), p.stage.fixtures[0].copies.len()), (3, 0).max((3, p.stage.fixtures[0].copies.len())));
        assert!(p.stage.fixtures.iter().map(|s| s.copies.len()).sum::<usize>() == 1);
    }
}
