const EN: &str = include_str!("../CHANGELOG.md");
const DE: &str = include_str!("../CHANGELOG.de.md");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    New,
    Changed,
    Fixed,
    Removed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub label: Label,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    pub version: String,
    pub date: String,
    pub entries: Vec<Entry>,
}

fn label(word: &str) -> Option<Label> {
    match word.trim().to_ascii_lowercase().as_str() {
        "new" | "neu" | "added" => Some(Label::New),
        "changed" | "change" | "änderung" | "geändert" => Some(Label::Changed),
        "fix" | "fixed" | "behoben" => Some(Label::Fixed),
        "removed" | "entfernt" => Some(Label::Removed),
        _ => None,
    }
}

pub fn parse(text: &str) -> Vec<Version> {
    let mut out: Vec<Version> = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if let Some(h) = l.strip_prefix("## ") {
            let h = h.replace(['[', ']'], "");
            let mut parts = h.splitn(2, " - ");
            let version = parts.next().unwrap_or("").trim().trim_start_matches('v').to_string();
            let date = parts.next().unwrap_or("").trim().to_string();
            out.push(Version { version, date, entries: Vec::new() });
        } else if let Some(item) = l.strip_prefix("- ") {
            let Some(cur) = out.last_mut() else { continue };
            if let Some((head, rest)) = item.split_once(':') {
                if let Some(lb) = label(head) {
                    cur.entries.push(Entry { label: lb, text: rest.trim().to_string() });
                }
            }
        }
    }
    out
}

pub fn versions(lang: &str) -> Vec<Version> {
    parse(if lang == "de" { DE } else { EN })
}

pub fn since(lang: &str, last_seen: &str) -> Vec<Version> {
    versions(lang).into_iter().filter(|v| crate::update::is_newer(&v.version, last_seen)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entries() {
        let v =
            parse("# Changelog\n\n## [0.2.0] - 2026-12-20\n- New: Thing\n- Fix: Bug: details\n\n## [0.1.0] - 2026-12-15\n- Removed: Old\n");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].version, "0.2.0");
        assert_eq!(v[0].entries[1], Entry { label: Label::Fixed, text: "Bug: details".into() });
        assert_eq!(v[1].entries[0].label, Label::Removed);
    }

    #[test]
    fn both_languages_match() {
        let en = versions("en");
        let de = versions("de");
        assert_eq!(en.len(), de.len());
        for (a, b) in en.iter().zip(de.iter()) {
            assert_eq!(a.version, b.version);
            assert_eq!(a.entries.len(), b.entries.len(), "version {}", a.version);
            for (x, y) in a.entries.iter().zip(b.entries.iter()) {
                assert_eq!(x.label, y.label);
            }
        }
    }
}
