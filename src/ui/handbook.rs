use super::{theme, App};
use crate::i18n::t;
use egui::text::LayoutJob;
use egui::{Color32, FontId, RichText, TextFormat};

#[derive(Default)]
pub struct State {
    search: String,
    jump: Option<usize>,
    current: usize,
    images: std::collections::HashMap<String, egui::TextureHandle>,
    back: Vec<usize>,
    last_search: String,
}

pub const IMAGES: [(&str, &[u8]); 7] = [
    ("main", include_bytes!("../../handbook/img/main.png")),
    ("gallery", include_bytes!("../../handbook/img/gallery.png")),
    ("desk", include_bytes!("../../handbook/img/desk.png")),
    ("show", include_bytes!("../../handbook/img/show.png")),
    ("io", include_bytes!("../../handbook/img/io.png")),
    ("effect", include_bytes!("../../handbook/img/effect.png")),
    ("stage", include_bytes!("../../handbook/img/stage.png")),
];

fn texture(app: &mut App, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
    if let Some(t) = app.hb.images.get(name) {
        return Some(t.clone());
    }
    let bytes = IMAGES.iter().find(|(n, _)| *n == name)?.1;
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let ci = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let tex = ctx.load_texture(format!("hb_{name}"), ci, egui::TextureOptions::LINEAR);
    app.hb.images.insert(name.to_string(), tex.clone());
    Some(tex)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(u8, String),
    Para(String),
    Bullet(String),
    Numbered(String, String),
    Code(String),
    Image(String, String),
    Icons,
    Rule,
}

pub fn parse(md: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut para = String::new();
    let mut code: Option<String> = None;
    let flush = |para: &mut String, out: &mut Vec<Block>| {
        if !para.trim().is_empty() {
            out.push(Block::Para(para.trim().to_string()));
        }
        para.clear();
    };
    for line in md.lines() {
        if let Some(c) = code.as_mut() {
            if line.trim_start().starts_with("```") {
                out.push(Block::Code(c.trim_end().to_string()));
                code = None;
            } else {
                c.push_str(line);
                c.push('\n');
            }
            continue;
        }
        let l = line.trim();
        if l.starts_with("```") {
            flush(&mut para, &mut out);
            code = Some(String::new());
        } else if l.is_empty() {
            flush(&mut para, &mut out);
        } else if l == "[[icons]]" {
            flush(&mut para, &mut out);
            out.push(Block::Icons);
        } else if let Some(rest) = l.strip_prefix("![").and_then(|r| r.strip_suffix(')')) {
            flush(&mut para, &mut out);
            if let Some((cap, src)) = rest.split_once("](") {
                out.push(Block::Image(src.trim_start_matches("img:").to_string(), cap.to_string()));
            }
        } else if l == "---" {
            flush(&mut para, &mut out);
            out.push(Block::Rule);
        } else if let Some(h) = l.strip_prefix("### ") {
            flush(&mut para, &mut out);
            out.push(Block::Heading(3, h.to_string()));
        } else if let Some(h) = l.strip_prefix("## ") {
            flush(&mut para, &mut out);
            out.push(Block::Heading(2, h.to_string()));
        } else if let Some(h) = l.strip_prefix("# ") {
            flush(&mut para, &mut out);
            out.push(Block::Heading(1, h.to_string()));
        } else if let Some(b) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
            flush(&mut para, &mut out);
            out.push(Block::Bullet(b.to_string()));
        } else if let Some((n, rest)) = l.split_once(". ").filter(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
            flush(&mut para, &mut out);
            out.push(Block::Numbered(n.to_string(), rest.to_string()));
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(l);
        }
    }
    flush(&mut para, &mut out);
    out
}

pub enum Seg {
    Text(LayoutJob),
    Link(String, String),
}

fn mark(text: &str, words: &[String]) -> Vec<bool> {
    let lower: Vec<char> = text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
    let mut hit = vec![false; lower.len()];
    for w in words {
        let w: Vec<char> = w.chars().collect();
        if w.is_empty() || w.len() > lower.len() {
            continue;
        }
        for i in 0..=lower.len() - w.len() {
            if lower[i..i + w.len()] == w[..] {
                for h in hit.iter_mut().skip(i).take(w.len()) {
                    *h = true;
                }
            }
        }
    }
    hit
}

