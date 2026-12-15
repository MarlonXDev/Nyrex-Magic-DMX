use super::{theme, App};
use crate::fixtures::ChannelKind;
use crate::i18n::{t, tf};
use crate::model::{Fixture, FixtureCategory};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Default, PartialEq, Clone, Copy)]
enum View {
    #[default]
    Channels,
    Fixtures,
    List,
}

#[derive(Default)]
pub struct State {
    universe: usize,
    view: View,
}

fn value_of(f: &Fixture, k: ChannelKind, out: &[[u8; 512]]) -> Option<u8> {
    let i = f.find(k)?;
    let a = f.address as usize - 1 + i;
    out.get(f.universe).and_then(|u| u.get(a)).copied()
}

fn fixture_color(f: &Fixture, out: &[[u8; 512]]) -> Color32 {
    let dim = value_of(f, ChannelKind::Dimmer, out).map(|v| v as f32 / 255.0);
    let rgb = match (value_of(f, ChannelKind::Red, out), value_of(f, ChannelKind::Green, out), value_of(f, ChannelKind::Blue, out)) {
        (Some(r), Some(g), Some(b)) => Some([r, g, b]),
        _ => None,
    };
    let w = value_of(f, ChannelKind::White, out).unwrap_or(0) as f32 / 255.0;
    match rgb {
        Some(c) => {
            let k = dim.unwrap_or(1.0);
            let add = (w * 255.0) as u16;
            Color32::from_rgb(
                ((c[0] as u16 + add).min(255) as f32 * k) as u8,
                ((c[1] as u16 + add).min(255) as f32 * k) as u8,
                ((c[2] as u16 + add).min(255) as f32 * k) as u8,
            )
        }
        None => Color32::from_gray((dim.unwrap_or(w) * 255.0) as u8),
    }
}

fn cat_chip(ui: &mut egui::Ui, c: FixtureCategory) {
    let col = theme::rgb(c.color());
    let text = t(c.key());
    let galley = ui.painter().layout_no_wrap(text.clone(), FontId::proportional(11.0), col);
    let (rect, _) = ui.allocate_exact_size(galley.size() + Vec2::new(12.0, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, theme::R, col.gamma_multiply(0.16));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(11.0), col);
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let nu = app.project.universes.len();
    app.mon.universe = app.mon.universe.min(nu.saturating_sub(1));
    ui.horizontal(|ui| {
        for (v, key, tip) in [
            (View::Channels, "monitor.channels", "monitor.channels_tip"),
            (View::Fixtures, "monitor.fixtures", "monitor.fixtures_tip"),
            (View::List, "monitor.list", "monitor.list_tip"),
        ] {
            let r = ui.selectable_label(app.mon.view == v, t(key));
            if theme::tip(r, &t(key), &t(tip)).clicked() {
                app.mon.view = v;
            }
        }
        if app.mon.view == View::Channels {
            ui.separator();
            egui::ComboBox::from_id_salt("mon_u")
                .width(180.0)
                .selected_text(app.project.universes.get(app.mon.universe).map(|u| u.name.clone()).unwrap_or_default())
                .show_ui(ui, |ui| {
                    for (i, u) in app.project.universes.iter().enumerate() {
                        ui.selectable_value(&mut app.mon.universe, i, &u.name);
                    }
                });
        }
    });
    ui.add_space(6.0);
    let out = app.engine.with(|s| s.output.clone());
    match app.mon.view {
        View::Channels => grid(app, ui, &out),
        View::Fixtures => fixtures(app, ui, &out),
        View::List => list(app, ui, &out),
    }
}

fn legend(ui: &mut egui::Ui, kinds: &[ChannelKind]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        for k in kinds {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(1), theme::rgb(k.color()));
                let short = k.short();
                let label = if short.is_empty() { t(k.key()) } else { format!("{short}  {}", t(k.key())) };
                ui.label(RichText::new(label).size(11.5).color(theme::TEXT()));
            });
        }
    });
}

