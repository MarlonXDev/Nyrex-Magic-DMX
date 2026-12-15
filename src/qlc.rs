use crate::fixtures::{generic_channels, Capability, ChannelDef, ChannelKind, FixtureDef, FixtureMode};
use crate::model::*;
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub struct ImportReport {
    pub imported: Vec<String>,
    pub warnings: Vec<String>,
}

fn doc(text: &str) -> Result<Document<'_>, String> {
    Document::parse_with_options(text, ParsingOptions { allow_dtd: true, ..Default::default() }).map_err(|e| e.to_string())
}

fn child<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    n.children().find(|c| c.is_element() && c.tag_name().name() == name)
}

fn children<'a, 'i: 'a>(n: Node<'a, 'i>, name: &'a str) -> impl Iterator<Item = Node<'a, 'i>> + 'a {
    n.children().filter(move |c| c.is_element() && c.tag_name().name() == name)
}

fn text(n: Option<Node>) -> String {
    n.and_then(|n| n.text()).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn attr<T: std::str::FromStr>(n: Node, name: &str) -> Option<T> {
    n.attribute(name).and_then(|v| v.trim().parse().ok())
}

fn kind_from_preset(p: &str) -> ChannelKind {
    use ChannelKind::*;
    if p.ends_with("Fine") && !p.starts_with("Position") {
        return Generic;
    }
    match p {
        "IntensityMasterDimmer" | "IntensityDimmer" => Dimmer,
        "IntensityRed" => Red,
        "IntensityGreen" => Green,
        "IntensityBlue" => Blue,
        "IntensityWhite" => White,
        "IntensityAmber" => Amber,
        "IntensityUV" => Uv,
        "IntensityLime" => Lime,
        "IntensityCyan" => Cyan,
        "IntensityMagenta" => Magenta,
        "IntensityYellow" => Yellow,
        "PositionPan" | "PositionXAxis" => Pan,
        "PositionPanFine" => PanFine,
        "PositionTilt" | "PositionYAxis" => Tilt,
        "PositionTiltFine" => TiltFine,
        _ if p.starts_with("Speed") => Speed,
        _ if p.starts_with("Shutter") => Shutter,
        _ if p.starts_with("Color") => ColorWheel,
        _ if p.starts_with("Gobo") => Gobo,
        _ if p.starts_with("Prism") => Prism,
        _ if p.starts_with("Beam") => Beam,
        _ => Generic,
    }
}

fn kind_from_group(group: &str, byte: u8, colour: &str, name: &str) -> ChannelKind {
    use ChannelKind::*;
    let lname = name.to_ascii_lowercase();
    match group {
        "Intensity" => match colour {
            "Red" => Red,
            "Green" => Green,
            "Blue" => Blue,
            "White" => White,
            "Amber" => Amber,
            "UV" => Uv,
            "Lime" => Lime,
            "Cyan" => Cyan,
            "Magenta" => Magenta,
            "Yellow" => Yellow,
            _ => {
                if lname.contains("red") {
                    Red
                } else if lname.contains("green") {
                    Green
                } else if lname.contains("blue") {
                    Blue
                } else if lname.contains("white") {
                    White
                } else if lname.contains("amber") {
                    Amber
                } else if lname.contains("uv") {
                    Uv
                } else if byte == 1 || lname.contains("fine") {
                    Generic
                } else {
                    Dimmer
                }
            }
        },
        "Pan" => {
            if byte == 1 {
                PanFine
            } else {
                Pan
            }
        }
        "Tilt" => {
            if byte == 1 {
                TiltFine
            } else {
                Tilt
            }
        }
        "Colour" => ColorWheel,
        "Gobo" => Gobo,
        "Speed" => Speed,
        "Shutter" => Shutter,
        "Prism" => Prism,
        "Beam" => Beam,
        "Effect" => Effect,
        "Maintenance" => Maintenance,
        _ => Generic,
    }
}

pub fn parse_qxf(text: &str, source: &str) -> Result<FixtureDef, String> {
    let d = doc(text)?;
    let root = d.root_element();
    if root.tag_name().name() != "FixtureDefinition" {
        return Err("not a QLC+ fixture definition".into());
    }
    let manufacturer = text_of(root, "Manufacturer");
    let model = text_of(root, "Model");
    let kind = text_of(root, "Type");
    let mut chans: HashMap<String, ChannelDef> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for c in children(root, "Channel") {
        let name = c.attribute("Name").unwrap_or("Channel").to_string();
        let mut k = c.attribute("Preset").map(kind_from_preset).unwrap_or(ChannelKind::Generic);
        let default = attr::<u8>(c, "Default").unwrap_or(0);
        if c.attribute("Preset").is_none() {
            if let Some(g) = child(c, "Group") {
                let byte = attr::<u8>(g, "Byte").unwrap_or(0);
                k = kind_from_group(g.text().unwrap_or("").trim(), byte, &text_of(c, "Colour"), &name);
            }
        }
        let caps = children(c, "Capability")
            .filter_map(|cap| {
                Some(Capability { min: attr(cap, "Min")?, max: attr(cap, "Max")?, name: cap.text().unwrap_or("").trim().to_string() })
            })
            .collect();
        order.push(name.clone());
        chans.insert(name.clone(), ChannelDef { name, kind: k, default, capabilities: caps });
    }
    let mut modes = Vec::new();
    for m in children(root, "Mode") {
        let mut list: Vec<(u32, String)> =
            children(m, "Channel").map(|c| (attr::<u32>(c, "Number").unwrap_or(0), c.text().unwrap_or("").trim().to_string())).collect();
        list.sort_by_key(|x| x.0);
        let channels = list
            .into_iter()
            .map(|(_, n)| chans.get(&n).cloned().unwrap_or_else(|| ChannelDef::new(&n, ChannelKind::Generic)))
            .collect::<Vec<_>>();
        modes.push(FixtureMode { name: m.attribute("Name").unwrap_or("Mode").to_string(), channels });
    }
    if modes.is_empty() {
        let channels = order.iter().filter_map(|n| chans.get(n).cloned()).collect();
        modes.push(FixtureMode { name: "Default".into(), channels });
    }
    Ok(FixtureDef { manufacturer, model, kind, modes, source: source.to_string() })
}

fn text_of(n: Node, name: &str) -> String {
    text(child(n, name))
}

pub fn scan_qxf_dirs(dirs: &[PathBuf]) -> Vec<(String, String, PathBuf)> {
    let mut out = Vec::new();
    for d in dirs {
        walk(d, &mut out, 0);
    }
    out
}

fn walk(dir: &Path, out: &mut Vec<(String, String, PathBuf)>, depth: u8) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out, depth + 1);
        } else if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("qxf")).unwrap_or(false) {
            if let Ok(t) = std::fs::read_to_string(&p) {
                let m = between(&t, "<Manufacturer>", "</Manufacturer>");
                let mo = between(&t, "<Model>", "</Model>");
                if let (Some(m), Some(mo)) = (m, mo) {
                    out.push((unescape(m), unescape(mo), p));
                }
            }
        }
    }
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)? + i;
    Some(s[i..j].trim())
}

