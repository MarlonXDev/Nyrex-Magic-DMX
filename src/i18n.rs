use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

const EN: &str = include_str!("../lang/en.json");
const DE: &str = include_str!("../lang/de.json");
const HANDBOOK_EN: &str = include_str!("../handbook/en.md");
const HANDBOOK_DE: &str = include_str!("../handbook/de.md");

#[derive(Clone)]
pub struct Language {
    pub code: String,
    pub name: String,
    pub strings: Arc<HashMap<String, String>>,
    pub handbook: Option<String>,
}

struct State {
    langs: Vec<Language>,
    current: usize,
}

fn state() -> &'static RwLock<State> {
    static S: OnceLock<RwLock<State>> = OnceLock::new();
    S.get_or_init(|| RwLock::new(State { langs: builtin(), current: 0 }))
}

fn parse(text: &str) -> Option<(String, String, HashMap<String, String>)> {
    let map: HashMap<String, String> = serde_json::from_str(text).ok()?;
    let code = map.get("_code")?.clone();
    let name = map.get("_name").cloned().unwrap_or_else(|| code.clone());
    Some((code, name, map))
}

fn builtin() -> Vec<Language> {
    let mut v = Vec::new();
    for (text, hb) in [(EN, HANDBOOK_EN), (DE, HANDBOOK_DE)] {
        if let Some((code, name, map)) = parse(text) {
            v.push(Language { code, name, strings: Arc::new(map), handbook: Some(hb.to_string()) });
        }
    }
    v
}

pub fn load_extra(dirs: &[std::path::PathBuf]) {
    let mut extra = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            match parse(&text) {
                Some((code, name, map)) => {
                    let hb = std::fs::read_to_string(dir.join(format!("handbook.{code}.md"))).ok();
                    extra.push(Language { code, name, strings: Arc::new(map), handbook: hb });
                }
                None => crate::diag::warn(crate::diag::Category::App, format!("language file {} could not be read", p.display())),
            }
        }
    }
    if let Ok(mut s) = state().write() {
        for l in extra {
            if let Some(existing) = s.langs.iter_mut().find(|x| x.code == l.code) {
                let mut merged = (*existing.strings).clone();
                merged.extend(l.strings.iter().map(|(k, v)| (k.clone(), v.clone())));
                existing.strings = Arc::new(merged);
                if l.handbook.is_some() {
                    existing.handbook = l.handbook;
                }
            } else {
                s.langs.push(l);
            }
        }
    }
}

pub fn languages() -> Vec<(String, String)> {
    state().read().map(|s| s.langs.iter().map(|l| (l.code.clone(), l.name.clone())).collect()).unwrap_or_default()
}

pub fn set_language(code: &str) {
    if let Ok(mut s) = state().write() {
        if let Some(i) = s.langs.iter().position(|l| l.code == code) {
            s.current = i;
        }
    }
}

pub fn t(key: &str) -> String {
    let Ok(s) = state().read() else { return key.to_string() };
    if let Some(v) = s.langs[s.current].strings.get(key) {
        return v.clone();
    }
    if let Some(v) = s.langs[0].strings.get(key) {
        return v.clone();
    }
    key.to_string()
}

pub fn tf(key: &str, args: &[(&str, String)]) -> String {
    let mut s = t(key);
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

pub fn handbook() -> String {
    let Ok(s) = state().read() else { return String::new() };
    s.langs[s.current].handbook.clone().or_else(|| s.langs[0].handbook.clone()).unwrap_or_default()
}

pub fn english_keys() -> Vec<String> {
    state().read().map(|s| s.langs[0].strings.keys().cloned().collect()).unwrap_or_default()
}

pub fn t_in(code: &str, key: &str) -> String {
    let Ok(s) = state().read() else { return key.to_string() };
    s.langs.iter().find(|l| l.code == code).and_then(|l| l.strings.get(key).cloned()).unwrap_or_else(|| key.to_string())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    #[test]
    fn languages_have_same_keys() {
        let en: BTreeSet<String> =
            serde_json::from_str::<std::collections::HashMap<String, String>>(super::EN).unwrap().into_keys().collect();
        let de: BTreeSet<String> =
            serde_json::from_str::<std::collections::HashMap<String, String>>(super::DE).unwrap().into_keys().collect();
        let missing: Vec<_> = en.symmetric_difference(&de).collect();
        assert!(missing.is_empty(), "keys differ: {missing:?}");
    }

    #[test]
    fn handbooks_have_same_sections() {
        let count = |s: &str| s.lines().filter(|l| l.starts_with('#')).count();
        assert_eq!(count(super::HANDBOOK_EN), count(super::HANDBOOK_DE));
    }
}
