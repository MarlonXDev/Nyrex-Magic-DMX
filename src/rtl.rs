use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use unicode_bidi::{BidiInfo, Level};

pub fn one_line(text: &str) -> String {
    text.lines().rev().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

pub fn is_rtl(code: &str) -> bool {
    matches!(code, "ar" | "fa" | "ur" | "he")
}

fn reshaper() -> &'static arabic_reshaper::ArabicReshaper<'static> {
    static R: OnceLock<arabic_reshaper::ArabicReshaper<'static>> = OnceLock::new();
    R.get_or_init(arabic_reshaper::ArabicReshaper::new)
}

fn cache() -> &'static Mutex<HashMap<String, String>> {
    static C: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn mirror(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        _ => c,
    }
}

fn wrap(line: &str, max: usize) -> Vec<String> {
    if line.chars().count() <= max {
        return vec![line.to_string()];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in line.split(' ') {
        if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn visual(line: &str) -> String {
    if line.is_empty() {
        return String::new();
    }
    let bi = BidiInfo::new(line, Some(Level::rtl()));
    let Some(para) = bi.paragraphs.first() else { return line.to_string() };
    let (levels, runs) = bi.visual_runs(para, para.range.clone());
    let mut out = String::with_capacity(line.len());
    for run in runs {
        let text = &line[run.clone()];
        if levels[run.start].is_rtl() {
            out.extend(text.chars().rev().map(mirror));
        } else {
            out.push_str(text);
        }
    }
    out
}

pub fn display(text: &str) -> String {
    if let Ok(c) = cache().lock() {
        if let Some(v) = c.get(text) {
            return v.clone();
        }
    }
    let arabic = text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c) || ('\u{0750}'..='\u{077F}').contains(&c));
    let shaped = if arabic { reshaper().reshape(text) } else { text.to_string() };
    let shaped: String = shaped.chars().filter(|c| !matches!(c, '\u{200C}' | '\u{200D}' | '\u{200E}' | '\u{200F}')).collect();
    let mut lines = Vec::new();
    for para in shaped.split('\n') {
        for l in wrap(para, 52) {
            lines.push(visual(&l));
        }
    }
    let out = lines.join("\n");
    if let Ok(mut c) = cache().lock() {
        if c.len() > 20_000 {
            c.clear();
        }
        c.insert(text.to_string(), out.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hebrew_is_reversed_and_latin_kept() {
        let v = display("שלום DMX");
        assert!(v.starts_with("DMX"), "{v}");
        assert!(v.ends_with('ש'), "{v}");
    }

    #[test]
    fn arabic_is_shaped() {
        let v = display("مرحبا");
        assert!(v.chars().all(|c| ('\u{FB50}'..='\u{FEFF}').contains(&c)), "{v:?}");
        let long = display(&"كلمة ".repeat(30));
        assert!(long.lines().count() > 1);
    }
}