fn unescape(s: &str) -> String {
    s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'")
}

fn argb(v: &str) -> Option<[u8; 3]> {
    let n: u64 = v.trim().parse().ok()?;
    Some([((n >> 16) & 0xff) as u8, ((n >> 8) & 0xff) as u8, (n & 0xff) as u8])
}

fn guess_broadcast(ip: &str) -> String {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 || ip == "127.0.0.1" {
        return ip.to_string();
    }
    match parts[0] {
        "2" | "10" => format!("{}.255.255.255", parts[0]),
        "169" if parts[1] == "254" => "169.254.255.255".into(),
        _ => format!("{}.{}.{}.255", parts[0], parts[1], parts[2]),
    }
}

fn params(n: Node) -> HashMap<String, String> {
    child(n, "PluginParameters")
        .map(|p| p.attributes().map(|a| (a.name().to_string(), a.value().to_string())).collect())
        .unwrap_or_default()
}

fn ms(n: Option<Node>, name: &str) -> Option<f64> {
    let v: f64 = n?.attribute(name)?.trim().parse().ok()?;
    Some(v)
}

const INFINITE: f64 = 4294967294.0;

fn secs(v: f64) -> f32 {
    if v >= INFINITE {
        0.0
    } else {
        (v / 1000.0) as f32
    }
}