fn grid(app: &App, ui: &mut egui::Ui, out: &[[u8; 512]]) {
    let u = app.mon.universe;
    let data = out.get(u).copied().unwrap_or([0; 512]);
    let mut owner: Vec<Option<(usize, usize)>> = vec![None; 512];
    let list: Vec<&Fixture> = app.project.fixtures.iter().filter(|f| f.universe == u).collect();
    let mut kinds: Vec<ChannelKind> = Vec::new();
    for (fi, f) in list.iter().enumerate() {
        for (ci, c) in f.channels.iter().enumerate() {
            let a = f.address as usize - 1 + ci;
            if a < 512 {
                owner[a] = Some((fi, ci));
            }
            if !kinds.contains(&c.kind) {
                kinds.push(c.kind);
            }
        }
    }
    kinds.sort_by_key(|k| ChannelKind::ALL.iter().position(|x| x == k));
    if !kinds.is_empty() {
        legend(ui, &kinds);
        ui.add_space(6.0);
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        let cols = 32usize;
        let avail = ui.available_width();
        let cw = (avail / cols as f32).floor().max(30.0);
        let ch = 40.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(cw * cols as f32, ch * 16.0), Sense::hover());
        let p = ui.painter_at(rect);
        for c in 0..512 {
            let x = (c % cols) as f32 * cw;
            let y = (c / cols) as f32 * ch;
            let r = Rect::from_min_size(rect.min + Vec2::new(x, y), Vec2::new(cw - 2.0, ch - 2.0));
            let v = data[c];
            let info = owner[c].map(|(fi, ci)| (fi, ci, list[fi].channels[ci].kind));
            let base = match info {
                Some((fi, _, _)) if fi % 2 == 0 => theme::n(38, 38, 43),
                Some(_) => theme::n(33, 33, 38),
                None => theme::n(24, 24, 26),
            };
            p.rect_filled(r, CornerRadius::ZERO, base);
            if v > 0 {
                let h = (r.height() - 2.0) * v as f32 / 255.0;
                let col = match info {
                    Some((_, _, k)) => theme::rgb(k.color()).gamma_multiply(0.28),
                    None => theme::n(70, 70, 76),
                };
                p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), r.bottom() - h), r.right_bottom()), CornerRadius::ZERO, col);
            }
            if let Some((fi, ci, k)) = info {
                p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 3.0)), CornerRadius::ZERO, theme::rgb(k.color()));
                if ci == 0 {
                    p.line_segment([r.left_top(), r.left_bottom()], Stroke::new(2.0_f32, theme::n(200, 200, 210)));
                }
                let last = ci + 1 == list[fi].channels.len();
                if last {
                    p.line_segment(
                        [r.right_top() + Vec2::new(1.0, 0.0), r.right_bottom() + Vec2::new(1.0, 0.0)],
                        Stroke::new(1.0_f32, theme::n(110, 110, 120)),
                    );
                }
                let short = k.short();
                if !short.is_empty() && cw >= 34.0 {
                    p.text(
                        r.left_bottom() + Vec2::new(3.0, -3.0),
                        Align2::LEFT_BOTTOM,
                        short,
                        FontId::proportional(9.0),
                        theme::rgb(k.color()).gamma_multiply(0.9),
                    );
                }
            }
            p.text(r.left_top() + Vec2::new(3.0, 5.0), Align2::LEFT_TOP, (c + 1).to_string(), FontId::monospace(8.5), theme::DIM());
            p.text(
                r.right_center() + Vec2::new(-4.0, 1.0),
                Align2::RIGHT_CENTER,
                v.to_string(),
                FontId::monospace(11.0),
                if v > 0 { theme::STRONG() } else { theme::n(80, 80, 86) },
            );
        }
        if let Some(pos) = resp.hover_pos() {
            let c = ((pos.y - rect.top()) / ch) as usize * cols + ((pos.x - rect.left()) / cw) as usize;
            if c < 512 {
                let info = owner[c];
                resp.on_hover_ui(|ui| match info {
                    Some((fi, ci)) => {
                        let f = list[fi];
                        let cdef = &f.channels[ci];
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&f.name).strong().color(theme::STRONG()));
                            cat_chip(ui, f.category());
                        });
                        ui.label(format!(
                            "{}: {}  ·  {}",
                            tf("monitor.channel", &[("c", (c + 1).to_string())]),
                            cdef.name,
                            t(cdef.kind.key())
                        ));
                        ui.label(RichText::new(format!("{} / 255", data[c])).monospace());
                    }
                    None => {
                        ui.label(RichText::new(tf("monitor.channel", &[("c", (c + 1).to_string())])).strong());
                        ui.label(RichText::new(format!("{} / 255  ·  {}", data[c], t("monitor.unused"))).monospace());
                    }
                });
            }
        }
    });
}

