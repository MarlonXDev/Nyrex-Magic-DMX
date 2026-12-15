use super::{theme, App};
use crate::i18n::{t, tf};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Default)]
pub struct State {
    universe: usize,
    start: usize,
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let nu = app.project.universes.len();
    app.desk.universe = app.desk.universe.min(nu.saturating_sub(1));
    let u = app.desk.universe;
    let strip = 48.0;
    let per = ((ui.available_width() - 10.0) / strip).floor().clamp(8.0, 64.0) as usize;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("desk_u")
            .selected_text(app.project.universes.get(u).map(|x| x.name.clone()).unwrap_or_default())
            .show_ui(ui, |ui| {
                for (i, x) in app.project.universes.iter().enumerate() {
                    ui.selectable_value(&mut app.desk.universe, i, &x.name);
                }
            });
        if ui.button("◀").clicked() {
            app.desk.start = app.desk.start.saturating_sub(per);
        }
        let end = (app.desk.start + per).min(512);
        ui.label(tf("desk.range", &[("a", (app.desk.start + 1).to_string()), ("b", end.to_string())]));
        if ui.button("▶").clicked() && app.desk.start + per < 512 {
            app.desk.start += per;
        }
        ui.separator();
        if ui.button(t("desk.release_page")).clicked() {
            let s = app.desk.start;
            app.engine.with(|e| {
                for c in s..end {
                    e.set_programmer(u, c, None);
                }
            });
        }
        if ui.button(t("desk.release_universe")).clicked() {
            app.engine.with(|e| e.clear_programmer(Some(u)));
        }
        if ui.button(t("desk.release_all")).clicked() {
            app.engine.with(|e| e.clear_programmer(None));
        }
        theme::hint(ui, &t("desk.hint"));
    });
    ui.add_space(4.0);
    let (out, prog): (Vec<u8>, Vec<Option<u8>>) = app.engine.with(|e| {
        let o = e.output.get(u).map(|x| x.to_vec()).unwrap_or_else(|| vec![0; 512]);
        let p = (0..512).map(|c| e.programmer(u, c)).collect();
        (o, p)
    });
    let names: Vec<Option<(String, String, [u8; 3])>> = (0..512)
        .map(|c| {
            app.project
                .fixtures
                .iter()
                .find(|f| f.universe == u && (f.address as usize - 1..f.address as usize - 1 + f.channels.len()).contains(&c))
                .map(|f| {
                    let ch = &f.channels[c + 1 - f.address as usize];
                    (f.name.clone(), ch.name.clone(), ch.kind.color())
                })
        })
        .collect();
    app.desk.start = app.desk.start.min(511);
    let h = (ui.available_height() - 4.0).clamp(220.0, 520.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for c in app.desk.start..(app.desk.start + per).min(512) {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(strip - 4.0, h), Sense::click_and_drag());
            let p = ui.painter_at(rect);
            let over = prog[c].is_some();
            p.rect_filled(rect, theme::R, if over { theme::CARD_HI } else { theme::CARD });
            p.rect_stroke(rect, theme::R, Stroke::new(1.0_f32, if over { theme::ACCENT } else { theme::LINE }), egui::StrokeKind::Inside);
            let kind_col = names[c].as_ref().map(|n| theme::rgb(n.2)).unwrap_or(theme::LINE);
            p.rect_filled(
                Rect::from_min_size(rect.min + Vec2::new(1.0, 1.0), Vec2::new(rect.width() - 2.0, 3.0)),
                CornerRadius::ZERO,
                kind_col,
            );
            p.text(
                Pos2::new(rect.center().x, rect.top() + 10.0),
                Align2::CENTER_TOP,
                (c + 1).to_string(),
                FontId::monospace(11.5),
                theme::TEXT,
            );
            let short = names[c].as_ref().map(|n| n.1.chars().take(6).collect::<String>()).unwrap_or_default();
            p.text(Pos2::new(rect.center().x, rect.top() + 26.0), Align2::CENTER_TOP, short, FontId::proportional(10.0), theme::DIM);
            let track = Rect::from_min_max(
                Pos2::new(rect.center().x - 5.0, rect.top() + 44.0),
                Pos2::new(rect.center().x + 5.0, rect.bottom() - 28.0),
            );
            p.rect_filled(track, CornerRadius::ZERO, theme::BG);
            let val = prog[c].unwrap_or(out[c]);
            let f = val as f32 / 255.0;
            let fill = Rect::from_min_max(Pos2::new(track.left(), track.bottom() - track.height() * f), track.right_bottom());
            p.rect_filled(fill, CornerRadius::ZERO, if over { theme::ACCENT } else { Color32::from_rgb(90, 90, 96) });
            let oy = track.bottom() - track.height() * (out[c] as f32 / 255.0);
            p.line_segment(
                [Pos2::new(track.left() - 3.0, oy), Pos2::new(track.right() + 3.0, oy)],
                Stroke::new(1.0_f32, Color32::WHITE.gamma_multiply(0.5)),
            );
            p.text(
                Pos2::new(rect.center().x, rect.bottom() - 8.0),
                Align2::CENTER_BOTTOM,
                format!("{val:>3}"),
                FontId::monospace(11.5),
                if over { theme::ACCENT } else { theme::TEXT },
            );
            if resp.double_clicked() {
                app.engine.with(|e| e.set_programmer(u, c, None));
            } else if resp.dragged() || resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let nf = 1.0 - ((pos.y - track.top()) / track.height()).clamp(0.0, 1.0);
                    let v = (nf * 255.0).round() as u8;
                    app.engine.with(|e| e.set_programmer(u, c, Some(v)));
                }
            }
            if resp.hovered() {
                let scroll = ui.input(|i| i.raw_scroll_delta.y);
                if scroll != 0.0 {
                    let nv = (val as i32 + if scroll > 0.0 { 1 } else { -1 } * if ui.input(|i| i.modifiers.shift) { 10 } else { 1 })
                        .clamp(0, 255) as u8;
                    app.engine.with(|e| e.set_programmer(u, c, Some(nv)));
                }
                let tip = match &names[c] {
                    Some((fx, ch, _)) => format!("{} – {}\n{}", fx, ch, t("desk.tip")),
                    None => format!("{}\n{}", t("fixtures.free"), t("desk.tip")),
                };
                resp.on_hover_text(RichText::new(tip));
            }
        }
    });
}
