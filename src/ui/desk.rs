use super::{theme, App};
use crate::i18n::{t, tf};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

#[derive(Default)]
pub struct State {
    universe: usize,
    goto: u16,
    jump: Option<f32>,
    editing: Option<(usize, usize, String, bool)>,
}

pub fn fmt_value(v: u8, percent: bool) -> String {
    if percent {
        format!("{:.0}%", v as f32 / 2.55)
    } else {
        format!("{v:>3}")
    }
}

fn parse_value(text: &str, percent: bool) -> Option<u8> {
    let t = text.trim().trim_end_matches('%').replace(',', ".");
    let v: f32 = t.parse().ok()?;
    let raw = if percent { v * 2.55 } else { v };
    Some(raw.round().clamp(0.0, 255.0) as u8)
}

const STEP: f32 = 52.0;
const STRIP: f32 = 48.0;
const BAND: f32 = 30.0;

struct ChannelInfo {
    fixture: String,
    channel: String,
    color: [u8; 3],
    kind: crate::fixtures::ChannelKind,
    caps: Vec<(u8, u8, String)>,
}

fn truncate(p: &egui::Painter, text: &str, font: FontId, width: f32) -> String {
    if p.layout_no_wrap(text.to_string(), font.clone(), theme::STRONG()).size().x <= width {
        return text.to_string();
    }
    let mut s: String = text.to_string();
    while !s.is_empty() {
        s.pop();
        let candidate = format!("{s}…");
        if p.layout_no_wrap(candidate.clone(), font.clone(), theme::STRONG()).size().x <= width {
            return candidate;
        }
    }
    String::new()
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    egui::TopBottomPanel::bottom("pal_pool_panel")
        .resizable(true)
        .default_height(236.0)
        .height_range(90.0..=420.0)
        .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::symmetric(8, 2)))
        .show_inside(ui, |ui| super::palettes::pool(app, ui));
    let nu = app.project.universes.len();
    app.desk.universe = app.desk.universe.min(nu.saturating_sub(1));
    let u = app.desk.universe;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("desk_u")
            .width(180.0)
            .selected_text(app.project.universes.get(u).map(|x| x.name.clone()).unwrap_or_default())
            .show_ui(ui, |ui| {
                for (i, x) in app.project.universes.iter().enumerate() {
                    ui.selectable_value(&mut app.desk.universe, i, &x.name);
                }
            });
        ui.separator();
        ui.label(RichText::new(t("desk.goto")).color(theme::DIM()));
        if app.desk.goto == 0 {
            app.desk.goto = 1;
        }
        let r = ui.add(egui::DragValue::new(&mut app.desk.goto).range(1..=512).speed(1.0));
        if r.changed() || r.lost_focus() {
            app.desk.jump = Some((app.desk.goto as f32 - 1.0) * STEP);
        }
        for ch in [1u16, 129, 257, 385] {
            if ui.small_button(format!("{}–{}", ch, ch + 127)).on_hover_text(tf("desk.jump_tip", &[("c", ch.to_string())])).clicked() {
                app.desk.goto = ch;
                app.desk.jump = Some((ch as f32 - 1.0) * STEP);
            }
        }
        ui.separator();
        if ui.button(t("desk.release_universe")).on_hover_text(t("desk.release_universe_tip")).clicked() {
            app.engine.with(|e| e.clear_programmer(Some(u)));
        }
        if ui.button(t("desk.release_all")).on_hover_text(t("desk.release_all_tip")).clicked() {
            super::console::release_all_presets(app);
            app.engine.with(|e| e.clear_programmer(None));
        }
        theme::hint(ui, &t("desk.hint"));
        let used = app.engine.with(|e| (0..512).filter(|c| e.programmer(u, *c).is_some()).count());
        if used > 0 {
            ui.label(RichText::new(tf("desk.active", &[("n", used.to_string())])).color(theme::ACCENT()));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut pct = app.settings.desk_percent;
            let r1 = ui.selectable_label(pct, "%");
            let r2 = ui.selectable_label(!pct, "0–255");
            if r1.on_hover_text(t("desk.show_percent")).clicked() {
                pct = true;
            }
            if r2.on_hover_text(t("desk.show_raw")).clicked() {
                pct = false;
            }
            ui.label(RichText::new(t("desk.show_as")).color(theme::DIM()));
            if pct != app.settings.desk_percent {
                app.settings.desk_percent = pct;
                app.settings.save();
            }
        });
    });
    ui.add_space(6.0);
    let (out, prog): (Vec<u8>, Vec<Option<u8>>) = app.engine.with(|e| {
        let o = e.output.get(u).map(|x| x.to_vec()).unwrap_or_else(|| vec![0; 512]);
        let p = (0..512).map(|c| e.programmer(u, c)).collect();
        (o, p)
    });
    let mut info: Vec<Option<ChannelInfo>> = (0..512).map(|_| None).collect();
    let mut fixtures: Vec<(usize, usize, String)> = Vec::new();
    for f in app.project.fixtures.iter().filter(|f| f.universe == u) {
        let start = f.address as usize - 1;
        for (i, c) in f.channels.iter().enumerate() {
            if let Some(slot) = info.get_mut(start + i) {
                *slot = Some(ChannelInfo {
                    fixture: f.name.clone(),
                    channel: c.name.clone(),
                    color: c.kind.color(),
                    kind: c.kind,
                    caps: c.capabilities.iter().map(|k| (k.min, k.max, k.name.clone())).collect(),
                });
            }
        }
        fixtures.push((start, (start + f.channels.len()).min(512), f.name.clone()));
    }
    let height = ui.available_height().max(260.0);
    let mut area = egui::ScrollArea::horizontal().id_salt(("desk", u)).auto_shrink([false; 2]);
    if let Some(x) = app.desk.jump.take() {
        area = area.horizontal_scroll_offset(x);
    }
    area.show_viewport(ui, |ui, viewport| {
        let total = Vec2::new(512.0 * STEP + 8.0, height - 16.0);
        let (full, _) = ui.allocate_exact_size(total, Sense::hover());
        let origin = full.min;
        let first = ((viewport.min.x / STEP).floor().max(0.0)) as usize;
        let last = (((viewport.max.x / STEP).ceil()) as usize).min(512);
        let p = ui.painter().clone();
        let band_bottom = origin.y + BAND;
        let bottom = origin.y + full.height();
        let mut frames = Vec::new();
        for (k, (start, end, name)) in fixtures.iter().enumerate() {
            if *end <= first || *start >= last {
                continue;
            }
            let x0 = origin.x + *start as f32 * STEP - 2.0;
            let x1 = origin.x + *end as f32 * STEP - (STEP - STRIP) + 2.0;
            let active = (*start..*end).any(|c| prog[c].is_some());
            let body = Rect::from_min_max(Pos2::new(x0, origin.y + 4.0), Pos2::new(x1, bottom));
            p.rect_filled(body, CornerRadius::same(3), if k % 2 == 0 { theme::n(36, 36, 40) } else { theme::n(30, 30, 34) });
            let head = Rect::from_min_max(Pos2::new(x0, origin.y + 4.0), Pos2::new(x1, band_bottom - 4.0));
            p.rect_filled(
                head,
                CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 },
                if active { theme::ACCENT_DIM() } else { theme::n(48, 48, 54) },
            );
            let col = if active { theme::ACCENT() } else { theme::n(150, 150, 160) };
            let range = if end - start > 1 { format!("{}–{}", start + 1, end) } else { (start + 1).to_string() };
            let rfont = FontId::monospace(10.5);
            let rw = p.layout_no_wrap(range.clone(), rfont.clone(), theme::DIM()).size().x;
            let font = FontId::proportional(12.0);
            let room = (x1 - x0 - 14.0 - if x1 - x0 > rw + 60.0 { rw + 8.0 } else { 0.0 }).max(10.0);
            let label = truncate(&p, name, font.clone(), room);
            let vis_l = (x0 + 7.0).max(origin.x + viewport.min.x + 6.0);
            p.text(
                Pos2::new(vis_l.min(x1 - 20.0), head.center().y),
                Align2::LEFT_CENTER,
                label,
                font,
                if active { theme::STRONG() } else { theme::TEXT() },
            );
            if x1 - x0 > rw + 60.0 {
                p.text(
                    Pos2::new(x1 - 7.0, head.center().y),
                    Align2::RIGHT_CENTER,
                    range,
                    rfont,
                    if active { theme::ACCENT() } else { theme::DIM() },
                );
            }
            frames.push((body, col, active));
        }
        for c in first..last {
            let strip = Rect::from_min_size(Pos2::new(origin.x + c as f32 * STEP, band_bottom), Vec2::new(STRIP, full.height() - BAND));
            if strip_ui(app, ui, &p, u, c, strip, out[c], prog[c], info[c].as_ref()) {
                let v = prog[c].unwrap_or(out[c]);
                app.desk.editing = Some((u, c, fmt_value(v, app.settings.desk_percent).trim().to_string(), true));
            }
            if let Some((eu, ec, text, focus)) = app.desk.editing.as_mut() {
                if *eu == u && *ec == c {
                    let vbox = Rect::from_center_size(Pos2::new(strip.center().x, strip.bottom() - 18.0), Vec2::new(46.0, 22.0));
                    let r = ui.put(
                        vbox,
                        egui::TextEdit::singleline(text)
                            .horizontal_align(egui::Align::Center)
                            .font(egui::TextStyle::Monospace)
                            .margin(Vec2::new(2.0, 2.0)),
                    );
                    if *focus {
                        r.request_focus();
                        if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), r.id) {
                            let n = text.chars().count();
                            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(n),
                            )));
                            st.store(ui.ctx(), r.id);
                        }
                        *focus = false;
                    }
                    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                    if esc {
                        app.desk.editing = None;
                    } else if r.lost_focus() {
                        let pct = app.settings.desk_percent;
                        if let Some((_, _, text, _)) = app.desk.editing.take() {
                            if let Some(v) = parse_value(&text, pct) {
                                app.engine.with(|e| e.set_programmer(u, c, Some(v)));
                            }
                        }
                    }
                }
            }
        }
        for (body, col, active) in frames {
            p.rect_stroke(
                body,
                CornerRadius::same(3),
                Stroke::new(if active { 1.5_f32 } else { 1.0_f32 }, col.gamma_multiply(0.7)),
                StrokeKind::Outside,
            );
            p.line_segment(
                [Pos2::new(body.right() + 1.0, body.top()), Pos2::new(body.right() + 1.0, body.bottom())],
                Stroke::new(2.0_f32, col),
            );
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn strip_ui(
    app: &App,
    ui: &mut egui::Ui,
    p: &egui::Painter,
    u: usize,
    c: usize,
    strip: Rect,
    out: u8,
    prog: Option<u8>,
    info: Option<&ChannelInfo>,
) -> bool {
    let pct = app.settings.desk_percent;
    let mut edit = false;
    let over = prog.is_some();
    p.rect_filled(strip, theme::R, if over { theme::CARD_HI() } else { theme::CARD() });
    p.rect_stroke(strip, theme::R, Stroke::new(1.0_f32, if over { theme::ACCENT() } else { theme::LINE() }), StrokeKind::Inside);
    let kind = info.map(|i| theme::rgb(i.color)).unwrap_or(theme::LINE());
    p.rect_filled(Rect::from_min_size(strip.min + Vec2::new(1.0, 1.0), Vec2::new(strip.width() - 2.0, 3.0)), CornerRadius::ZERO, kind);
    p.text(
        Pos2::new(strip.center().x, strip.top() + 7.0),
        Align2::CENTER_TOP,
        (c + 1).to_string(),
        FontId::monospace(12.0),
        if over { theme::STRONG() } else { theme::TEXT() },
    );
    if let Some(i) = info {
        let ir = Rect::from_center_size(Pos2::new(strip.center().x, strip.top() + 30.0), Vec2::splat(14.0));
        super::icons::paint(p, ir, i.kind, if over { theme::STRONG() } else { theme::n(175, 175, 185) });
    }
    let short = info.map(|i| truncate(p, &i.channel, FontId::proportional(10.0), strip.width() - 6.0)).unwrap_or_default();
    p.text(Pos2::new(strip.center().x, strip.top() + 40.0), Align2::CENTER_TOP, short, FontId::proportional(10.0), theme::DIM());
    let track =
        Rect::from_min_max(Pos2::new(strip.center().x - 3.0, strip.top() + 60.0), Pos2::new(strip.center().x + 9.0, strip.bottom() - 40.0));
    for k in 0..=10 {
        let y = track.bottom() - track.height() * k as f32 / 10.0;
        let len = if k % 5 == 0 { 8.0 } else { 4.0 };
        p.line_segment(
            [Pos2::new(track.left() - 4.0 - len, y), Pos2::new(track.left() - 4.0, y)],
            Stroke::new(1.0_f32, theme::n(72, 72, 78)),
        );
    }
    p.rect_filled(track, CornerRadius::same(1), theme::n(10, 10, 11));
    p.rect_stroke(track, CornerRadius::same(1), Stroke::new(1.0_f32, theme::n(58, 58, 64)), StrokeKind::Outside);
    let fo = out as f32 / 255.0;
    let fill = Rect::from_min_max(
        Pos2::new(track.left() + 3.0, track.bottom() - (track.height() - 2.0) * fo - 1.0),
        Pos2::new(track.right() - 3.0, track.bottom() - 1.0),
    );
    if out > 0 {
        p.rect_filled(fill, CornerRadius::ZERO, if over { theme::ACCENT() } else { theme::n(120, 120, 128) });
    }
    let val = prog.unwrap_or(out);
    let cy = track.bottom() - track.height() * val as f32 / 255.0;
    let cap = Rect::from_center_size(Pos2::new(track.center().x - 3.0, cy), Vec2::new(36.0, 18.0));
    p.rect_filled(cap.translate(Vec2::new(0.0, 2.0)), CornerRadius::same(2), Color32::from_black_alpha(120));
    p.rect_filled(cap, CornerRadius::same(2), theme::n(58, 58, 64));
    p.rect_filled(
        Rect::from_min_max(cap.min, Pos2::new(cap.right(), cap.center().y)),
        CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 },
        theme::n(78, 78, 86),
    );
    p.line_segment(
        [Pos2::new(cap.left() + 4.0, cy), Pos2::new(cap.right() - 4.0, cy)],
        Stroke::new(2.0_f32, if over { theme::ACCENT() } else { theme::n(220, 220, 226) }),
    );
    for dy in [-5.0, 5.0] {
        p.line_segment(
            [Pos2::new(cap.left() + 8.0, cy + dy), Pos2::new(cap.right() - 8.0, cy + dy)],
            Stroke::new(1.0_f32, theme::n(40, 40, 44)),
        );
    }
    p.rect_stroke(
        cap,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, if over { theme::ACCENT() } else { theme::n(24, 24, 26) }),
        StrokeKind::Inside,
    );
    let vbox = Rect::from_center_size(Pos2::new(strip.center().x, strip.bottom() - 18.0), Vec2::new(38.0, 20.0));
    p.rect_filled(vbox, theme::R, theme::BG());
    p.rect_stroke(vbox, theme::R, Stroke::new(1.0_f32, theme::LINE()), StrokeKind::Inside);
    p.text(
        vbox.center(),
        Align2::CENTER_CENTER,
        fmt_value(val, pct),
        FontId::monospace(12.0),
        if over { theme::ACCENT() } else { theme::TEXT() },
    );
    let resp = ui.interact(strip, egui::Id::new(("desk", u, c)), Sense::click_and_drag());
    let on_box = resp.interact_pointer_pos().map(|p| vbox.expand(3.0).contains(p)).unwrap_or(false);
    if resp.double_clicked() && on_box {
        edit = true;
    } else if resp.double_clicked() {
        app.engine.with(|e| e.set_programmer(u, c, None));
    } else if on_box && resp.clicked() {
    } else if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let nf = 1.0 - ((pos.y - track.top()) / track.height()).clamp(0.0, 1.0);
            let v = (nf * 255.0).round() as u8;
            app.engine.with(|e| e.set_programmer(u, c, Some(v)));
        }
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll != 0.0 && !ui.input(|i| i.modifiers.ctrl) {
            let step = if ui.input(|i| i.modifiers.shift) { 10 } else { 1 };
            let nv = (val as i32 + if scroll > 0.0 { step } else { -step }).clamp(0, 255) as u8;
            app.engine.with(|e| e.set_programmer(u, c, Some(nv)));
        }
    }
    resp.context_menu(|ui| {
        for (label, v) in [(t("desk.full"), Some(255u8)), (t("desk.half"), Some(128)), (t("desk.zero"), Some(0)), (t("desk.release"), None)]
        {
            if ui.button(label).clicked() {
                app.engine.with(|e| e.set_programmer(u, c, v));
                ui.close_menu();
            }
        }
    });
    resp.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        match info {
            Some(i) => {
                ui.label(RichText::new(format!("{} – {}", i.fixture, i.channel)).strong().color(theme::STRONG()));
                if let Some(cap) = i.caps.iter().find(|k| (k.0..=k.1).contains(&val)) {
                    ui.label(RichText::new(format!("{}–{}  {}", cap.0, cap.1, cap.2)).color(theme::ACCENT()));
                }
            }
            None => {
                ui.label(RichText::new(tf("desk.channel", &[("c", (c + 1).to_string())])).strong().color(theme::STRONG()));
            }
        }
        ui.label(
            RichText::new(tf(
                "desk.values",
                &[
                    ("o", fmt_value(out, pct).trim().to_string()),
                    ("p", prog.map(|v| fmt_value(v, pct).trim().to_string()).unwrap_or_else(|| "–".into())),
                ],
            ))
            .monospace()
            .color(theme::TEXT()),
        );
        ui.label(RichText::new(t("desk.tip")).color(theme::DIM()));
    });
    edit
}