fn grouped(app: &App) -> Vec<(FixtureCategory, Vec<&Fixture>)> {
    FixtureCategory::ALL
        .iter()
        .map(|c| (*c, app.project.fixtures.iter().filter(|f| f.category() == *c).collect::<Vec<_>>()))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

fn fixtures(app: &App, ui: &mut egui::Ui, out: &[[u8; 512]]) {
    if app.project.fixtures.is_empty() {
        theme::note(ui, &t("fixtures.empty_text"));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        for (cat, list) in grouped(app) {
            ui.horizontal(|ui| {
                cat_chip(ui, cat);
                ui.label(RichText::new(list.len().to_string()).size(11.5).color(theme::DIM()));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for f in list {
                    card(ui, f, cat, out);
                }
            });
            ui.add_space(10.0);
        }
    });
}

fn card(ui: &mut egui::Ui, f: &Fixture, cat: FixtureCategory, out: &[[u8; 512]]) {
    let col = fixture_color(f, out);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(140.0, 128.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, theme::R, theme::CARD());
    p.rect_stroke(rect, theme::R, Stroke::new(1.0_f32, theme::LINE()), egui::StrokeKind::Inside);
    p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), 3.0)), CornerRadius::ZERO, theme::rgb(cat.color()));
    let sw = Rect::from_min_size(rect.min + Vec2::new(10.0, 12.0), Vec2::new(rect.width() - 20.0, 40.0));
    p.rect_filled(sw, CornerRadius::ZERO, col);
    p.rect_stroke(sw, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::LINE()), egui::StrokeKind::Outside);
    if let (Some(pan), Some(tilt)) = (value_of(f, ChannelKind::Pan, out), value_of(f, ChannelKind::Tilt, out)) {
        let box_r = Rect::from_min_size(sw.right_top() + Vec2::new(-24.0, 4.0), Vec2::new(20.0, 20.0));
        p.rect_filled(box_r, CornerRadius::ZERO, theme::BG().gamma_multiply(0.85));
        p.rect_stroke(box_r, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::DIM()), egui::StrokeKind::Inside);
        p.circle_filled(
            Pos2::new(box_r.left() + pan as f32 / 255.0 * box_r.width(), box_r.top() + tilt as f32 / 255.0 * box_r.height()),
            2.5,
            theme::ACCENT(),
        );
    }
    let galley = p.layout(f.name.clone(), FontId::proportional(12.0), theme::TEXT(), rect.width() - 12.0);
    p.galley(Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top() + 58.0), galley, theme::TEXT());
    let bars: Vec<(&str, Option<u8>)> = vec![
        ("DIM", value_of(f, ChannelKind::Dimmer, out)),
        ("STRB", value_of(f, ChannelKind::Shutter, out)),
        ("PAN", value_of(f, ChannelKind::Pan, out)),
        ("TILT", value_of(f, ChannelKind::Tilt, out)),
    ];
    let shown: Vec<(&str, u8)> = bars.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))).collect();
    let mut y = rect.top() + 82.0;
    for (k, v) in shown.iter().take(2) {
        p.text(Pos2::new(rect.left() + 10.0, y), Align2::LEFT_CENTER, *k, FontId::proportional(9.5), theme::DIM());
        let bar = Rect::from_min_size(Pos2::new(rect.left() + 46.0, y - 3.0), Vec2::new(rect.width() - 56.0, 6.0));
        p.rect_filled(bar, CornerRadius::same(1), theme::BG());
        p.rect_filled(
            Rect::from_min_size(bar.min, Vec2::new(bar.width() * *v as f32 / 255.0, bar.height())),
            CornerRadius::same(1),
            theme::ACCENT().gamma_multiply(0.8),
        );
        y += 12.0;
    }
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 6.0),
        Align2::CENTER_BOTTOM,
        format!("U{} · {}–{}", f.universe + 1, f.address, f.end_address()),
        FontId::monospace(10.0),
        theme::DIM(),
    );
    resp.on_hover_text(format!("{} {}\n{}", f.manufacturer, f.model, t(cat.key())));
}

