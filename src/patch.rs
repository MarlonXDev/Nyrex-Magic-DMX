use crate::model::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Seg {
    #[serde(rename = "k")]
    Key(String),
    #[serde(rename = "i")]
    Idx(usize),
    #[serde(rename = "n")]
    Item(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Edit {
    #[serde(rename = "s")]
    Set(Value),
    #[serde(rename = "d")]
    Del,
    #[serde(rename = "a")]
    Insert { after: Option<String>, value: Value },
    #[serde(rename = "o")]
    Order(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Op {
    #[serde(rename = "p")]
    pub path: Vec<Seg>,
    #[serde(rename = "e")]
    pub edit: Edit,
}

impl Op {
    pub fn head(&self) -> &str {
        match self.path.first() {
            Some(Seg::Key(k)) => k,
            _ => "",
        }
    }
}

fn key(k: &str) -> Seg {
    Seg::Key(k.to_string())
}

fn item_key(v: &Value) -> Option<String> {
    let o = v.as_object()?;
    if let Some(id) = o.get("id").and_then(|x| x.as_u64()) {
        return Some(id.to_string());
    }
    let f = o.get("fixture").and_then(|x| x.as_u64())?;
    match o.get("channel").and_then(|x| x.as_u64()) {
        Some(c) => Some(format!("{f}:{c}")),
        None => o.contains_key("pos").then(|| f.to_string()),
    }
}

fn keys(list: &[Value]) -> Option<Vec<String>> {
    let k: Option<Vec<String>> = list.iter().map(item_key).collect();
    let k = k?;
    let mut seen = HashSet::with_capacity(k.len());
    k.iter().all(|x| seen.insert(x.as_str())).then_some(k)
}

fn with(path: &[Seg], s: Seg) -> Vec<Seg> {
    let mut p = path.to_vec();
    p.push(s);
    p
}

pub fn diff(a: &Value, b: &Value, path: &[Seg], out: &mut Vec<Op>) {
    if a == b {
        return;
    }
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().filter(|k| !y.contains_key(*k)) {
                out.push(Op { path: with(path, key(k)), edit: Edit::Del });
            }
            for (k, v) in y {
                match x.get(k) {
                    Some(o) => diff(o, v, &with(path, key(k)), out),
                    None => out.push(Op { path: with(path, key(k)), edit: Edit::Set(v.clone()) }),
                }
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if let (Some(kx), Some(ky)) = (keys(x), keys(y)) {
                if !(x.is_empty() && y.is_empty()) {
                    let ix: HashMap<&str, usize> = kx.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
                    let value = |i: usize| y[i].clone();
                    keyed(&kx, &ky, path, out, value);
                    for (i, k) in ky.iter().enumerate() {
                        if let Some(j) = ix.get(k.as_str()) {
                            diff(&x[*j], &y[i], &with(path, Seg::Item(k.clone())), out);
                        }
                    }
                    return;
                }
            }
            if x.len() == y.len() && x.iter().chain(y.iter()).all(|v| v.is_object()) {
                for (i, (o, n)) in x.iter().zip(y).enumerate() {
                    diff(o, n, &with(path, Seg::Idx(i)), out);
                }
            } else {
                out.push(Op { path: path.to_vec(), edit: Edit::Set(b.clone()) });
            }
        }
        _ => out.push(Op { path: path.to_vec(), edit: Edit::Set(b.clone()) }),
    }
}

fn keyed(kx: &[String], ky: &[String], path: &[Seg], out: &mut Vec<Op>, value: impl Fn(usize) -> Value) {
    if kx == ky {
        return;
    }
    let sx: HashSet<&str> = kx.iter().map(|k| k.as_str()).collect();
    let sy: HashSet<&str> = ky.iter().map(|k| k.as_str()).collect();
    let mut sim: Vec<&str> = Vec::with_capacity(ky.len());
    for k in kx {
        if sy.contains(k.as_str()) {
            sim.push(k);
        } else {
            out.push(Op { path: with(path, Seg::Item(k.clone())), edit: Edit::Del });
        }
    }
    for (i, k) in ky.iter().enumerate() {
        if sx.contains(k.as_str()) {
            continue;
        }
        let after = i.checked_sub(1).map(|p| ky[p].clone());
        let at = match &after {
            Some(a) if sim.last() == Some(&a.as_str()) => sim.len(),
            Some(a) => sim.iter().position(|x| x == a).map(|p| p + 1).unwrap_or(sim.len()),
            None => 0,
        };
        sim.insert(at, k);
        out.push(Op { path: with(path, Seg::Item(k.clone())), edit: Edit::Insert { after, value: value(i) } });
    }
    if sim.iter().zip(ky).any(|(a, b)| a != b) {
        out.push(Op { path: path.to_vec(), edit: Edit::Order(ky.to_vec()) });
    }
}

fn to_value<T: Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

fn section<T: Serialize + PartialEq>(name: &str, a: &T, b: &T, out: &mut Vec<Op>) {
    if a != b {
        diff(&to_value(a), &to_value(b), &[key(name)], out);
    }
}

fn list<T: Serialize + PartialEq>(path: &[Seg], a: &[T], b: &[T], id: impl Fn(&T) -> u32, out: &mut Vec<Op>) {
    if a == b {
        return;
    }
    let ka: Vec<String> = a.iter().map(|x| id(x).to_string()).collect();
    let kb: Vec<String> = b.iter().map(|x| id(x).to_string()).collect();
    keyed(&ka, &kb, path, out, |i| to_value(&b[i]));
    let ia: HashMap<&str, usize> = ka.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    for (i, k) in kb.iter().enumerate() {
        if let Some(o) = ia.get(k.as_str()).map(|j| &a[*j]) {
            if *o != b[i] {
                diff(&to_value(o), &to_value(&b[i]), &with(path, Seg::Item(k.clone())), out);
            }
        }
    }
}

pub fn diff_project(a: &Project, b: &Project) -> Vec<Op> {
    let mut out = Vec::new();
    section("name", &a.name, &b.name, &mut out);
    section("bpm", &a.bpm, &b.bpm, &mut out);
    section("universes", &a.universes, &b.universes, &mut out);
    list(&[key("fixtures")], &a.fixtures, &b.fixtures, |f| f.id, &mut out);
    list(&[key("palettes")], &a.palettes, &b.palettes, |f| f.id, &mut out);
    list(&[key("functions")], &a.functions, &b.functions, |f| f.id, &mut out);
    if a.console != b.console {
        if a.console.pages.len() == b.console.pages.len() {
            for (i, (x, y)) in a.console.pages.iter().zip(&b.console.pages).enumerate() {
                let base = [key("console"), key("pages"), Seg::Idx(i)];
                if x.name != y.name {
                    out.push(Op { path: with(&base, key("name")), edit: Edit::Set(Value::String(y.name.clone())) });
                }
                list(&with(&base, key("widgets")), &x.widgets, &y.widgets, |w| w.id, &mut out);
            }
            if a.console.grid != b.console.grid {
                diff(&to_value(&a.console.grid), &to_value(&b.console.grid), &[key("console"), key("grid")], &mut out);
            }
        } else {
            section("console", &a.console, &b.console, &mut out);
        }
    }
    section("hotkeys", &a.hotkeys, &b.hotkeys, &mut out);
    list(&[key("shows")], &a.shows, &b.shows, |f| f.id, &mut out);
    section("stage", &a.stage, &b.stage, &mut out);
    out
}

fn reorder(list: &mut Vec<Value>, order: &[String]) {
    let pos: HashMap<&str, usize> = order.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    list.sort_by_key(|v| item_key(v).and_then(|k| pos.get(k.as_str()).copied()).unwrap_or(usize::MAX));
}

pub fn apply(v: &mut Value, path: &[Seg], edit: &Edit) -> bool {
    let Some((first, rest)) = path.split_first() else {
        match edit {
            Edit::Set(x) => *v = x.clone(),
            Edit::Order(o) => match v.as_array_mut() {
                Some(a) => reorder(a, o),
                None => return false,
            },
            _ => return false,
        }
        return true;
    };
    match first {
        Seg::Key(k) => {
            let Some(o) = v.as_object_mut() else { return false };
            if rest.is_empty() {
                match edit {
                    Edit::Del => return o.remove(k).is_some(),
                    Edit::Set(x) => {
                        o.insert(k.clone(), x.clone());
                        return true;
                    }
                    _ => {}
                }
            }
            o.get_mut(k).map(|c| apply(c, rest, edit)).unwrap_or(false)
        }
        Seg::Idx(i) => v.as_array_mut().and_then(|a| a.get_mut(*i)).map(|c| apply(c, rest, edit)).unwrap_or(false),
        Seg::Item(k) => {
            let Some(a) = v.as_array_mut() else { return false };
            let at = a.iter().position(|x| item_key(x).as_deref() == Some(k));
            if rest.is_empty() {
                match edit {
                    Edit::Del => {
                        return match at {
                            Some(i) => {
                                a.remove(i);
                                true
                            }
                            None => false,
                        }
                    }
                    Edit::Insert { after, value } => {
                        if let Some(i) = at {
                            a[i] = value.clone();
                            return true;
                        }
                        let i = insert_at(a.len(), after.as_deref(), |k| a.iter().position(|x| item_key(x).as_deref() == Some(k)));
                        a.insert(i, value.clone());
                        return true;
                    }
                    _ => {}
                }
            }
            at.map(|i| apply(&mut a[i], rest, edit)).unwrap_or(false)
        }
    }
}

fn insert_at(len: usize, after: Option<&str>, find: impl Fn(&str) -> Option<usize>) -> usize {
    match after {
        None => 0,
        Some(k) => find(k).map(|i| i + 1).unwrap_or(len),
    }
}

fn apply_section<T: Serialize + DeserializeOwned>(target: &mut T, ops: &[&Op]) -> usize {
    let mut v = to_value(target);
    let mut n = 0;
    for op in ops {
        if apply(&mut v, &op.path[1..], &op.edit) {
            n += 1;
        }
    }
    match serde_json::from_value(v) {
        Ok(x) => {
            *target = x;
            n
        }
        Err(_) => 0,
    }
}

fn apply_list<T: Serialize + DeserializeOwned>(target: &mut Vec<T>, ops: &[&Op], id: impl Fn(&T) -> u32) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < ops.len() {
        let op = ops[i];
        let Some(Seg::Item(k)) = op.path.get(1) else {
            match (&op.edit, op.path.len()) {
                (Edit::Order(o), 1) => {
                    let pos: HashMap<&str, usize> = o.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
                    target.sort_by_key(|x| pos.get(id(x).to_string().as_str()).copied().unwrap_or(usize::MAX));
                    n += 1;
                }
                (Edit::Set(v), 1) => {
                    if let Ok(x) = serde_json::from_value(v.clone()) {
                        *target = x;
                        n += 1;
                    }
                }
                _ => {}
            }
            i += 1;
            continue;
        };
        let at = target.iter().position(|x| id(x).to_string() == *k);
        if op.path.len() == 2 {
            match (&op.edit, at) {
                (Edit::Del, Some(a)) => {
                    target.remove(a);
                    n += 1;
                }
                (Edit::Set(value), Some(a)) | (Edit::Insert { value, .. }, Some(a)) => {
                    if let Ok(x) = serde_json::from_value(value.clone()) {
                        target[a] = x;
                        n += 1;
                    }
                }
                (Edit::Insert { after, value }, None) => {
                    if let Ok(x) = serde_json::from_value(value.clone()) {
                        let p = insert_at(target.len(), after.as_deref(), |k| target.iter().position(|x| id(x).to_string() == k));
                        target.insert(p, x);
                        n += 1;
                    }
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        let mut j = i;
        while j < ops.len() && ops[j].path.len() > 2 && ops[j].path.get(1) == op.path.get(1) {
            j += 1;
        }
        if let Some(a) = at {
            let mut v = to_value(&target[a]);
            let m = ops[i..j].iter().filter(|o| apply(&mut v, &o.path[2..], &o.edit)).count();
            if let Ok(x) = serde_json::from_value(v) {
                target[a] = x;
                n += m;
            }
        }
        i = j;
    }
    n
}

pub fn apply_project(p: &mut Project, ops: &[Op]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < ops.len() {
        let head = ops[i].head();
        let mut j = i + 1;
        while j < ops.len() && ops[j].head() == head {
            j += 1;
        }
        let g: Vec<&Op> = ops[i..j].iter().collect();
        n += match head {
            "name" => apply_section(&mut p.name, &g),
            "bpm" => apply_section(&mut p.bpm, &g),
            "universes" => apply_section(&mut p.universes, &g),
            "hotkeys" => apply_section(&mut p.hotkeys, &g),
            "console" => apply_section(&mut p.console, &g),
            "stage" => apply_section(&mut p.stage, &g),
            "fixtures" => apply_list(&mut p.fixtures, &g, |x| x.id),
            "functions" => apply_list(&mut p.functions, &g, |x| x.id),
            "palettes" => apply_list(&mut p.palettes, &g, |x| x.id),
            "shows" => apply_list(&mut p.shows, &g, |x| x.id),
            _ => 0,
        };
        i = j;
    }
    if p.console.pages.is_empty() {
        p.console.pages.push(ConsolePage { name: "Page 1".into(), widgets: Vec::new() });
    }
    n
}

pub fn overlaps(a: &[Seg], b: &[Seg]) -> bool {
    a.iter().zip(b).all(|(x, y)| x == y)
}

pub type Soft = Vec<(u32, [f32; 3])>;

fn soft_of(w: &Widget) -> Option<[f32; 3]> {
    match &w.kind {
        WidgetKind::Slider { value, .. } => Some([*value as f32, 0.0, 0.0]),
        WidgetKind::XyPad { x, y, .. } => Some([*x, *y, 0.0]),
        WidgetKind::ColorPicker { color, .. } => Some([color[0] as f32, color[1] as f32, color[2] as f32]),
        _ => None,
    }
}

fn set_soft(w: &mut Widget, v: [f32; 3]) {
    match &mut w.kind {
        WidgetKind::Slider { value, .. } => *value = v[0].clamp(0.0, 255.0) as u8,
        WidgetKind::XyPad { x, y, .. } => {
            *x = v[0];
            *y = v[1];
        }
        WidgetKind::ColorPicker { color, .. } => *color = v.map(|c| c.clamp(0.0, 255.0) as u8),
        _ => {}
    }
}

pub fn soft_values(p: &Project) -> HashMap<u32, [f32; 3]> {
    p.console.pages.iter().flat_map(|p| p.widgets.iter()).filter_map(|w| soft_of(w).map(|v| (w.id, v))).collect()
}

pub fn apply_soft(p: &mut Project, values: &[(u32, [f32; 3])]) {
    if values.is_empty() {
        return;
    }
    let m: HashMap<u32, [f32; 3]> = values.iter().copied().collect();
    for w in p.console.pages.iter_mut().flat_map(|p| p.widgets.iter_mut()) {
        if let Some(v) = m.get(&w.id) {
            set_soft(w, *v);
        }
    }
}

pub fn copy_soft(from: &Project, to: &mut Project) {
    let vals: Soft = soft_values(from).into_iter().collect();
    apply_soft(to, &vals);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Project {
        let mut p = Project::default();
        for i in 1..=6u32 {
            p.fixtures.push(Fixture {
                id: i,
                name: format!("F{i}"),
                manufacturer: "Generic".into(),
                model: "RGB".into(),
                mode: "3".into(),
                universe: 0,
                address: i as u16 * 4,
                channels: crate::fixtures::generic_channels(3),
            });
        }
        let values = (1..=6).map(|f| SceneValue { fixture: f, channel: 0, value: 10 }).collect();
        p.functions.push(Function {
            id: 20,
            name: "Red".into(),
            fade_in: 0.0,
            fade_out: 0.0,
            body: FunctionBody::Scene { values, palettes: vec![] },
        });
        p.console.pages[0].widgets.push(Widget {
            id: 30,
            caption: "A".into(),
            x: 0.0,
            y: 0.0,
            w: 80.0,
            h: 40.0,
            color: None,
            hotkey: None,
            input: None,
            kind: WidgetKind::Slider { mode: SliderMode::GrandMaster, value: 3 },
        });
        p.shows.push(Show {
            id: 40,
            name: "S".into(),
            length: 60.0,
            tracks: vec![
                Track { name: "T".into(), mute: false, lock: false, clips: vec![] },
                Track { name: "U".into(), mute: false, lock: false, clips: vec![] },
            ],
            audio: None,
        });
        p
    }

    fn roundtrip(a: &Project, b: &Project) -> Vec<Op> {
        let ops = diff_project(a, b);
        let text = serde_json::to_string(&ops).unwrap();
        let ops: Vec<Op> = serde_json::from_str(&text).unwrap();
        let mut x = a.clone();
        apply_project(&mut x, &ops);
        x.next_id = b.next_id;
        assert_eq!(&x, b);
        let mut y = b.clone();
        apply_project(&mut y, &diff_project(b, a));
        y.next_id = a.next_id;
        assert_eq!(&y, a);
        ops
    }

    #[test]
    fn diff_and_apply_match() {
        let a = demo();
        assert!(diff_project(&a, &a).is_empty());
        let mut b = a.clone();
        b.fixtures[2].address = 99;
        b.fixtures.remove(4);
        let f = b.fixtures.remove(0);
        b.fixtures.push(f);
        b.fixtures.insert(1, Fixture { id: 77, name: "new".into(), ..a.fixtures[0].clone() });
        b.functions[0].body = FunctionBody::Collection { members: vec![1, 2] };
        b.console.pages[0].widgets[0].x = 50.0;
        b.bpm = 140.0;
        b.name = "Other".into();
        b.universes[0].outputs[0].target = "10.0.0.5".into();
        b.shows[0].tracks[0].clips.push(Clip { id: 41, function: 20, start: 1.0, duration: 2.0, fade_in: 0.0, fade_out: 0.0, color: None });
        b.stage.fixtures.push(StageFixture::at(3, [1.0, 2.0, 3.0]));
        roundtrip(&a, &b);
        let mut c = b.clone();
        let clip = c.shows[0].tracks[0].clips.remove(0);
        c.shows[0].tracks[1].clips.push(clip);
        c.console.pages.push(ConsolePage { name: "P2".into(), widgets: vec![] });
        c.stage.fixtures[0].pos[1] = 9.0;
        roundtrip(&b, &c);
    }

    #[test]
    fn edits_of_two_people_merge() {
        let a = demo();
        let mut x = a.clone();
        let mut y = a.clone();
        x.fixtures[0].name = "Left".into();
        y.fixtures[0].address = 200;
        if let FunctionBody::Scene { values, .. } = &mut x.functions[0].body {
            values[0].value = 200;
        }
        if let FunctionBody::Scene { values, .. } = &mut y.functions[0].body {
            values[5].value = 90;
        }
        let ops = diff_project(&a, &x);
        assert!(ops.len() == 2);
        let mut m = y.clone();
        apply_project(&mut m, &ops);
        assert_eq!((m.fixtures[0].name.as_str(), m.fixtures[0].address), ("Left", 200));
        let FunctionBody::Scene { values, .. } = &m.functions[0].body else { panic!() };
        assert_eq!((values[0].value, values[5].value), (200, 90));
    }

    #[test]
    fn missing_targets_are_ignored() {
        let a = demo();
        let mut b = a.clone();
        b.fixtures[3].name = "x".into();
        let ops = diff_project(&a, &b);
        let mut c = a.clone();
        c.fixtures.remove(3);
        let want = c.clone();
        assert_eq!(apply_project(&mut c, &ops), 0);
        assert_eq!(c, want);
        let bad =
            vec![Op { path: vec![key("fixtures"), Seg::Item("1".into()), key("address")], edit: Edit::Set(Value::String("no".into())) }];
        assert_eq!(apply_project(&mut c, &bad), 0);
        assert_eq!(c, want);
    }

    #[test]
    fn soft_values_travel_separately() {
        let a = demo();
        let mut b = a.clone();
        apply_soft(&mut b, &[(30, [200.0, 0.0, 0.0])]);
        assert_eq!(soft_values(&b)[&30][0], 200.0);
        copy_soft(&a, &mut b);
        assert_eq!(a, b);
    }
}