pub fn strip_links(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 1..];
        if let Some((label, after)) = tail.split_once("](") {
            if let Some((_, after2)) = after.split_once(')') {
                if !label.contains('[') {
                    out.push_str(label);
                    rest = after2;
                    continue;
                }
            }
        }
        out.push('[');
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn inline(text: &str, size: f32, color: Color32, words: &[String]) -> Vec<Seg> {
    let mut segs = Vec::new();
    let mut job = LayoutJob::default();
    let mut bold = false;
    let mut code = false;
    let mut buf = String::new();
    let push = |job: &mut LayoutJob, s: &str, bold: bool, code: bool| {
        if s.is_empty() {
            return;
        }
        let base = if code {
            TextFormat { font_id: FontId::monospace(size - 1.0), color: theme::ACCENT(), background: theme::BG(), ..Default::default() }
        } else {
            TextFormat { font_id: FontId::proportional(size), color: if bold { theme::STRONG() } else { color }, ..Default::default() }
        };
        let hits = mark(s, words);
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let h = hits[i];
            let mut j = i;
            while j < chars.len() && hits[j] == h {
                j += 1;
            }
            let part: String = chars[i..j].iter().collect();
            let mut f = base.clone();
            if h {
                f.background = theme::YELLOW.gamma_multiply(0.45);
                f.color = theme::STRONG();
            }
            job.append(&part, 0.0, f);
            i = j;
        }
    };
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !code && chars[i] == '[' {
            let rest: String = chars[i + 1..].iter().collect();
            if let Some((label, after)) = rest.split_once("](") {
                if let Some((target, _)) = after.split_once(')') {
                    if !label.contains('[') && !label.contains(']') {
                        push(&mut job, &buf, bold, code);
                        buf.clear();
                        if !job.text.is_empty() {
                            segs.push(Seg::Text(std::mem::take(&mut job)));
                        }
                        segs.push(Seg::Link(label.to_string(), target.to_string()));
                        i += 1 + label.chars().count() + 2 + target.chars().count() + 1;
                        continue;
                    }
                }
            }
        }
        if !code && i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            push(&mut job, &buf, bold, code);
            buf.clear();
            bold = !bold;
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            push(&mut job, &buf, bold, code);
            buf.clear();
            code = !code;
            i += 1;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    push(&mut job, &buf, bold, code);
    if !job.text.is_empty() {
        segs.push(Seg::Text(job));
    }
    segs
}

enum Click {
    Heading(usize),
    Tab(super::Tab),
}

fn find_heading(blocks: &[Block], target: &str) -> Option<usize> {
    let want = target.trim_start_matches('#').trim().to_lowercase();
    blocks
        .iter()
        .position(|b| matches!(b, Block::Heading(_, h) if h.to_lowercase() == want))
        .or_else(|| blocks.iter().position(|b| matches!(b, Block::Heading(_, h) if h.to_lowercase().starts_with(&want))))
}

fn rich(ui: &mut egui::Ui, segs: Vec<Seg>, blocks: &[Block], click: &mut Option<Click>) -> egui::Response {
    if segs.len() == 1 {
        if let Some(Seg::Text(job)) = segs.into_iter().next() {
            return ui.add(egui::Label::new(job).wrap());
        }
        return ui.label("");
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for seg in segs {
            match seg {
                Seg::Text(job) => {
                    ui.add(egui::Label::new(job).wrap());
                }
                Seg::Link(label, target) => {
                    let mut job = LayoutJob::default();
                    job.append(
                        &label,
                        0.0,
                        TextFormat {
                            font_id: FontId::proportional(13.5),
                            color: theme::BLUE,
                            underline: egui::Stroke::new(1.0_f32, theme::BLUE.gamma_multiply(0.6)),
                            ..Default::default()
                        },
                    );
                    let r = ui.add(egui::Label::new(job).sense(egui::Sense::click()));
                    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if r.clicked() {
                        if let Some(tab) = target.strip_prefix("tab:") {
                            use super::Tab::*;
                            let t = match tab {
                                "fixtures" => Some(Fixtures),
                                "functions" => Some(Functions),
                                "console" => Some(Console),
                                "desk" => Some(Desk),
                                "io" => Some(Io),
                                "monitor" => Some(Monitor),
                                "show" => Some(Show),
                                "stage" => Some(Stage),
                                _ => None,
                            };
                            if let Some(t) = t {
                                *click = Some(Click::Tab(t));
                            }
                        } else if let Some(i) = find_heading(blocks, &target) {
                            *click = Some(Click::Heading(i));
                        }
                    }
                }
            }
        }
    })
    .response
}