pub fn import_workspace(text: &str, lookup: &dyn Fn(&str, &str) -> Option<FixtureDef>) -> Result<(Project, ImportReport), String> {
    let d = doc(text)?;
    let root = d.root_element();
    if root.tag_name().name() != "Workspace" {
        return Err("not a QLC+ workspace (.qxw)".into());
    }
    let engine = child(root, "Engine").ok_or("workspace has no Engine section")?;
    let mut rep = ImportReport::default();
    let mut p = Project { universes: Vec::new(), hotkeys: Project::default().hotkeys, ..Project::default() };
    p.console.pages.clear();
    p.name = "Imported from QLC+".into();

    let mut uni_nodes: Vec<(usize, Node)> = Vec::new();
    if let Some(io) = child(engine, "InputOutputMap") {
        for u in children(io, "Universe") {
            uni_nodes.push((attr::<usize>(u, "ID").unwrap_or(uni_nodes.len()), u));
        }
        if let Some(bg) = child(io, "BeatGenerator") {
            if let Some(b) = attr::<f32>(bg, "BPM").filter(|b| *b > 0.0) {
                p.bpm = b;
            }
        }
    }
    let fixture_nodes: Vec<Node> = children(engine, "Fixture").collect();
    let max_fixture_uni = fixture_nodes.iter().map(|f| text_of(*f, "Universe").parse::<usize>().unwrap_or(0)).max();
    let count = uni_nodes.iter().map(|(id, _)| id + 1).chain(max_fixture_uni.map(|m| m + 1)).max().unwrap_or(1).max(1).min(64);
    for i in 0..count {
        p.universes.push(Universe { name: format!("Universe {}", i + 1), outputs: Vec::new(), input: None });
    }
    for (id, u) in &uni_nodes {
        if *id >= count {
            continue;
        }
        let uid = *id as u16;
        if let Some(n) = u.attribute("Name").filter(|s| !s.is_empty()) {
            p.universes[*id].name = n.to_string();
        }
        for o in children(*u, "Output") {
            let plugin = o.attribute("Plugin").unwrap_or("");
            let ip = o.attribute("UID").unwrap_or("127.0.0.1").to_string();
            let pr = params(o);
            let out = match plugin {
                "ArtNet" => {
                    let mut c = OutputCfg::default_for(Protocol::ArtNet, uid);
                    c.interface = if ip.parse::<std::net::Ipv4Addr>().is_ok() { ip.clone() } else { "0.0.0.0".into() };
                    c.target = pr.get("outputIP").cloned().unwrap_or_else(|| guess_broadcast(&ip));
                    c.universe = pr.get("outputUni").and_then(|v| v.parse().ok()).unwrap_or(uid);
                    Some(c)
                }
                "E1.31" => {
                    let mut c = OutputCfg::default_for(Protocol::Sacn, uid);
                    c.interface = ip.clone();
                    c.multicast = pr.get("multicast").map(|v| v != "0" && v != "false").unwrap_or(true);
                    c.target = pr.get("ucastIP").cloned().unwrap_or_else(|| ip.clone());
                    c.port = pr.get("ucastPort").and_then(|v| v.parse().ok()).unwrap_or(5568);
                    c.universe = pr.get("universe").and_then(|v| v.parse().ok()).unwrap_or(uid + 1);
                    c.priority = pr.get("priority").and_then(|v| v.parse().ok()).unwrap_or(100);
                    Some(c)
                }
                "OSC" => {
                    let mut c = OutputCfg::default_for(Protocol::Osc, uid);
                    c.target = pr.get("outputIP").cloned().unwrap_or_else(|| "127.0.0.1".into());
                    c.port = pr.get("outputPort").and_then(|v| v.parse().ok()).unwrap_or(9000 + uid);
                    Some(c)
                }
                "MIDI" => {
                    rep.warnings.push(format!("Universe {}: MIDI output imported, pick the MIDI device in Inputs/Outputs", id + 1));
                    let mut c = OutputCfg::default_for(Protocol::Midi, uid);
                    c.enabled = false;
                    Some(c)
                }
                "Loopback" => {
                    let mut c = OutputCfg::default_for(Protocol::Loopback, uid);
                    c.universe = attr::<u16>(o, "Line").unwrap_or(0);
                    Some(c)
                }
                "" | "None" => None,
                other => {
                    rep.warnings.push(format!("Universe {}: output plugin '{other}' is not supported and was skipped", id + 1));
                    None
                }
            };
            if let Some(c) = out {
                rep.imported.push(format!("Universe {}: {}", id + 1, c.summary()));
                p.universes[*id].outputs.push(c);
            }
        }
        if let Some(i) = child(*u, "Input") {
            let plugin = i.attribute("Plugin").unwrap_or("");
            let pr = params(i);
            let ip = i.attribute("UID").unwrap_or("0.0.0.0").to_string();
            let proto = match plugin {
                "ArtNet" => Some(Protocol::ArtNet),
                "E1.31" => Some(Protocol::Sacn),
                "OSC" => Some(Protocol::Osc),
                "Loopback" => Some(Protocol::Loopback),
                "MIDI" => {
                    rep.warnings.push(format!("Universe {}: MIDI input imported, pick the MIDI device in Inputs/Outputs", id + 1));
                    Some(Protocol::Midi)
                }
                "" | "None" => None,
                other => {
                    rep.warnings.push(format!("Universe {}: input plugin '{other}' is not supported", id + 1));
                    None
                }
            };
            if let Some(proto) = proto {
                let mut c = InputCfg::default_for(proto, uid);
                c.interface = if proto == Protocol::Loopback { String::new() } else { ip.clone() };
                c.passthrough = u.attribute("Passthrough").map(|v| v != "False" && v != "false").unwrap_or(false);
                match proto {
                    Protocol::ArtNet => c.universe = pr.get("inputUni").and_then(|v| v.parse().ok()).unwrap_or(uid),
                    Protocol::Sacn => c.universe = pr.get("universe").and_then(|v| v.parse().ok()).unwrap_or(uid + 1),
                    Protocol::Osc => c.port = pr.get("inputPort").and_then(|v| v.parse().ok()).unwrap_or(7700 + uid),
                    Protocol::Loopback => c.universe = attr::<u16>(i, "Line").unwrap_or(0),
                    Protocol::Midi => c.universe = 0,
                }
                c.enabled = true;
                if proto == Protocol::Midi {
                    c.enabled = false;
                }
                if proto == Protocol::ArtNet {
                    c.enabled = false;
                    rep.warnings.push(format!(
                        "Universe {}: Art-Net input was imported but switched off, so it does not take port 6454 away from HNode. Turn it on in Inputs/Outputs if you need it.",
                        id + 1
                    ));
                }
                p.universes[*id].input = Some(c);
            }
        }
    }
    if uni_nodes.is_empty() {
        p.universes[0].outputs.push(OutputCfg::artnet_local(0));
        rep.warnings.push("The workspace has no output patch (older QLC+ file). Universe 1 was set to Art-Net 127.0.0.1.".into());
    }

    let mut fix_map: HashMap<u32, u32> = HashMap::new();
    let mut missing: Vec<String> = Vec::new();
    for f in &fixture_nodes {
        let qid: u32 = text_of(*f, "ID").parse().unwrap_or(0);
        let manufacturer = text_of(*f, "Manufacturer");
        let model = text_of(*f, "Model");
        let mode = text_of(*f, "Mode");
        let nch: u16 = text_of(*f, "Channels").parse().unwrap_or(1).max(1);
        let universe: usize = text_of(*f, "Universe").parse().unwrap_or(0);
        let address: u16 = text_of(*f, "Address").parse::<u16>().unwrap_or(0) + 1;
        let mut channels = None;
        if let Some(def) = lookup(&manufacturer, &model) {
            let m = def.modes.iter().find(|m| m.name == mode).or_else(|| def.modes.iter().find(|m| m.channels.len() == nch as usize));
            if let Some(m) = m {
                channels = Some(m.channels.clone());
            }
        }
        let channels = match channels {
            Some(c) => c,
            None => {
                if manufacturer == "Generic" && (model == "Generic" || model.contains("Dimmer")) {
                    (1..=nch).map(|i| ChannelDef::new(&format!("Dimmer {i}"), ChannelKind::Dimmer)).collect()
                } else {
                    let key = format!("{manufacturer} {model} ({mode})");
                    if !missing.contains(&key) {
                        missing.push(key);
                    }
                    generic_channels(nch)
                }
            }
        };
        let id = p.alloc_id();
        fix_map.insert(qid, id);
        p.fixtures.push(Fixture {
            id,
            name: text_of(*f, "Name"),
            manufacturer,
            model,
            mode,
            universe: universe.min(count - 1),
            address,
            channels,
        });
    }
    rep.imported.push(format!("{} fixtures", p.fixtures.len()));
    for m in missing {
        rep.warnings.push(format!("Fixture definition not found, generic channels used: {m}"));
    }

    let mut groups: HashMap<u32, Vec<u32>> = HashMap::new();
    for g in children(engine, "FixtureGroup") {
        let gid: u32 = attr(g, "ID").unwrap_or(0);
        let mut heads: Vec<(i32, i32, u32)> = children(g, "Head")
            .filter_map(|h| {
                let fx: u32 = attr(h, "Fixture")?;
                Some((attr(h, "Y").unwrap_or(0), attr(h, "X").unwrap_or(0), *fix_map.get(&fx)?))
            })
            .collect();
        heads.sort();
        let mut list = Vec::new();
        for (_, _, f) in heads {
            if !list.contains(&f) {
                list.push(f);
            }
        }
        groups.insert(gid, list);
    }

    let fnodes: Vec<Node> = children(engine, "Function").collect();
    let mut fn_map: HashMap<u32, u32> = HashMap::new();
    for f in &fnodes {
        if let Some(qid) = attr::<u32>(*f, "ID") {
            let id = p.alloc_id();
            fn_map.insert(qid, id);
        }
    }
    let fades: HashMap<u32, (f32, f32)> = fnodes
        .iter()
        .filter_map(|f| {
            let s = child(*f, "Speed");
            Some((attr::<u32>(*f, "ID")?, (secs(ms(s, "FadeIn").unwrap_or(0.0)), secs(ms(s, "FadeOut").unwrap_or(0.0)))))
        })
        .collect();
    let mut skipped: HashMap<String, u32> = HashMap::new();
    let mut extra_scenes: Vec<Function> = Vec::new();
    for f in &fnodes {
        let Some(qid) = attr::<u32>(*f, "ID") else { continue };
        let id = fn_map[&qid];
        let ftype = f.attribute("Type").unwrap_or("");
        let name = f.attribute("Name").unwrap_or("Function").to_string();
        let speed = child(*f, "Speed");
        let fade_in = secs(ms(speed, "FadeIn").unwrap_or(0.0));
        let fade_out = secs(ms(speed, "FadeOut").unwrap_or(0.0));
        let beats = text_of(*f, "Tempo") == "Beats";
        let body = match ftype {
            "Scene" => {
                let mut values = Vec::new();
                for fv in children(*f, "FixtureVal") {
                    let Some(fx) = attr::<u32>(fv, "ID").and_then(|q| fix_map.get(&q).copied()) else { continue };
                    let nums: Vec<u32> = fv.text().unwrap_or("").split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    for pair in nums.chunks(2) {
                        if pair.len() == 2 {
                            values.push(SceneValue { fixture: fx, channel: pair[0] as u16, value: pair[1].min(255) as u8 });
                        }
                    }
                }
                if child(*f, "ChannelGroupsVal").is_some() {
                    *skipped.entry("channel group values in scenes".into()).or_default() += 1;
                }
                Some(FunctionBody::Scene { values, palettes: Vec::new() })
            }
            "Chaser" | "Sequence" => {
                let modes = child(*f, "SpeedModes");
                let fin_mode = modes.and_then(|m| m.attribute("FadeIn")).unwrap_or("Default");
                let dur_mode = modes.and_then(|m| m.attribute("Duration")).unwrap_or("Common");
                let common_fade = ms(speed, "FadeIn").unwrap_or(0.0);
                let common_dur = ms(speed, "Duration").unwrap_or(0.0);
                let unit = |v: f64| -> f32 {
                    if v >= INFINITE {
                        0.0
                    } else {
                        (v / 1000.0) as f32
                    }
                };
                let mut steps = Vec::new();
                let bound = attr::<u32>(*f, "BoundScene").and_then(|b| fn_map.get(&b).copied());
                for (si, s) in children(*f, "Step").enumerate() {
                    let step_fade = ms(Some(s), "FadeIn").unwrap_or(0.0);
                    let hold_attr = ms(Some(s), "Hold");
                    let step_dur = ms(Some(s), "Duration");
                    let target_fn = if ftype == "Sequence" {
                        let mut values = Vec::new();
                        let parts: Vec<&str> = s.text().unwrap_or("").split(':').collect();
                        for pair in parts.chunks(2) {
                            if pair.len() < 2 {
                                continue;
                            }
                            let Some(fx) = pair[0].trim().parse::<u32>().ok().and_then(|q| fix_map.get(&q).copied()) else { continue };
                            let nums: Vec<u32> = pair[1].split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            for cv in nums.chunks(2) {
                                if cv.len() == 2 {
                                    values.push(SceneValue { fixture: fx, channel: cv[0] as u16, value: cv[1].min(255) as u8 });
                                }
                            }
                        }
                        let sid = p.alloc_id();
                        extra_scenes.push(Function {
                            id: sid,
                            name: format!("{name} – step {}", si + 1),
                            fade_in: 0.0,
                            fade_out: 0.0,
                            body: FunctionBody::Scene { values, palettes: Vec::new() },
                        });
                        let _ = bound;
                        Some(sid)
                    } else {
                        s.text().and_then(|t| t.trim().parse::<u32>().ok()).and_then(|q| fn_map.get(&q).copied())
                    };
                    let Some(target) = target_fn else { continue };
                    let target_q = s.text().and_then(|t| t.trim().parse::<u32>().ok());
                    let fade_ms = match fin_mode {
                        "Common" => common_fade,
                        "PerStep" => step_fade,
                        _ => target_q.and_then(|q| fades.get(&q)).map(|f| f.0 as f64 * 1000.0).unwrap_or(step_fade),
                    };
                    let total_ms = match dur_mode {
                        "PerStep" => match hold_attr {
                            Some(h) if h >= INFINITE => INFINITE,
                            Some(h) => fade_ms + h,
                            None => step_dur.unwrap_or(0.0),
                        },
                        _ => common_dur,
                    };
                    let (fade, hold) = if total_ms >= INFINITE {
                        (unit(fade_ms), 0.0)
                    } else if total_ms <= 0.0 && fade_ms <= 0.0 {
                        (0.0, 0.025)
                    } else {
                        (unit(fade_ms), unit((total_ms - fade_ms).max(0.0)))
                    };
                    steps.push(ChaserStep { function: target, fade, hold, note: s.attribute("Note").unwrap_or("").to_string(), go: false });
                }
                if text_of(*f, "Direction") == "Backward" {
                    steps.reverse();
                }
                let order = match text_of(*f, "RunOrder").as_str() {
                    "SingleShot" => RunOrder::SingleShot,
                    "PingPong" => RunOrder::PingPong,
                    "Random" => RunOrder::Random,
                    _ => RunOrder::Loop,
                };
                Some(FunctionBody::Chaser { steps, order, bpm_mode: beats })
            }
            "EFX" => {
                let algo = text_of(*f, "Algorithm");
                let kind = match algo.as_str() {
                    "Eight" | "Leaf" | "Lissajous" => EffectKind::Eight,
                    "Line" => EffectKind::LineHorizontal,
                    "Line2" => EffectKind::LineVertical,
                    "Diamond" => EffectKind::Diamond,
                    "Square" | "SquareChoppy" | "SquareTrue" => EffectKind::Square,
                    _ => EffectKind::Circle,
                };
                let mut e = EffectParams::new(kind);
                for fx in children(*f, "Fixture") {
                    if let Some(id) = text_of(fx, "ID").parse::<u32>().ok().and_then(|q| fix_map.get(&q).copied()) {
                        if !e.fixtures.contains(&id) {
                            e.fixtures.push(id);
                        }
                    }
                }
                let w: f32 = text_of(*f, "Width").parse().unwrap_or(127.0);
                let h: f32 = text_of(*f, "Height").parse().unwrap_or(127.0);
                e.size = (w.max(h) / 127.0).clamp(0.0, 1.0);
                for ax in children(*f, "Axis") {
                    let off: f32 = text_of(ax, "Offset").parse().unwrap_or(127.0);
                    match ax.attribute("Name") {
                        Some("X") => e.center_x = (off / 255.0).clamp(0.0, 1.0),
                        Some("Y") => e.center_y = (off / 255.0).clamp(0.0, 1.0),
                        _ => {}
                    }
                }
                let dur = ms(speed, "Duration").unwrap_or(20000.0);
                if beats {
                    e.bpm_sync = true;
                    e.beats = (dur / 1000.0).max(0.25) as f32;
                } else if dur > 0.0 && dur < INFINITE {
                    e.speed = (1000.0 / dur) as f32;
                }
                e.spread = match text_of(*f, "PropagationMode").as_str() {
                    "Serial" => 1.0,
                    "Asymmetric" => 0.5,
                    _ => 0.0,
                };
                e.reverse = text_of(*f, "Direction") == "Backward";
                Some(FunctionBody::Effect(e))
            }
            "RGBMatrix" => {
                let algo = text_of(*f, "Algorithm");
                let la = algo.to_ascii_lowercase();
                let kind = if la.contains("rainbow") || la.contains("plasma") {
                    EffectKind::Rainbow
                } else if la.contains("strobe") || la.contains("blink") {
                    EffectKind::ColorStrobe
                } else if la.contains("random") {
                    EffectKind::RandomColor
                } else if la.contains("snake")
                    || la.contains("stripe")
                    || la.contains("marquee")
                    || la.contains("chase")
                    || la.contains("line")
                    || la.contains("ball")
                {
                    EffectKind::ColorChase
                } else {
                    EffectKind::ColorFade
                };
                let mut e = EffectParams::new(kind);
                if let Some(c) = argb(&text_of(*f, "MonoColor")) {
                    e.color_a = c;
                }
                if let Some(c) = argb(&text_of(*f, "EndColor")) {
                    e.color_b = c;
                } else {
                    e.color_b = [0, 0, 0];
                }
                let gid: u32 = text_of(*f, "FixtureGroup").parse().unwrap_or(u32::MAX);
                e.fixtures = groups.get(&gid).cloned().unwrap_or_default();
                let dur = ms(speed, "Duration").unwrap_or(500.0);
                if dur > 0.0 && dur < INFINITE {
                    e.speed = (1000.0 / dur / e.fixtures.len().max(1) as f64) as f32;
                }
                rep.warnings.push(format!("RGB Matrix '{name}' ({algo}) was converted to the closest effect"));
                Some(FunctionBody::Effect(e))
            }
            "Collection" => {
                let members = children(*f, "Step")
                    .filter_map(|s| s.text().and_then(|t| t.trim().parse::<u32>().ok()).and_then(|q| fn_map.get(&q).copied()))
                    .collect();
                Some(FunctionBody::Collection { members })
            }
            other => {
                *skipped.entry(format!("functions of type {other}")).or_default() += 1;
                None
            }
        };
        if let Some(body) = body {
            p.functions.push(Function { id, name, fade_in, fade_out, body });
        }
    }
    p.functions.extend(extra_scenes);
    rep.imported.push(format!("{} functions", p.functions.len()));
    for (what, n) in skipped {
        rep.warnings.push(format!("{n} {what} not supported, skipped"));
    }

    let mut page = ConsolePage { name: "Page 1".into(), widgets: Vec::new() };
    if let Some(vc) = child(root, "VirtualConsole") {
        for fr in children(vc, "Frame") {
            walk_vc(fr, 0.0, 0.0, true, &mut p, &mut page, &fn_map, &fix_map, &mut rep);
        }
    }
    rep.imported.push(format!("{} virtual console widgets", page.widgets.len()));
    p.console.pages.push(page);
    let _ = p.alloc_id();
    Ok((p, rep))
}

