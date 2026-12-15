use crate::diag::Level;
use crate::fixtures::ChannelKind;
use crate::i18n::tf;
use crate::model::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub level: Level,
    pub text: String,
}

fn push(v: &mut Vec<Conflict>, level: Level, key: &str, args: &[(&str, String)]) {
    v.push(Conflict { level, text: tf(key, args) });
}

pub fn check(p: &Project) -> Vec<Conflict> {
    let mut v = Vec::new();
    for (i, a) in p.fixtures.iter().enumerate() {
        if a.universe >= p.universes.len() {
            push(&mut v, Level::Error, "conflict.no_universe", &[("name", a.name.clone()), ("u", (a.universe + 1).to_string())]);
            continue;
        }
        if a.address == 0 || a.end_address() > 512 {
            push(&mut v, Level::Error, "conflict.out_of_range", &[("name", a.name.clone()), ("end", a.end_address().to_string())]);
        }
        for b in p.fixtures.iter().skip(i + 1) {
            if a.universe == b.universe && a.address <= b.end_address() && b.address <= a.end_address() {
                push(
                    &mut v,
                    Level::Warning,
                    "conflict.overlap",
                    &[("a", a.name.clone()), ("b", b.name.clone()), ("u", (a.universe + 1).to_string())],
                );
            }
        }
    }
    let mut targets: Vec<(String, usize)> = Vec::new();
    for (ui, u) in p.universes.iter().enumerate() {
        let has_fixtures = p.fixtures.iter().any(|f| f.universe == ui);
        if has_fixtures && !u.outputs.iter().any(|o| o.enabled) {
            push(&mut v, Level::Warning, "conflict.no_output", &[("u", u.name.clone())]);
        }
        for o in u.outputs.iter().filter(|o| o.enabled) {
            if !matches!(o.protocol, Protocol::Loopback | Protocol::Osc | Protocol::Midi) && o.target.trim().is_empty() && !o.multicast {
                push(&mut v, Level::Error, "conflict.no_target", &[("u", u.name.clone())]);
            }
            let key = match o.protocol {
                Protocol::ArtNet => format!("artnet {}:{} {}", o.target.trim(), o.port, o.universe),
                Protocol::Sacn if o.multicast => format!("sacn mc {}", o.universe),
                Protocol::Sacn => format!("sacn {} {}", o.target.trim(), o.universe),
                Protocol::Osc => format!("osc {}:{}", o.target.trim(), o.port),
                Protocol::Loopback => format!("loop {}", o.universe),
                Protocol::Midi => format!("midi {} {}", o.midi_device, o.universe),
            };
            if let Some((_, other)) = targets.iter().find(|(k, other)| *k == key && *other != ui) {
                push(
                    &mut v,
                    Level::Warning,
                    "conflict.same_target",
                    &[("a", p.universes[*other].name.clone()), ("b", u.name.clone()), ("t", o.summary())],
                );
            }
            targets.push((key, ui));
        }
        if let Some(inp) = u.input.as_ref().filter(|i| i.enabled) {
            if inp.protocol == Protocol::ArtNet
                && p.universes
                    .iter()
                    .any(|x| x.outputs.iter().any(|o| o.enabled && o.protocol == Protocol::ArtNet && o.target.starts_with("127.")))
            {
                push(&mut v, Level::Warning, "conflict.artnet_input_local", &[("u", u.name.clone())]);
            }
            if inp.protocol == Protocol::Loopback
                && !p
                    .universes
                    .iter()
                    .any(|x| x.outputs.iter().any(|o| o.enabled && o.protocol == Protocol::Loopback && o.universe == inp.universe))
            {
                push(&mut v, Level::Warning, "conflict.loopback_unused", &[("u", u.name.clone()), ("l", inp.universe.to_string())]);
            }
        }
    }
    let mut keys: Vec<(String, String)> = Vec::new();
    for h in &p.hotkeys {
        keys.push((h.hotkey.label(), crate::i18n::t(h.action.key())));
    }
    for page in &p.console.pages {
        for w in &page.widgets {
            if let Some(h) = &w.hotkey {
                keys.push((h.label(), format!("{} ({})", w.caption, page.name)));
            }
            let missing = |id: &Option<u32>| id.map(|i| p.function(i).is_none()).unwrap_or(false);
            let bad = match &w.kind {
                WidgetKind::Button { function, action } => {
                    missing(function)
                        || (action.needs_function()
                            && function.is_none()
                            && *action != ButtonAction::Toggle
                            && *action != ButtonAction::Flash)
                }
                WidgetKind::Slider { mode: SliderMode::Playback { function }, .. } => missing(function),
                WidgetKind::Slider { mode: SliderMode::EffectSpeed { function }, .. } => missing(function),
                WidgetKind::CueList { chaser } => {
                    missing(chaser) || chaser.and_then(|c| p.function(c)).map(|f| f.ftype() != FunctionType::Chaser).unwrap_or(false)
                }
                _ => false,
            };
            if bad {
                push(&mut v, Level::Warning, "conflict.widget_function", &[("w", w.caption.clone()), ("page", page.name.clone())]);
            }
        }
    }
    for i in 0..keys.len() {
        for j in i + 1..keys.len() {
            if keys[i].0 == keys[j].0 {
                push(
                    &mut v,
                    Level::Warning,
                    "conflict.hotkey",
                    &[("key", keys[i].0.clone()), ("a", keys[i].1.clone()), ("b", keys[j].1.clone())],
                );
            }
        }
    }
    for f in &p.functions {
        match &f.body {
            FunctionBody::Chaser { steps, .. } => {
                if steps.is_empty() {
                    push(&mut v, Level::Info, "conflict.empty_chaser", &[("f", f.name.clone())]);
                }
                for (i, s) in steps.iter().enumerate() {
                    match p.function(s.function) {
                        None => push(&mut v, Level::Warning, "conflict.step_missing", &[("f", f.name.clone()), ("n", (i + 1).to_string())]),
                        Some(t) if t.ftype() != FunctionType::Scene => {
                            push(&mut v, Level::Warning, "conflict.step_not_scene", &[("f", f.name.clone()), ("n", (i + 1).to_string())])
                        }
                        _ => {}
                    }
                }
            }
            FunctionBody::Effect(e) => {
                if e.fixtures.is_empty() {
                    push(&mut v, Level::Info, "conflict.effect_empty", &[("f", f.name.clone())]);
                } else if e.kind.group() == EffectGroup::Movement {
                    let none =
                        e.fixtures.iter().filter_map(|id| p.fixture(*id)).all(|fx| !fx.has(ChannelKind::Pan) && !fx.has(ChannelKind::Tilt));
                    if none {
                        push(&mut v, Level::Warning, "conflict.effect_no_move", &[("f", f.name.clone())]);
                    }
                } else if e.kind.group() == EffectGroup::Color {
                    let none = e
                        .fixtures
                        .iter()
                        .filter_map(|id| p.fixture(*id))
                        .all(|fx| !fx.has(ChannelKind::Red) && !fx.has(ChannelKind::Green) && !fx.has(ChannelKind::Blue));
                    if none {
                        push(&mut v, Level::Warning, "conflict.effect_no_color", &[("f", f.name.clone())]);
                    }
                }
                for id in &e.fixtures {
                    if p.fixture(*id).is_none() {
                        push(&mut v, Level::Warning, "conflict.effect_missing_fixture", &[("f", f.name.clone())]);
                        break;
                    }
                }
            }
            FunctionBody::Scene { values, .. } => {
                if values.iter().any(|sv| p.fixture(sv.fixture).is_none()) {
                    push(&mut v, Level::Warning, "conflict.scene_missing_fixture", &[("f", f.name.clone())]);
                }
            }
            FunctionBody::Collection { members } => {
                if members.contains(&f.id) || members.iter().any(|m| p.function(*m).is_none()) {
                    push(&mut v, Level::Warning, "conflict.collection", &[("f", f.name.clone())]);
                }
            }
            FunctionBody::PixelMap(pm) => {
                if pm.cells.iter().all(|c| c.is_none()) {
                    push(&mut v, Level::Info, "conflict.pixelmap_empty", &[("f", f.name.clone())]);
                } else if pm.cells.iter().flatten().any(|id| p.fixture(*id).is_none()) {
                    push(&mut v, Level::Warning, "conflict.effect_missing_fixture", &[("f", f.name.clone())]);
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::ChannelDef;

    #[test]
    fn finds_overlap_and_hotkeys() {
        let mut p = Project::default();
        for (id, addr) in [(1, 1), (2, 3)] {
            p.fixtures.push(Fixture {
                id,
                name: format!("F{id}"),
                manufacturer: "G".into(),
                model: "M".into(),
                mode: "m".into(),
                universe: 0,
                address: addr,
                channels: vec![ChannelDef::new("a", ChannelKind::Dimmer); 4],
            });
        }
        p.console.pages[0].widgets.push(Widget {
            id: 5,
            caption: "Btn".into(),
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
            color: None,
            hotkey: Some(Hotkey { key: "B".into(), ctrl: true, ..Default::default() }),
            input: None,
            kind: WidgetKind::Button { action: ButtonAction::Toggle, function: Some(99) },
        });
        let c = check(&p);
        assert_eq!(c.iter().filter(|c| c.text.contains("F1") && c.text.contains("F2")).count(), 1);
        assert!(c.iter().any(|c| c.text.contains("Ctrl+B")));
        assert!(c.iter().any(|c| c.text.contains("Btn")));
    }
}