fn icon_legend(ui: &mut egui::Ui) -> egui::Response {
    use crate::fixtures::ChannelKind;
    ui.vertical(|ui| {
        egui::Grid::new("hb_icons").num_columns(4).spacing([14.0, 6.0]).show(ui, |ui| {
            for (n, k) in ChannelKind::ALL.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                ui.painter().rect_filled(r.expand(3.0), theme::R, theme::CARD());
                super::icons::paint(ui.painter(), r, *k, theme::n(190, 190, 200));
                ui.label(RichText::new(t(k.key())).color(theme::TEXT()));
                if n % 2 == 1 {
                    ui.end_row();
                }
            }
        });
        ui.add_space(6.0);
    })
    .response
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let blocks = parse(&crate::i18n::handbook());
    let q = app.hb.search.to_lowercase();
    let words: Vec<String> = q.split_whitespace().map(|w| w.to_string()).collect();
    let mut visible = vec![true; blocks.len()];
    let mut hits = vec![0usize; blocks.len()];
    let mut click: Option<Click> = None;
    if !words.is_empty() {
        let mut start = 0;
        let mut i = 0;
        while i <= blocks.len() {
            let boundary = i == blocks.len() || matches!(blocks[i], Block::Heading(l, _) if l <= 3);
            if boundary && i > start {
                let text: String = blocks[start..i]
                    .iter()
                    .map(|b| match b {
                        Block::Heading(_, s) | Block::Para(s) | Block::Bullet(s) | Block::Code(s) | Block::Numbered(_, s) => {
                            strip_links(s).to_lowercase()
                        }
                        Block::Image(_, c) => c.to_lowercase(),
                        Block::Icons => {
                            crate::fixtures::ChannelKind::ALL.iter().map(|k| t(k.key()).to_lowercase()).collect::<Vec<_>>().join(" ")
                        }
                        Block::Rule => String::new(),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let hit = words.iter().all(|w| text.contains(w.as_str()));
                if hit {
                    hits[start] = words.iter().map(|w| text.matches(w.as_str()).count()).sum();
                }
                for v in visible.iter_mut().take(i).skip(start) {
                    *v = hit;
                }
                start = i;
            }
            i += 1;
        }
        let mut parent = None;
        for i in 0..blocks.len() {
            match blocks[i] {
                Block::Heading(2, _) | Block::Heading(1, _) => parent = Some(i),
                Block::Heading(3, _) if visible[i] => {
                    if let Some(p) = parent {
                        visible[p] = true;
                    }
                }
                _ => {}
            }
        }
    }
    if app.hb.last_search != app.hb.search {
        app.hb.last_search = app.hb.search.clone();
        if let Some(i) = (0..blocks.len()).find(|&i| hits[i] > 0) {
            app.hb.jump = Some(i);
        }
    }
    let mut numbers: Vec<String> = vec![String::new(); blocks.len()];
    let (mut ch, mut sub) = (0, 0);
    for (i, b) in blocks.iter().enumerate() {
        if let Block::Heading(l, _) = b {
            if *l == 2 {
                ch += 1;
                sub = 0;
                numbers[i] = format!("{ch}");
            } else if *l == 3 {
                sub += 1;
                numbers[i] = format!("{ch}.{sub}");
            }
        }
    }
    let full = ui.max_rect();
    let nav = egui::Rect::from_min_size(full.min, egui::vec2(280.0, full.height()));
    let body = egui::Rect::from_min_max(egui::pos2(nav.right() + 1.0, full.top()), full.max);
    ui.painter().rect_filled(nav, egui::CornerRadius { sw: 3, ..Default::default() }, theme::BG().lerp_to_gamma(theme::PANEL(), 0.5));
    ui.painter().line_segment([nav.right_top(), nav.right_bottom()], egui::Stroke::new(1.0_f32, theme::LINE()));
    let current = app.hb.current;
    ui.scope_builder(egui::UiBuilder::new().max_rect(nav.shrink2(egui::vec2(0.0, 10.0))), |ui| {
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            let r =
                ui.add(egui::TextEdit::singleline(&mut app.hb.search).hint_text(t("handbook.search")).desired_width(nav.width() - 24.0));
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(i) = (0..blocks.len()).find(|&i| hits[i] > 0) {
                    app.hb.jump = Some(i);
                }
            }
        });
        if !words.is_empty() {
            let total: usize = hits.iter().sum();
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                let msg = if total == 0 { t("handbook.no_hits") } else { crate::i18n::tf("handbook.hits", &[("n", total.to_string())]) };
                ui.label(RichText::new(msg).size(11.5).color(if total == 0 { theme::YELLOW } else { theme::DIM() }));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(12.0);
                    if ui.small_button(t("handbook.clear")).clicked() {
                        app.hb.search.clear();
                    }
                });
            });
        }
        if !app.hb.back.is_empty() && words.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                if ui.small_button(t("handbook.back")).clicked() {
                    app.hb.jump = app.hb.back.pop();
                }
            });
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical().id_salt("hb_toc").auto_shrink([false; 2]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, b) in blocks.iter().enumerate() {
                if let Block::Heading(l, s) = b {
                    if *l < 2 || !visible[i] {
                        continue;
                    }
                    let mut label = format!("{}   {}", numbers[i], s);
                    if hits[i] > 0 {
                        label = format!("{label}  ({})", hits[i]);
                    }
                    let r = theme::nav_item(ui, &label, current == i, if *l == 3 { 18.0 } else { 0.0 });
                    if r.clicked() {
                        app.hb.jump = Some(i);
                        app.hb.current = i;
                    }
                }
            }
        });
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(body.shrink2(egui::vec2(28.0, 12.0))), |ui| {
        let text_w = (body.width() - 72.0).clamp(300.0, 860.0);
        egui::ScrollArea::vertical().id_salt("hb_body").auto_shrink([false; 2]).show(ui, |ui| {
            ui.set_width(text_w);
            let top = ui.clip_rect().top() + 40.0;
            let jump = app.hb.jump.take();
            let mut seen = None;
            for (i, b) in blocks.iter().enumerate() {
                if !visible[i] {
                    continue;
                }
                let r = match b {
                    Block::Heading(l, s) => {
                        ui.add_space(match l {
                            1 => 4.0,
                            2 => 18.0,
                            _ => 10.0,
                        });
                        let size = match l {
                            1 => 22.0,
                            2 => 18.0,
                            _ => 14.5,
                        };
                        let text = if numbers[i].is_empty() { s.clone() } else { format!("{}   {}", numbers[i], s) };
                        let r = ui.add(egui::Label::new(RichText::new(text).size(size).strong().color(theme::STRONG())).wrap());
                        if *l <= 2 {
                            let (line, _) = ui.allocate_exact_size(egui::vec2(text_w, 1.0), egui::Sense::hover());
                            ui.painter().rect_filled(line, egui::CornerRadius::ZERO, theme::LINE());
                        }
                        ui.add_space(4.0);
                        if *l >= 2 && r.rect.top() <= top {
                            seen = Some(i);
                        }
                        r
                    }
                    Block::Para(s) => {
                        let r = rich(ui, inline(s, 13.5, theme::TEXT(), &words), &blocks, &mut click);
                        ui.add_space(4.0);
                        r
                    }
                    Block::Bullet(s) => {
                        ui.horizontal_top(|ui| {
                            ui.add_space(6.0);
                            ui.label(RichText::new("–").color(theme::DIM()));
                            ui.vertical(|ui| rich(ui, inline(s, 13.5, theme::TEXT(), &words), &blocks, &mut click));
                        })
                        .response
                    }
                    Block::Numbered(n, s) => {
                        ui.horizontal_top(|ui| {
                            ui.add_space(6.0);
                            ui.label(RichText::new(format!("{n}.")).monospace().color(theme::ACCENT()));
                            ui.vertical(|ui| rich(ui, inline(s, 13.5, theme::TEXT(), &words), &blocks, &mut click));
                        })
                        .response
                    }
                    Block::Image(name, cap) => {
                        ui.add_space(6.0);
                        let r = match texture(app, ui.ctx(), name) {
                            Some(tex) => {
                                let sz = tex.size_vec2();
                                let w = sz.x.min(text_w);
                                let r = ui.add(egui::Image::new(&tex).fit_to_exact_size(egui::vec2(w, sz.y * w / sz.x)));
                                ui.painter().rect_stroke(
                                    r.rect,
                                    theme::R,
                                    egui::Stroke::new(1.0_f32, theme::LINE()),
                                    egui::StrokeKind::Outside,
                                );
                                r
                            }
                            None => ui.label(RichText::new(format!("[{name}]")).color(theme::DIM())),
                        };
                        if !cap.is_empty() {
                            ui.add(
                                egui::Label::new(
                                    inline(cap, 12.0, theme::DIM(), &words)
                                        .into_iter()
                                        .find_map(|s| match s {
                                            Seg::Text(j) => Some(j),
                                            _ => None,
                                        })
                                        .unwrap_or_default(),
                                )
                                .wrap(),
                            );
                        }
                        ui.add_space(6.0);
                        r
                    }
                    Block::Icons => icon_legend(ui),
                    Block::Code(s) => {
                        egui::Frame::new()
                            .fill(theme::BG())
                            .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
                            .corner_radius(theme::R)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.label(RichText::new(s).monospace().color(theme::TEXT()));
                            })
                            .response
                    }
                    Block::Rule => ui.separator(),
                };
                if jump == Some(i) {
                    r.scroll_to_me(Some(egui::Align::TOP));
                }
            }
            if jump.is_none() {
                if let Some(i) = seen {
                    app.hb.current = i;
                }
            }
            ui.add_space(ui.clip_rect().height() * 0.6);
        });
    });
    match click {
        Some(Click::Heading(i)) => {
            app.hb.back.push(app.hb.current);
            app.hb.search.clear();
            app.hb.jump = Some(i);
            app.hb.current = i;
        }
        Some(Click::Tab(tab)) => {
            app.tab = tab;
            app.overlay = None;
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_markdown() {
        let b = parse("# A\n\ntext one\nline two\n\n- item\n1. first\n```\ncode\n```\n## B");
        assert_eq!(b[0], Block::Heading(1, "A".into()));
        assert_eq!(b[1], Block::Para("text one line two".into()));
        assert_eq!(b[2], Block::Bullet("item".into()));
        assert_eq!(b[3], Block::Numbered("1".into(), "first".into()));
        assert_eq!(b[4], Block::Code("code".into()));
        assert_eq!(b[5], Block::Heading(2, "B".into()));
    }

    #[test]
    fn links_and_images() {
        let b = parse("See [Show tab](#Show) now.\n\n![The window](img:main)\n\n[[icons]]");
        assert_eq!(b[1], Block::Image("main".into(), "The window".into()));
        assert_eq!(b[2], Block::Icons);
        assert_eq!(strip_links("See [Show tab](#Show) now."), "See Show tab now.");
        let segs = inline("a [b](#c) d", 13.0, Color32::WHITE, &[]);
        assert_eq!(segs.len(), 3);
        assert!(matches!(&segs[1], Seg::Link(l, t) if l == "b" && t == "#c"));
    }

    #[test]
    fn handbook_links_resolve() {
        for lang in ["en", "de"] {
            let md = std::fs::read_to_string(format!("handbook/{lang}.md")).unwrap();
            let blocks = parse(&md);
            for b in &blocks {
                let text = match b {
                    Block::Para(s) | Block::Bullet(s) | Block::Numbered(_, s) => s,
                    _ => continue,
                };
                for seg in inline(text, 13.0, Color32::WHITE, &[]) {
                    if let Seg::Link(_, target) = seg {
                        if target.starts_with('#') {
                            assert!(find_heading(&blocks, &target).is_some(), "{lang}: broken link {target}");
                        } else {
                            assert!(target.starts_with("tab:"), "{lang}: odd link {target}");
                        }
                    }
                    if let Block::Image(n, _) = b {
                        assert!(IMAGES.iter().any(|(k, _)| k == n), "{lang}: missing image {n}");
                    }
                }
            }
            for b in &blocks {
                if let Block::Image(n, _) = b {
                    assert!(IMAGES.iter().any(|(k, _)| k == n), "{lang}: missing image {n}");
                }
            }
        }
    }
}