fn window(n: Node) -> (f32, f32, f32, f32) {
    let w = child(n, "WindowState");
    let g = |k: &str, d: f32| w.and_then(|w| attr::<f32>(w, k)).unwrap_or(d);
    (g("X", 0.0), g("Y", 0.0), g("Width", 80.0), g("Height", 50.0))
}

fn widget_color(n: Node) -> Option<[u8; 3]> {
    let a = child(n, "Appearance")?;
    argb(&text_of(a, "BackgroundColor"))
}

#[allow(clippy::too_many_arguments)]
fn walk_vc(
    n: Node,
    ox: f32,
    oy: f32,
    root: bool,
    p: &mut Project,
    page: &mut ConsolePage,
    fn_map: &HashMap<u32, u32>,
    fix_map: &HashMap<u32, u32>,
    rep: &mut ImportReport,
) {
    let (x, y, _, _) = if root { (0.0, 0.0, 0.0, 0.0) } else { window(n) };
    let (bx, by) = (ox + x, oy + y);
    if !root && attr::<String>(n, "Caption").map(|c| !c.is_empty()).unwrap_or(false) {
        let id = p.alloc_id();
        page.widgets.push(Widget {
            id,
            caption: n.attribute("Caption").unwrap_or("").into(),
            x: bx + 4.0,
            y: by + 2.0,
            w: 200.0,
            h: 22.0,
            color: None,
            hotkey: None,
            input: None,
            kind: WidgetKind::Label,
        });
    }
    if child(n, "Multipage").is_some() || attr::<String>(n, "PagesNum").is_some() {
        rep.warnings.push("Multi-page frames were flattened onto one page".into());
    }
    for c in n.children().filter(|c| c.is_element()) {
        let name = c.tag_name().name();
        let (wx, wy, ww, wh) = window(c);
        let caption = c.attribute("Caption").unwrap_or("").to_string();
        let kind = match name {
            "Frame" | "SoloFrame" => {
                walk_vc(c, bx, by, false, p, page, fn_map, fix_map, rep);
                None
            }
            "Button" => {
                let function = child(c, "Function").and_then(|f| attr::<u32>(f, "ID")).and_then(|q| fn_map.get(&q).copied());
                let action = match text_of(c, "Action").as_str() {
                    "Flash" => ButtonAction::Flash,
                    "Blackout" => ButtonAction::Blackout,
                    "StopAll" => ButtonAction::StopAll,
                    _ => ButtonAction::Toggle,
                };
                Some(WidgetKind::Button { action, function })
            }
            "Slider" => {
                let mode = text_of(c, "SliderMode");
                let level = child(c, "Level");
                let value = level.and_then(|l| attr::<u8>(l, "Value")).unwrap_or(0);
                let m = match mode.as_str() {
                    "Playback" => {
                        let f = child(c, "Playback")
                            .map(|pb| text_of(pb, "Function"))
                            .and_then(|t| t.parse::<u32>().ok())
                            .and_then(|q| fn_map.get(&q).copied());
                        SliderMode::Playback { function: f }
                    }
                    "Submaster" => {
                        rep.warnings.push(format!("Submaster slider '{caption}' became a Grand Master slider"));
                        SliderMode::GrandMaster
                    }
                    _ => {
                        let channels = level
                            .map(|l| {
                                children(l, "Channel")
                                    .filter_map(|ch| {
                                        let fx = attr::<u32>(ch, "Fixture").and_then(|q| fix_map.get(&q).copied())?;
                                        Some((fx, ch.text()?.trim().parse::<u16>().ok()?))
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        SliderMode::Level { channels }
                    }
                };
                Some(WidgetKind::Slider { mode: m, value })
            }
            "CueList" => {
                let chaser = text_of(c, "Chaser").parse::<u32>().ok().and_then(|q| fn_map.get(&q).copied());
                Some(WidgetKind::CueList { chaser })
            }
            "XYPad" => {
                let fixtures = children(c, "Fixture").filter_map(|f| attr::<u32>(f, "ID").and_then(|q| fix_map.get(&q).copied())).collect();
                Some(WidgetKind::XyPad { fixtures, x: 0.5, y: 0.5, spread: 0.0, spots: Vec::new() })
            }
            "Label" => Some(WidgetKind::Label),
            "SpeedDial" => {
                rep.warnings.push(format!("Speed dial '{caption}' became a BPM slider"));
                Some(WidgetKind::Slider { mode: SliderMode::Bpm, value: 128 })
            }
            "Appearance" | "WindowState" | "AllowChildren" | "AllowResize" | "ShowHeader" | "ShowEnableButton" | "Collapsed"
            | "Disabled" | "Multipage" | "Shortcut" | "Input" | "Properties" => None,
            other => {
                rep.warnings.push(format!("Virtual console widget '{other}' ({caption}) is not supported"));
                None
            }
        };
        if let Some(kind) = kind {
            let hotkey = child(c, "Key").and_then(|k| k.text()).and_then(Hotkey::parse);
            let id = p.alloc_id();
            page.widgets.push(Widget {
                id,
                caption,
                x: bx + wx,
                y: by + wy,
                w: ww.max(30.0),
                h: wh.max(20.0),
                color: widget_color(c),
                hotkey,
                input: None,
                kind,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QXF: &str = r#"<?xml version='1.0' encoding='UTF-8'?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="http://www.qlcplus.org/FixtureDefinition">
 <Manufacturer>Test</Manufacturer>
 <Model>Spot</Model>
 <Type>Moving Head</Type>
 <Channel Name="Pan" Preset="PositionPan"/>
 <Channel Name="Pan Fine" Preset="PositionPanFine"/>
 <Channel Name="Dim"><Group Byte="0">Intensity</Group><Capability Min="0" Max="255">Dimmer</Capability></Channel>
 <Channel Name="R"><Group Byte="0">Intensity</Group><Colour>Red</Colour></Channel>
 <Mode Name="4ch">
  <Channel Number="0">Pan</Channel>
  <Channel Number="1">Pan Fine</Channel>
  <Channel Number="2">Dim</Channel>
  <Channel Number="3">R</Channel>
 </Mode>
</FixtureDefinition>"#;

    #[test]
    fn parses_qxf() {
        let d = parse_qxf(QXF, "test").unwrap();
        assert_eq!(d.manufacturer, "Test");
        let m = &d.modes[0];
        let kinds: Vec<ChannelKind> = m.channels.iter().map(|c| c.kind).collect();
        assert_eq!(kinds, vec![ChannelKind::Pan, ChannelKind::PanFine, ChannelKind::Dimmer, ChannelKind::Red]);
        assert_eq!(m.channels[2].capabilities.len(), 1);
    }

    const QXW: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE Workspace>
<Workspace xmlns="http://www.qlcplus.org/Workspace" CurrentWindow="VirtualConsole">
 <Engine>
  <InputOutputMap>
   <BeatGenerator BeatType="Disabled" BPM="140"/>
   <Universe Name="Universe 1" ID="0">
    <Input Plugin="ArtNet" UID="127.0.0.1" Line="0"/>
    <Output Plugin="ArtNet" UID="127.0.0.1" Line="0"/>
   </Universe>
   <Universe Name="Stage" ID="1">
    <Output Plugin="E1.31" UID="192.168.1.5" Line="1">
     <PluginParameters multicast="0" ucastIP="192.168.1.50" universe="7" priority="120"/>
    </Output>
   </Universe>
  </InputOutputMap>
  <Fixture><Manufacturer>Test</Manufacturer><Model>Spot</Model><Mode>4ch</Mode><ID>0</ID><Name>Spot 1</Name><Universe>0</Universe><Address>10</Address><Channels>4</Channels></Fixture>
  <Fixture><Manufacturer>Foo</Manufacturer><Model>Bar</Model><Mode>3ch</Mode><ID>1</ID><Name>Par</Name><Universe>1</Universe><Address>0</Address><Channels>3</Channels></Fixture>
  <Function ID="0" Type="Scene" Name="Red"><Speed FadeIn="500" FadeOut="0" Duration="0"/><FixtureVal ID="0">2,255,3,200</FixtureVal></Function>
  <Function ID="1" Type="Scene" Name="Off"><Speed FadeIn="0" FadeOut="0" Duration="0"/><FixtureVal ID="0">2,0</FixtureVal></Function>
  <Function ID="2" Type="Chaser" Name="Chase">
   <Speed FadeIn="0" FadeOut="0" Duration="1000"/>
   <Direction>Forward</Direction><RunOrder>PingPong</RunOrder>
   <SpeedModes FadeIn="PerStep" FadeOut="Default" Duration="PerStep"/>
   <Step Number="0" FadeIn="200" Hold="800" FadeOut="0">0</Step>
   <Step Number="1" FadeIn="0" Hold="4294967294" FadeOut="0">1</Step>
  </Function>
  <Function ID="3" Type="EFX" Name="Circle">
   <Speed FadeIn="0" FadeOut="0" Duration="4000"/>
   <Algorithm>Eight</Algorithm><Width>64</Width><Height>32</Height>
   <Axis Name="X"><Offset>200</Offset></Axis>
   <PropagationMode>Serial</PropagationMode>
   <Fixture><ID>0</ID><Head>0</Head></Fixture>
  </Function>
  <Function ID="4" Type="Show" Name="Show"/>
 </Engine>
 <VirtualConsole>
  <Frame Caption="">
   <Frame Caption="Main">
    <WindowState Visible="False" X="100" Y="50" Width="400" Height="300"/>
    <Button Caption="Red" ID="0">
     <WindowState Visible="False" X="10" Y="20" Width="60" Height="40"/>
     <Appearance><BackgroundColor>4294901760</BackgroundColor></Appearance>
     <Function ID="0"/><Action>Flash</Action><Key>Ctrl+1</Key>
    </Button>
    <Slider Caption="Dim">
     <WindowState Visible="False" X="80" Y="20" Width="50" Height="200"/>
     <SliderMode>Level</SliderMode>
     <Level LowLimit="0" HighLimit="255" Value="30"><Channel Fixture="0">2</Channel></Level>
    </Slider>
   </Frame>
  </Frame>
 </VirtualConsole>
</Workspace>"#;

    #[test]
    fn imports_workspace() {
        let def = parse_qxf(QXF, "test").unwrap();
        let lookup = move |m: &str, mo: &str| (m == "Test" && mo == "Spot").then(|| def.clone());
        let (p, rep) = import_workspace(QXW, &lookup).unwrap();
        assert_eq!(p.universes.len(), 2);
        assert_eq!(p.universes[1].name, "Stage");
        let a = &p.universes[0].outputs[0];
        assert_eq!((a.protocol, a.target.as_str(), a.universe), (Protocol::ArtNet, "127.0.0.1", 0));
        assert!(!p.universes[0].input.as_ref().unwrap().enabled);
        let s = &p.universes[1].outputs[0];
        assert_eq!((s.protocol, s.multicast, s.target.as_str(), s.universe, s.priority), (Protocol::Sacn, false, "192.168.1.50", 7, 120));
        assert_eq!(p.fixtures.len(), 2);
        assert_eq!(p.fixtures[0].address, 11);
        assert_eq!(p.fixtures[0].channels[2].kind, ChannelKind::Dimmer);
        assert_eq!(p.fixtures[1].channels.len(), 3);
        assert!(rep.warnings.iter().any(|w| w.contains("Foo Bar")));
        assert!(rep.warnings.iter().any(|w| w.contains("Show")));
        assert_eq!(p.bpm, 140.0);
        let red = p.functions.iter().find(|f| f.name == "Red").unwrap();
        assert_eq!(red.fade_in, 0.5);
        let chase = p.functions.iter().find(|f| f.name == "Chase").unwrap();
        match &chase.body {
            FunctionBody::Chaser { steps, order, .. } => {
                assert_eq!(*order, RunOrder::PingPong);
                assert_eq!(steps.len(), 2);
                assert!((steps[0].fade - 0.2).abs() < 1e-6 && (steps[0].hold - 0.8).abs() < 1e-6);
                assert_eq!(steps[1].hold, 0.0);
            }
            _ => panic!(),
        }
        let efx = p.functions.iter().find(|f| f.name == "Circle").unwrap();
        match &efx.body {
            FunctionBody::Effect(e) => {
                assert_eq!(e.kind, EffectKind::Eight);
                assert!((e.speed - 0.25).abs() < 1e-6);
                assert_eq!(e.spread, 1.0);
                assert!((e.center_x - 200.0 / 255.0).abs() < 1e-6);
            }
            _ => panic!(),
        }
        let w = &p.console.pages[0].widgets;
        let btn = w.iter().find(|w| w.caption == "Red").unwrap();
        assert_eq!((btn.x, btn.y), (110.0, 70.0));
        assert_eq!(btn.color, Some([255, 0, 0]));
        assert_eq!(btn.hotkey.as_ref().unwrap().label(), "Ctrl+1");
        assert!(matches!(btn.kind, WidgetKind::Button { action: ButtonAction::Flash, function: Some(_) }));
        assert!(w.iter().any(|w| w.caption == "Main" && matches!(w.kind, WidgetKind::Label)));
        let sl = w.iter().find(|w| w.caption == "Dim").unwrap();
        assert!(matches!(&sl.kind, WidgetKind::Slider { mode: SliderMode::Level { channels }, value: 30 } if channels.len() == 1));
    }
}