fn list(app: &App, ui: &mut egui::Ui, out: &[[u8; 512]]) {
    if app.project.fixtures.is_empty() {
        theme::note(ui, &t("fixtures.empty_text"));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        for (cat, fl) in grouped(app) {
            ui.horizontal(|ui| {
                cat_chip(ui, cat);
                ui.label(RichText::new(fl.len().to_string()).size(11.5).color(theme::DIM()));
            });
            ui.add_space(4.0);
            for f in fl {
                let n = f.channels.len();
                let cell = 46.0;
                let w = (ui.available_width() - 250.0).max(cell);
                let per_row = ((w / cell).floor() as usize).max(1);
                let rows = n.div_ceil(per_row).max(1);
                let h = 8.0 + rows as f32 * 34.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
                let p = ui.painter_at(rect);
                p.rect_filled(rect, CornerRadius::ZERO, theme::CARD());
                p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, theme::BG()));
                p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())), CornerRadius::ZERO, theme::rgb(cat.color()));
                let sw = Rect::from_min_size(rect.min + Vec2::new(12.0, 8.0), Vec2::new(18.0, 18.0));
                p.rect_filled(sw, CornerRadius::same(2), fixture_color(f, out));
                p.rect_stroke(sw, CornerRadius::same(2), Stroke::new(1.0_f32, theme::LINE()), egui::StrokeKind::Outside);
                p.text(rect.left_top() + Vec2::new(38.0, 8.0), Align2::LEFT_TOP, &f.name, FontId::proportional(13.0), theme::STRONG());
                p.text(
                    rect.left_top() + Vec2::new(38.0, 26.0),
                    Align2::LEFT_TOP,
                    format!("U{} · {}–{} · {}", f.universe + 1, f.address, f.end_address(), f.model),
                    FontId::proportional(11.0),
                    theme::DIM(),
                );
                for (i, c) in f.channels.iter().enumerate() {
                    let col = (i % per_row) as f32;
                    let row = (i / per_row) as f32;
                    let r =
                        Rect::from_min_size(rect.left_top() + Vec2::new(240.0 + col * cell, 4.0 + row * 34.0), Vec2::new(cell - 4.0, 30.0));
                    let a = f.address as usize - 1 + i;
                    let v = out.get(f.universe).and_then(|u| u.get(a)).copied().unwrap_or(0);
                    p.rect_filled(r, CornerRadius::same(1), theme::BG());
                    let h = (r.height() - 3.0) * v as f32 / 255.0;
                    p.rect_filled(
                        Rect::from_min_max(Pos2::new(r.left(), r.bottom() - h), r.right_bottom()),
                        CornerRadius::ZERO,
                        theme::rgb(c.kind.color()).gamma_multiply(0.3),
                    );
                    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 2.0)), CornerRadius::ZERO, theme::rgb(c.kind.color()));
                    let short = if c.kind.short().is_empty() { (i + 1).to_string() } else { c.kind.short().to_string() };
                    p.text(r.center_top() + Vec2::new(0.0, 4.0), Align2::CENTER_TOP, short, FontId::proportional(9.0), theme::DIM());
                    p.text(
                        r.center_bottom() + Vec2::new(0.0, -3.0),
                        Align2::CENTER_BOTTOM,
                        v.to_string(),
                        FontId::monospace(10.5),
                        if v > 0 { theme::STRONG() } else { theme::n(80, 80, 86) },
                    );
                }
            }
            ui.add_space(10.0);
        }
    });
}
