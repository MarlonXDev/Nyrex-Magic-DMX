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
    let mut extra: Vec<Language> = crate::lang_files::EXTRA
        .iter()
        .filter_map(|text| parse(text))
        .map(|(code, name, map)| Language { code, name, strings: Arc::new(map), handbook: None })
        .collect();
    extra.sort_by_key(|l| l.name.to_lowercase());
    v.extend(extra);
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

pub fn english_name(code: &str) -> &'static str {
    match code {
        "en" => "English",
        "de" => "German",
        "fr" => "French",
        "es" => "Spanish",
        "pt-BR" => "Portuguese Brazil",
        "pt-PT" => "Portuguese Portugal",
        "it" => "Italian",
        "nl" => "Dutch",
        "pl" => "Polish",
        "cs" => "Czech",
        "sk" => "Slovak",
        "sl" => "Slovenian",
        "hr" => "Croatian",
        "bs" => "Bosnian",
        "sr" => "Serbian",
        "mk" => "Macedonian",
        "bg" => "Bulgarian",
        "ru" => "Russian",
        "uk" => "Ukrainian",
        "be" => "Belarusian",
        "kk" => "Kazakh",
        "mn" => "Mongolian",
        "hu" => "Hungarian",
        "ro" => "Romanian",
        "el" => "Greek",
        "sv" => "Swedish",
        "da" => "Danish",
        "nb" => "Norwegian",
        "fi" => "Finnish",
        "is" => "Icelandic",
        "et" => "Estonian",
        "lv" => "Latvian",
        "lt" => "Lithuanian",
        "tr" => "Turkish",
        "az" => "Azerbaijani",
        "uz" => "Uzbek",
        "id" => "Indonesian",
        "ms" => "Malay",
        "vi" => "Vietnamese",
        "fil" => "Filipino Tagalog",
        "sw" => "Swahili",
        "ca" => "Catalan",
        "gl" => "Galician",
        "eu" => "Basque",
        "cy" => "Welsh",
        "ga" => "Irish",
        "mt" => "Maltese",
        "sq" => "Albanian",
        "af" => "Afrikaans",
        "zu" => "Zulu",
        "ha" => "Hausa",
        "ja" => "Japanese",
        "zh-CN" => "Chinese Simplified",
        "zh-TW" => "Chinese Traditional",
        "ko" => "Korean",
        "ar" => "Arabic",
        "fa" => "Persian Farsi",
        "ur" => "Urdu",
        "he" => "Hebrew",
        "th" => "Thai",
        "ka" => "Georgian",
        "hy" => "Armenian",
        "am" => "Amharic",
        _ => "",
    }
}

pub fn german_name(code: &str) -> &'static str {
    match code {
        "en" => "Englisch",
        "de" => "Deutsch",
        "fr" => "Französisch",
        "es" => "Spanisch",
        "pt-BR" => "Portugiesisch Brasilien",
        "pt-PT" => "Portugiesisch Portugal",
        "it" => "Italienisch",
        "nl" => "Niederländisch Holländisch",
        "pl" => "Polnisch",
        "cs" => "Tschechisch",
        "sk" => "Slowakisch",
        "sl" => "Slowenisch",
        "hr" => "Kroatisch",
        "bs" => "Bosnisch",
        "sr" => "Serbisch",
        "mk" => "Mazedonisch",
        "bg" => "Bulgarisch",
        "ru" => "Russisch",
        "uk" => "Ukrainisch",
        "be" => "Belarussisch Weißrussisch",
        "kk" => "Kasachisch",
        "mn" => "Mongolisch",
        "hu" => "Ungarisch",
        "ro" => "Rumänisch",
        "el" => "Griechisch",
        "sv" => "Schwedisch",
        "da" => "Dänisch",
        "nb" => "Norwegisch",
        "fi" => "Finnisch",
        "is" => "Isländisch",
        "et" => "Estnisch",
        "lv" => "Lettisch",
        "lt" => "Litauisch",
        "tr" => "Türkisch",
        "az" => "Aserbaidschanisch",
        "uz" => "Usbekisch",
        "id" => "Indonesisch",
        "ms" => "Malaiisch",
        "vi" => "Vietnamesisch",
        "fil" => "Philippinisch Tagalog",
        "sw" => "Suaheli Swahili",
        "ca" => "Katalanisch",
        "gl" => "Galicisch",
        "eu" => "Baskisch",
        "cy" => "Walisisch",
        "ga" => "Irisch",
        "mt" => "Maltesisch",
        "sq" => "Albanisch",
        "af" => "Afrikaans",
        "zu" => "Zulu",
        "ha" => "Hausa",
        "ja" => "Japanisch",
        "zh-CN" => "Chinesisch vereinfacht",
        "zh-TW" => "Chinesisch traditionell",
        "ko" => "Koreanisch",
        "ar" => "Arabisch",
        "fa" => "Persisch Farsi",
        "ur" => "Urdu",
        "he" => "Hebräisch",
        "th" => "Thailändisch",
        "ka" => "Georgisch",
        "hy" => "Armenisch",
        "am" => "Amharisch",
        _ => "",
    }
}

pub fn set_language(code: &str) {
    if let Ok(mut s) = state().write() {
        if let Some(i) = s.langs.iter().position(|l| l.code == code) {
            s.current = i;
        }
    }
}

fn raw(key: &str) -> (String, bool) {
    let Ok(s) = state().read() else { return (key.to_string(), false) };
    let lang = &s.langs[s.current];
    let rtl = crate::rtl::is_rtl(&lang.code);
    if let Some(v) = lang.strings.get(key) {
        return (v.clone(), rtl);
    }
    if let Some(v) = s.langs[0].strings.get(key) {
        return (v.clone(), false);
    }
    (key.to_string(), false)
}

pub fn logical(key: &str) -> String {
    raw(key).0
}

pub fn current_code() -> String {
    state().read().map(|s| s.langs[s.current].code.clone()).unwrap_or_else(|_| "en".into())
}

pub fn t(key: &str) -> String {
    let (v, rtl) = raw(key);
    if rtl && !v.contains('{') {
        crate::rtl::display(&v)
    } else {
        v
    }
}

pub fn tf(key: &str, args: &[(&str, String)]) -> String {
    let (mut s, rtl) = raw(key);
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    if rtl {
        crate::rtl::display(&s)
    } else {
        s
    }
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
    fn all_languages_complete() {
        let ph = |s: &str| {
            let mut v: Vec<String> =
                s.match_indices('{').filter_map(|(i, _)| s[i..].find('}').map(|j| s[i..i + j + 1].to_string())).collect();
            v.sort();
            v
        };
        let en: std::collections::HashMap<String, String> = serde_json::from_str(super::EN).unwrap();
        for text in crate::lang_files::EXTRA.iter().chain([super::DE].iter()) {
            let l: std::collections::HashMap<String, String> = serde_json::from_str(text).unwrap();
            let code = l["_code"].clone();
            for (k, v) in &en {
                if k.starts_with('_') {
                    continue;
                }
                let t = l.get(k).unwrap_or_else(|| panic!("{code}: missing {k}"));
                assert!(!t.trim().is_empty(), "{code}: empty {k}");
                assert_eq!(ph(v), ph(t), "{code}: placeholders in {k}");
            }
        }
    }

    #[test]
    fn handbooks_have_same_sections() {
        let count = |s: &str| s.lines().filter(|l| l.starts_with('#')).count();
        assert_eq!(count(super::HANDBOOK_EN), count(super::HANDBOOK_DE));
    }
}
