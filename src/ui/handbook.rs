use super::{theme, App};
use crate::i18n::t;
use egui::text::LayoutJob;
use egui::{Color32, FontId, RichText, TextFormat};

#[derive(Default)]
pub struct State {
    search: String,
    jump: Option<usize>,
    current: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(u8, String),
    Para(String),
    Bullet(String),
    Numbered(String, String),
    Code(String),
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

fn inline(text: &str, size: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut bold = false;
    let mut code = false;
    let mut buf = String::new();
    let push = |job: &mut LayoutJob, s: &str, bold: bool, code: bool| {
        if s.is_empty() {
            return;
        }
        let fmt = if code {
            TextFormat { font_id: FontId::monospace(size - 1.0), color: theme::ACCENT(), background: theme::BG(), ..Default::default() }
        } else {
            TextFormat { font_id: FontId::proportional(size), color: if bold { theme::STRONG() } else { color }, ..Default::default() }
        };
        job.append(s, 0.0, fmt);
    };
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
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
    job
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let blocks = parse(&crate::i18n::handbook());
    let q = app.hb.search.to_lowercase();
    let mut visible = vec![true; blocks.len()];
    if !q.is_empty() {
        let mut start = 0;
        let mut i = 0;
        while i <= blocks.len() {
            let boundary = i == blocks.len() || matches!(blocks[i], Block::Heading(l, _) if l <= 2);
            if boundary && i > start {
                let hit = blocks[start..i].iter().any(|b| match b {
                    Block::Heading(_, s) | Block::Para(s) | Block::Bullet(s) | Block::Code(s) | Block::Numbered(_, s) => {
                        s.to_lowercase().contains(&q)
                    }
                    Block::Rule => false,
                });
                for v in visible.iter_mut().take(i).skip(start) {
                    *v = hit;
                }
                start = i;
            }
            i += 1;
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
            ui.add(egui::TextEdit::singleline(&mut app.hb.search).hint_text(t("handbook.search")).desired_width(nav.width() - 24.0));
        });
        ui.add_space(8.0);
        egui::ScrollArea::vertical().id_salt("hb_toc").auto_shrink([false; 2]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, b) in blocks.iter().enumerate() {
                if let Block::Heading(l, s) = b {
                    if *l < 2 || !visible[i] {
                        continue;
                    }
                    let label = format!("{}   {}", numbers[i], s);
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
                        let r = ui.add(egui::Label::new(inline(s, 13.5, theme::TEXT())).wrap());
                        ui.add_space(4.0);
                        r
                    }
                    Block::Bullet(s) => {
                        ui.horizontal_top(|ui| {
                            ui.add_space(6.0);
                            ui.label(RichText::new("–").color(theme::DIM()));
                            ui.add(egui::Label::new(inline(s, 13.5, theme::TEXT())).wrap());
                        })
                        .response
                    }
                    Block::Numbered(n, s) => {
                        ui.horizontal_top(|ui| {
                            ui.add_space(6.0);
                            ui.label(RichText::new(format!("{n}.")).monospace().color(theme::ACCENT()));
                            ui.add(egui::Label::new(inline(s, 13.5, theme::TEXT())).wrap());
                        })
                        .response
                    }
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
}
