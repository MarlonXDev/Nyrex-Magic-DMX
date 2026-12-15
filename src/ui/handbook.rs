use super::{theme, App};
use crate::i18n::t;
use egui::text::LayoutJob;
use egui::{Color32, FontId, RichText, TextFormat};

#[derive(Default)]
pub struct State {
    search: String,
    jump: Option<usize>,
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
            TextFormat { font_id: FontId::monospace(size - 1.0), color: theme::ACCENT, background: theme::BG, ..Default::default() }
        } else {
            TextFormat { font_id: FontId::proportional(size), color: if bold { Color32::WHITE } else { color }, ..Default::default() }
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
    egui::SidePanel::left("hb_toc")
        .resizable(true)
        .default_width(250.0)
        .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::same(4)))
        .show_inside(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut app.hb.search).hint_text(t("handbook.search")).desired_width(f32::INFINITY));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                for (i, b) in blocks.iter().enumerate() {
                    if let Block::Heading(l, s) = b {
                        if *l <= 2 && visible[i] {
                            let txt = if *l == 1 { RichText::new(s).strong() } else { RichText::new(format!("   {s}")) };
                            if ui.selectable_label(false, txt).clicked() {
                                app.hb.jump = Some(i);
                            }
                        }
                    }
                }
            });
        });
    egui::CentralPanel::default()
        .frame(egui::Frame::new().inner_margin(egui::Margin { left: 18, right: 18, ..Default::default() }))
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                ui.set_max_width(860.0);
                let jump = app.hb.jump.take();
                for (i, b) in blocks.iter().enumerate() {
                    if !visible[i] {
                        continue;
                    }
                    let r = match b {
                        Block::Heading(l, s) => {
                            ui.add_space(if *l == 1 { 10.0 } else { 8.0 });
                            let size = match l {
                                1 => 21.0,
                                2 => 17.0,
                                _ => 14.5,
                            };
                            let r = ui.label(RichText::new(s).size(size).strong().color(Color32::WHITE));
                            if *l <= 2 {
                                let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                                ui.painter().rect_filled(line, egui::CornerRadius::ZERO, theme::LINE);
                            }
                            ui.add_space(2.0);
                            r
                        }
                        Block::Para(s) => ui.label(inline(s, 13.5, theme::TEXT)),
                        Block::Bullet(s) => {
                            ui.horizontal_top(|ui| {
                                ui.label(RichText::new("–").color(theme::DIM));
                                ui.label(inline(s, 13.5, theme::TEXT));
                            })
                            .response
                        }
                        Block::Numbered(n, s) => {
                            ui.horizontal_top(|ui| {
                                ui.label(RichText::new(format!("{n}.")).monospace().color(theme::DIM));
                                ui.label(inline(s, 13.5, theme::TEXT));
                            })
                            .response
                        }
                        Block::Code(s) => {
                            egui::Frame::new()
                                .fill(theme::BG)
                                .stroke(egui::Stroke::new(1.0_f32, theme::LINE))
                                .corner_radius(theme::R)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(s).monospace().color(theme::TEXT));
                                })
                                .response
                        }
                        Block::Rule => ui.separator(),
                    };
                    if jump == Some(i) {
                        r.scroll_to_me(Some(egui::Align::TOP));
                    }
                }
                ui.add_space(40.0);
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
