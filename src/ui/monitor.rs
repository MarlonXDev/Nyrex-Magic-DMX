use super::{theme, App};
use crate::fixtures::ChannelKind;
use crate::i18n::t;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Default)]
pub struct State {
    universe: usize,
    fixtures_view: bool,
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let nu = app.project.universes.len();
    app.mon.universe = app.mon.universe.min(nu.saturating_sub(1));
    ui.horizontal(|ui| {
        ui.selectable_value(&mut app.mon.fixtures_view, false, t("monitor.channels"));
        ui.selectable_value(&mut app.mon.fixtures_view, true, t("monitor.fixtures"));
        ui.separator();
        if !app.mon.fixtures_view {
            egui::ComboBox::from_id_salt("mon_u")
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
    if app.mon.fixtures_view {
        fixtures(app, ui, &out);
    } else {
        grid(app, ui, &out);
    }
}

fn grid(app: &App, ui: &mut egui::Ui, out: &[[u8; 512]]) {
    let u = app.mon.universe;
    let data = out.get(u).copied().unwrap_or([0; 512]);
    let cols = 32usize;
    let avail = ui.available_width();
    let cw = (avail / cols as f32).floor().max(22.0);
    let ch = 30.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(cw * cols as f32, ch * 16.0), Sense::hover());
    let p = ui.painter_at(rect);
    let starts: Vec<(usize, usize, [u8; 3])> = app
        .project
        .fixtures
        .iter()
        .filter(|f| f.universe == u)
        .flat_map(|f| f.channels.iter().enumerate().map(move |(i, c)| (f.address as usize - 1 + i, i, c.kind.color())))
        .collect();
    for c in 0..512 {
        let x = (c % cols) as f32 * cw;
        let y = (c / cols) as f32 * ch;
        let r = Rect::from_min_size(rect.min + Vec2::new(x, y), Vec2::new(cw - 2.0, ch - 2.0));
        let v = data[c];
        p.rect_filled(r, CornerRadius::ZERO, theme::CARD);
        if v > 0 {
            let h = (r.height() - 2.0) * v as f32 / 255.0;
            p.rect_filled(
                Rect::from_min_max(Pos2::new(r.left(), r.bottom() - h), r.right_bottom()),
                CornerRadius::ZERO,
                Color32::from_rgb(70, 70, 76).lerp_to_gamma(theme::ACCENT, 0.25),
            );
        }
        if let Some((_, idx, col)) = starts.iter().find(|s| s.0 == c) {
            p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 2.0)), CornerRadius::ZERO, theme::rgb(*col));
            if *idx == 0 {
                p.line_segment([r.left_top(), r.left_bottom()], Stroke::new(2.0_f32, Color32::WHITE.gamma_multiply(0.6)));
            }
        }
        p.text(r.left_top() + Vec2::new(3.0, 3.0), Align2::LEFT_TOP, (c + 1).to_string(), FontId::monospace(8.5), theme::DIM);
        p.text(
            r.center() + Vec2::new(0.0, 5.0),
            Align2::CENTER_CENTER,
            v.to_string(),
            FontId::monospace(11.0),
            if v > 0 { Color32::WHITE } else { theme::DIM },
        );
    }
    if let Some(pos) = resp.hover_pos() {
        let c = ((pos.y - rect.top()) / ch) as usize * cols + ((pos.x - rect.left()) / cw) as usize;
        if c < 512 {
            let who = app
                .project
                .fixtures
                .iter()
                .find(|f| f.universe == u && (f.address as usize - 1..f.address as usize - 1 + f.channels.len()).contains(&c));
            let txt = match who {
                Some(f) => format!("{} = {}\n{} – {}", c + 1, data[c], f.name, f.channels[c + 1 - f.address as usize].name),
                None => format!("{} = {}", c + 1, data[c]),
            };
            resp.on_hover_text(txt);
        }
    }
}

fn fixtures(app: &App, ui: &mut egui::Ui, out: &[[u8; 512]]) {
    if app.project.fixtures.is_empty() {
        theme::note(ui, &t("fixtures.empty_text"));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for f in &app.project.fixtures {
                let get = |k: ChannelKind| -> Option<u8> {
                    let i = f.find(k)?;
                    let a = f.address as usize - 1 + i;
                    out.get(f.universe).and_then(|u| u.get(a)).copied()
                };
                let dim = get(ChannelKind::Dimmer).map(|v| v as f32 / 255.0);
                let rgb = match (get(ChannelKind::Red), get(ChannelKind::Green), get(ChannelKind::Blue)) {
                    (Some(r), Some(g), Some(b)) => Some([r, g, b]),
                    _ => None,
                };
                let w = get(ChannelKind::White).unwrap_or(0) as f32 / 255.0;
                let col = match rgb {
                    Some(c) => {
                        let k = dim.unwrap_or(1.0);
                        let add = (w * 255.0) as u16;
                        Color32::from_rgb(
                            ((c[0] as u16 + add).min(255) as f32 * k) as u8,
                            ((c[1] as u16 + add).min(255) as f32 * k) as u8,
                            ((c[2] as u16 + add).min(255) as f32 * k) as u8,
                        )
                    }
                    None => {
                        let k = dim.unwrap_or(w);
                        Color32::from_gray((k * 255.0) as u8)
                    }
                };
                let (rect, _) = ui.allocate_exact_size(Vec2::new(130.0, 120.0), Sense::hover());
                let p = ui.painter_at(rect);
                p.rect_filled(rect, theme::R, theme::CARD);
                p.rect_stroke(rect, theme::R, Stroke::new(1.0_f32, theme::LINE), egui::StrokeKind::Inside);
                let c = Pos2::new(rect.center().x, rect.top() + 40.0);
                let sw = Rect::from_center_size(c, Vec2::new(rect.width() - 20.0, 44.0));
                p.rect_filled(sw, CornerRadius::ZERO, col);
                p.rect_stroke(sw, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::LINE), egui::StrokeKind::Outside);
                if let (Some(pan), Some(tilt)) = (get(ChannelKind::Pan), get(ChannelKind::Tilt)) {
                    let box_r = Rect::from_min_size(rect.right_top() + Vec2::new(-34.0, 22.0), Vec2::new(22.0, 22.0));
                    p.rect_filled(box_r, CornerRadius::ZERO, theme::BG);
                    p.rect_stroke(box_r, CornerRadius::ZERO, Stroke::new(1.0_f32, theme::DIM), egui::StrokeKind::Inside);
                    p.rect_filled(
                        Rect::from_center_size(
                            Pos2::new(
                                box_r.left() + pan as f32 / 255.0 * box_r.width(),
                                box_r.top() + tilt as f32 / 255.0 * box_r.height(),
                            ),
                            Vec2::splat(4.0),
                        ),
                        CornerRadius::ZERO,
                        theme::ACCENT,
                    );
                }
                let galley = p.layout(f.name.clone(), FontId::proportional(12.0), theme::TEXT, rect.width() - 10.0);
                p.galley(Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top() + 74.0), galley, theme::TEXT);
                p.text(
                    Pos2::new(rect.center().x, rect.bottom() - 6.0),
                    Align2::CENTER_BOTTOM,
                    format!("U{} @{}", f.universe + 1, f.address),
                    FontId::monospace(10.0),
                    theme::DIM,
                );
            }
        });
    });
}
