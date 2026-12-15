use super::{theme, App};
use crate::i18n::{t, tf};
use crate::model::{FunctionBody, Palette, PaletteKind, PresetKind, SceneValue, WidgetKind};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

#[derive(Default)]
pub struct State {
    form: Option<Form>,
    rename: Option<(u32, String)>,
    message: Option<String>,
}

struct Form {
    name: String,
    kind: PaletteKind,
}

const TILE: Vec2 = Vec2::new(92.0, 44.0);

pub fn capture(app: &App, kind: PaletteKind) -> Vec<SceneValue> {
    let mut out = Vec::new();
    for f in &app.project.fixtures {
        for (i, c) in f.channels.iter().enumerate() {
            if !kind.includes(c.kind) {
                continue;
            }
            let a = f.address as usize - 1 + i;
            if a >= 512 {
                continue;
            }
            if let Some(v) = app.engine.with(|s| s.programmer(f.universe, a)) {
                out.push(SceneValue { fixture: f.id, channel: i as u16, value: v });
            }
        }
    }
    out
}

pub fn applied(app: &App, id: u32) -> bool {
    let addrs = super::console::palette_addrs(app, id);
    !addrs.is_empty() && addrs.iter().all(|((u, a), v)| app.engine.with(|s| s.programmer(*u, *a)) == Some(*v))
}

pub fn apply(app: &mut App, id: u32, on: bool) {
    for ((u, a), v) in super::console::palette_addrs(app, id) {
        app.engine.with(|s| s.set_programmer(u, a, if on { Some(v) } else { None }));
    }
}

fn delete(app: &mut App, id: u32) {
    app.project.palettes.retain(|p| p.id != id);
    for f in app.project.functions.iter_mut() {
        if let FunctionBody::Scene { palettes, .. } = &mut f.body {
            palettes.retain(|p| *p != id);
        }
    }
    app.touch();
}

fn next_name(app: &App, kind: PaletteKind) -> String {
    let n = app.project.palettes.iter().filter(|p| p.kind == kind).count() + 1;
    format!("{} {n}", t(kind.key()))
}

pub fn pool(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("pal.title")).strong().color(theme::STRONG()));
        ui.label(RichText::new(tf("pal.count", &[("n", app.project.palettes.len().to_string())])).size(11.0).color(theme::DIM()));
        ui.add_space(8.0);
        if app.pal_ui.form.is_none() && ui.add(theme::primary(t("pal.store"))).on_hover_text(t("pal.store_tip")).clicked() {
            let kind = PaletteKind::Color;
            app.pal_ui.form = Some(Form { name: next_name(app, kind), kind });
            app.pal_ui.message = None;
        }
        theme::hint(ui, &t("pal.hint"));
        if let Some(m) = &app.pal_ui.message {
            ui.label(RichText::new(m).size(11.5).color(theme::YELLOW));
        }
    });
    if app.pal_ui.form.is_some() {
        store_form(app, ui);
    }
    ui.add_space(4.0);
    egui::ScrollArea::vertical().id_salt("pal_pool").auto_shrink([false; 2]).show(ui, |ui| {
        for kind in PaletteKind::ALL {
            let items: Vec<(u32, String)> =
                app.project.palettes.iter().filter(|p| p.kind == kind).map(|p| (p.id, p.name.clone())).collect();
            ui.horizontal(|ui| {
                let (lr, _) = ui.allocate_exact_size(Vec2::new(86.0, TILE.y), Sense::hover());
                ui.painter().text(
                    Pos2::new(lr.left(), lr.center().y),
                    Align2::LEFT_CENTER,
                    t(kind.key()).to_uppercase(),
                    FontId::proportional(10.5),
                    theme::DIM(),
                );
                ui.spacing_mut().item_spacing.x = 4.0;
                if items.is_empty() {
                    ui.label(RichText::new(t("pal.empty_row")).size(11.0).color(theme::n(90, 90, 98)));
                }
                for (id, name) in items {
                    tile(app, ui, id, &name, kind);
                }
            });
            ui.add_space(3.0);
        }
    });
}

fn tile(app: &mut App, ui: &mut egui::Ui, id: u32, name: &str, kind: PaletteKind) {
    let (r, resp) = ui.allocate_exact_size(TILE, Sense::click());
    let p = ui.painter_at(r);
    let on = applied(app, id);
    let fill = if resp.hovered() { theme::CARD_HI() } else { theme::CARD() };
    p.rect_filled(r, CornerRadius::same(2), fill);
    let inner = r.shrink(4.0);
    match app.project.palette_swatch(id) {
        Some(c) => {
            p.rect_filled(
                Rect::from_min_max(inner.min, Pos2::new(inner.right(), inner.top() + 14.0)),
                CornerRadius::same(1),
                theme::rgb(c),
            );
        }
        None => {
            let n = app.project.palette(id).map(|p| p.values.len()).unwrap_or(0);
            p.text(inner.left_top(), Align2::LEFT_TOP, format!("{n} ch"), FontId::monospace(9.5), theme::DIM());
            let _ = kind;
        }
    }
    let renaming = app.pal_ui.rename.as_ref().map(|x| x.0 == id).unwrap_or(false);
    if renaming {
        let rr = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - 20.0), inner.max);
        let mut done = false;
        if let Some((_, text)) = app.pal_ui.rename.as_mut() {
            let te = ui.put(rr, egui::TextEdit::singleline(text).margin(Vec2::new(2.0, 1.0)));
            te.request_focus();
            done = te.lost_focus();
        }
        if done {
            if let Some((_, text)) = app.pal_ui.rename.take() {
                if let Some(pl) = app.project.palettes.iter_mut().find(|p| p.id == id) {
                    if !text.trim().is_empty() {
                        pl.name = text.trim().to_string();
                    }
                }
                app.touch();
            }
        }
    } else {
        let galley = p.layout(name.to_string(), FontId::proportional(11.5), theme::STRONG(), inner.width());
        p.galley(Pos2::new(inner.left(), inner.bottom() - galley.size().y), galley, theme::STRONG());
    }
    p.rect_stroke(
        r,
        CornerRadius::same(2),
        Stroke::new(if on { 2.0_f32 } else { 1.0_f32 }, if on { theme::ACCENT() } else { theme::LINE() }),
        StrokeKind::Inside,
    );
    if resp.clicked() && !renaming {
        apply(app, id, !on);
    }
    if resp.double_clicked() {
        app.pal_ui.rename = Some((id, name.to_string()));
    }
    resp.context_menu(|ui| {
        if ui.button(t("pal.apply")).clicked() {
            ui.close_menu();
            apply(app, id, true);
        }
        if ui.button(t("pal.update")).on_hover_text(t("pal.update_tip")).clicked() {
            ui.close_menu();
            let vals = capture(app, kind);
            if vals.is_empty() {
                app.pal_ui.message = Some(t("pal.nothing"));
            } else if let Some(pl) = app.project.palettes.iter_mut().find(|p| p.id == id) {
                pl.values = vals;
                app.pal_ui.message = None;
                app.touch();
            }
        }
        if ui.button(t("pal.rename")).clicked() {
            ui.close_menu();
            app.pal_ui.rename = Some((id, name.to_string()));
        }
        if ui.button(t("pal.add_button")).on_hover_text(t("pal.add_button_tip")).clicked() {
            ui.close_menu();
            add_button(app, id, name, kind);
        }
        ui.separator();
        if ui.button(RichText::new(t("common.delete")).color(theme::RED)).clicked() {
            ui.close_menu();
            delete(app, id);
        }
    });
    let n = super::console::palette_fixtures(app, id).len();
    resp.on_hover_text(tf("pal.tile_tip", &[("n", n.to_string())]));
}

fn add_button(app: &mut App, id: u32, name: &str, kind: PaletteKind) {
    let page = app.vc.page.min(app.project.console.pages.len().saturating_sub(1));
    let Some(pg) = app.project.console.pages.get(page) else { return };
    let bottom = pg.widgets.iter().map(|w| w.y + w.h).fold(0.0f32, f32::max);
    let wid = app.project.alloc_id();
    let color = app.project.palette_swatch(id);
    app.project.console.pages[page].widgets.push(crate::model::Widget {
        id: wid,
        caption: name.to_string(),
        x: 10.0,
        y: bottom + 10.0,
        w: 100.0,
        h: 60.0,
        color,
        hotkey: None,
        input: None,
        kind: WidgetKind::Preset { fixtures: Vec::new(), preset: PresetKind::Palette { id, group: kind.group() } },
    });
    app.pal_ui.message = Some(tf("pal.button_added", &[("p", app.project.console.pages[page].name.clone())]));
    app.touch();
}

fn store_form(app: &mut App, ui: &mut egui::Ui) {
    let kind = app.pal_ui.form.as_ref().map(|f| f.kind).unwrap_or_default();
    let vals = capture(app, kind);
    let mut fx: Vec<u32> = vals.iter().map(|v| v.fixture).collect();
    fx.dedup();
    let mut store = false;
    let mut cancel = false;
    egui::Frame::new().fill(theme::CARD()).stroke(Stroke::new(1.0_f32, theme::LINE())).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let Some(form) = app.pal_ui.form.as_mut() else { return };
            ui.label(t("pal.name"));
            let r = ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(160.0));
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                store = true;
            }
            ui.add_space(8.0);
            ui.label(t("pal.type"));
            let mut changed = None;
            for k in PaletteKind::ALL {
                if ui.selectable_label(form.kind == k, t(k.key())).clicked() && form.kind != k {
                    changed = Some(k);
                }
            }
            if let Some(k) = changed {
                let auto = form.name.starts_with(&t(form.kind.key()));
                form.kind = k;
                if auto {
                    form.name = String::new();
                }
            }
            ui.add_space(8.0);
            let col = if vals.is_empty() { theme::YELLOW } else { theme::DIM() };
            let info = if vals.is_empty() {
                t("pal.nothing")
            } else {
                tf("pal.takes", &[("f", fx.len().to_string()), ("c", vals.len().to_string())])
            };
            ui.label(RichText::new(info).size(11.5).color(col));
            ui.add_space(8.0);
            if ui.add_enabled(!vals.is_empty(), theme::primary(t("pal.store_now"))).clicked() {
                store = true;
            }
            if ui.button(t("common.cancel")).clicked() {
                cancel = true;
            }
        });
    });
    if let Some(form) = app.pal_ui.form.as_mut() {
        if form.name.is_empty() {
            let k = form.kind;
            let n = app.project.palettes.iter().filter(|p| p.kind == k).count() + 1;
            form.name = format!("{} {n}", t(k.key()));
        }
    }
    if store && !vals.is_empty() {
        if let Some(form) = app.pal_ui.form.take() {
            let id = app.project.alloc_id();
            let name = if form.name.trim().is_empty() { next_name(app, form.kind) } else { form.name.trim().to_string() };
            app.project.palettes.push(Palette { id, name, kind: form.kind, values: vals });
            app.pal_ui.message = None;
            app.touch();
        }
    }
    if cancel {
        app.pal_ui.form = None;
    }
    let _ = Color32::TRANSPARENT;
}
