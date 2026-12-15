use super::{theme, App};
use crate::effects;
use crate::fixtures::ChannelKind;
use crate::i18n::{t, tf};
use crate::model::*;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use std::collections::HashSet;

#[derive(Default)]
pub struct State {
    pub selected: Option<u32>,
    filter: String,
    confirm_delete: Option<u32>,
    gallery: Option<u8>,
    px_brush: Option<u32>,
}

fn new_function(app: &mut App, ft: FunctionType) {
    let id = app.project.alloc_id();
    let n = app.project.functions.iter().filter(|f| f.ftype() == ft).count() + 1;
    let body = match ft {
        FunctionType::Scene => FunctionBody::Scene { values: Vec::new(), palettes: Vec::new() },
        FunctionType::Chaser => FunctionBody::Chaser { steps: Vec::new(), order: RunOrder::Loop, bpm_mode: false },
        FunctionType::Effect => {
            let mut e = EffectParams::new(EffectKind::Rainbow);
            e.fixtures = app.project.fixtures.iter().filter(|f| f.has(ChannelKind::Red)).map(|f| f.id).collect();
            FunctionBody::Effect(e)
        }
        FunctionType::Collection => FunctionBody::Collection { members: Vec::new() },
        FunctionType::PixelMap => {
            let mut pm = PixelMapParams::default();
            let rgb = rgb_fixtures(app);
            if !rgb.is_empty() {
                pm.resize((rgb.len() as u16).clamp(1, 16), ((rgb.len() as f32 / 16.0).ceil() as u16).max(1));
                fill_grid(&mut pm, &rgb, false);
            }
            FunctionBody::PixelMap(pm)
        }
    };
    app.project.functions.push(Function { id, name: format!("{} {n}", t(ft.key())), fade_in: 0.0, fade_out: 0.0, body });
    app.fns.selected = Some(id);
    app.touch();
}

fn mini_preview(p: &egui::Painter, rect: Rect, e: &EffectParams, phase: f64) {
    p.rect_filled(rect, theme::R, Color32::from_rgb(8, 8, 10));
    let n = 8;
    if e.kind.group() == EffectGroup::Movement {
        let area = rect.shrink(8.0);
        for i in 0..n {
            let mut trail = Vec::new();
            for k in 0..24 {
                let s = effects::sample(e, phase - k as f64 * 0.012, i, n);
                trail
                    .push(Pos2::new(area.left() + s.pan.unwrap_or(0.5) * area.width(), area.top() + s.tilt.unwrap_or(0.5) * area.height()));
            }
            let c = theme::ACCENT().lerp_to_gamma(theme::BLUE, i as f32 / n as f32);
            p.add(egui::Shape::line(trail.clone(), Stroke::new(1.0_f32, c.gamma_multiply(0.35))));
            p.circle_filled(trail[0], 3.0, c);
        }
    } else {
        let gap = 4.0;
        let w = (rect.width() - 16.0 - gap * (n as f32 - 1.0)) / n as f32;
        for i in 0..n {
            let s = effects::sample(e, phase, i, n);
            let base = s.rgb.unwrap_or([e.color_a[0] as f32 / 255.0, e.color_a[1] as f32 / 255.0, e.color_a[2] as f32 / 255.0]);
            let k = s.intensity.unwrap_or(1.0);
            let c = Color32::from_rgb((base[0] * k * 255.0) as u8, (base[1] * k * 255.0) as u8, (base[2] * k * 255.0) as u8);
            let r = Rect::from_min_size(
                Pos2::new(rect.left() + 8.0 + i as f32 * (w + gap), rect.top() + 10.0),
                Vec2::new(w, rect.height() - 20.0),
            );
            p.rect_filled(r, CornerRadius::same(1), c);
        }
    }
}

fn gallery(app: &mut App, ctx: &egui::Context) {
    let Some(filter) = app.fns.gallery else { return };
    let screen = ctx.screen_rect().size();
    let mut pick = None;
    let mut close = false;
    let mut f = filter;
    let r = egui::Modal::new(egui::Id::new("fx_gallery")).show(ctx, |ui| {
        ui.set_width((screen.x - 120.0).clamp(600.0, 1180.0));
        ui.horizontal(|ui| {
            ui.heading(t("fn.gallery"));
            ui.add_space(12.0);
            for (v, key) in [(0u8, "fn.gallery_all"), (1, "fn.gallery_move"), (2, "fn.gallery_color"), (3, "fn.gallery_light")] {
                ui.selectable_value(&mut f, v, t(key));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::close_x(ui, "gal_x").clicked() {
                    close = true;
                }
            });
        });
        ui.label(RichText::new(t("fn.gallery_hint")).color(theme::DIM()).size(12.0));
        ui.add_space(6.0);
        let time = ui.input(|i| i.time);
        let bpm = app.engine.with(|s| s.bpm) as f64;
        let h = (screen.y - 220.0).max(300.0);
        egui::ScrollArea::vertical().max_height(h).min_scrolled_height(h).auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                for (i, tp) in crate::templates::TEMPLATES.iter().enumerate() {
                    let g = tp.kind.group();
                    let show = match f {
                        1 => g == EffectGroup::Movement,
                        2 => g == EffectGroup::Color,
                        3 => g == EffectGroup::Intensity,
                        _ => true,
                    };
                    if !show {
                        continue;
                    }
                    let e = crate::templates::params(tp, &app.project);
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(176.0, 128.0), Sense::click());
                    let p = ui.painter_at(rect);
                    p.rect_filled(rect, theme::R, if resp.hovered() { theme::CARD_HI() } else { theme::CARD() });
                    p.rect_stroke(
                        rect,
                        theme::R,
                        Stroke::new(1.0_f32, if resp.hovered() { theme::ACCENT() } else { theme::LINE() }),
                        egui::StrokeKind::Inside,
                    );
                    let phase = if e.bpm_sync { time * bpm / 60.0 / e.beats.max(0.0625) as f64 } else { time * e.speed as f64 };
                    mini_preview(&p, Rect::from_min_size(rect.min + Vec2::new(6.0, 6.0), Vec2::new(rect.width() - 12.0, 84.0)), &e, phase);
                    p.text(
                        rect.left_bottom() + Vec2::new(8.0, -22.0),
                        Align2::LEFT_CENTER,
                        t(tp.key),
                        FontId::proportional(12.5),
                        theme::STRONG(),
                    );
                    let n = e.fixtures.len();
                    p.text(
                        rect.left_bottom() + Vec2::new(8.0, -8.0),
                        Align2::LEFT_CENTER,
                        tf("fn.gallery_lights", &[("n", n.to_string())]),
                        FontId::proportional(10.5),
                        if n == 0 { theme::YELLOW } else { theme::DIM() },
                    );
                    if resp.on_hover_text(t(&format!("{}.desc", tp.kind.key()))).clicked() {
                        pick = Some(i);
                    }
                }
            });
        });
        ui.ctx().request_repaint();
    });
    app.fns.gallery = Some(f);
    if let Some(i) = pick {
        let tp = &crate::templates::TEMPLATES[i];
        let id = crate::templates::add_effect(&mut app.project, tp, t(tp.key));
        app.fns.selected = Some(id);
        app.touch();
        close = true;
    }
    if close || r.should_close() {
        app.fns.gallery = None;
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    gallery(app, ui.ctx());
    let running: HashSet<u32> = app.engine.with(|s| s.running().into_iter().filter(|r| !r.releasing).map(|r| r.fid).collect());
    egui::SidePanel::left("fn_list")
        .resizable(true)
        .default_width(290.0)
        .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin::same(4)))
        .show_inside(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut app.fns.filter).hint_text(t("common.search")).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            egui::Grid::new("fn_new").num_columns(2).spacing([6.0, 6.0]).show(ui, |ui| {
                for (i, ft) in FunctionType::ALL.into_iter().enumerate() {
                    if theme::tip(
                        ui.add_sized([136.0, 24.0], egui::Button::new(format!("+ {}", t(ft.key())))),
                        &t(ft.key()),
                        &t(&format!("{}_tip", ft.key())),
                    )
                    .clicked()
                    {
                        new_function(app, ft);
                    }
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
            ui.add_space(4.0);
            let r = ui.add_sized([278.0, 24.0], egui::Button::new(t("fn.templates")));
            let r = theme::tip(r, &t("fn.templates"), &t("fn.templates_tip"));
            if r.clicked() {
                app.fns.gallery = Some(0);
            }
            ui.add_space(6.0);
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                let filter = app.fns.filter.to_lowercase();
                for ft in FunctionType::ALL {
                    let list: Vec<(u32, String)> = app
                        .project
                        .functions
                        .iter()
                        .filter(|f| f.ftype() == ft && (filter.is_empty() || f.name.to_lowercase().contains(&filter)))
                        .map(|f| (f.id, f.name.clone()))
                        .collect();
                    if list.is_empty() {
                        continue;
                    }
                    theme::section(ui, &format!("{}  ({})", t(&format!("{}s", ft.key())), list.len()));
                    for (id, name) in list {
                        let on = running.contains(&id);
                        let sel = app.fns.selected == Some(id);
                        let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
                        let p = ui.painter().clone();
                        if sel {
                            p.rect_filled(rect, CornerRadius::ZERO, theme::ACCENT_DIM());
                        } else if r.hovered() {
                            p.rect_filled(rect, CornerRadius::ZERO, theme::CARD());
                        }
                        theme::led(&p, rect.left_center() + Vec2::new(10.0, 0.0), on, theme::GREEN);
                        p.text(
                            rect.left_center() + Vec2::new(22.0, 0.0),
                            Align2::LEFT_CENTER,
                            ft.icon(),
                            FontId::monospace(10.5),
                            theme::DIM(),
                        );
                        p.text(
                            rect.left_center() + Vec2::new(46.0, 0.0),
                            Align2::LEFT_CENTER,
                            &name,
                            FontId::proportional(13.0),
                            if sel { theme::STRONG() } else { theme::TEXT() },
                        );
                        let go = Rect::from_min_size(rect.right_top() + Vec2::new(-30.0, 2.0), Vec2::new(26.0, 20.0));
                        let gr = ui.interact(go, egui::Id::new(("fgo", id)), Sense::click());
                        if r.hovered() || gr.hovered() || on {
                            p.rect_stroke(
                                go,
                                theme::R,
                                Stroke::new(1.0_f32, if gr.hovered() { theme::TEXT() } else { theme::LINE() }),
                                egui::StrokeKind::Inside,
                            );
                            p.text(
                                go.center(),
                                Align2::CENTER_CENTER,
                                if on { "■" } else { "▶" },
                                FontId::proportional(11.0),
                                if on { theme::GREEN } else { theme::TEXT() },
                            );
                        }
                        if gr.on_hover_text(t("fn.run_hint")).clicked() {
                            {
                                if !app.engine.with(|s| s.is_running(id)) {
                                    super::console::takeover(app, id);
                                }
                                app.engine.with(|s| s.toggle(id));
                            }
                        } else if r.clicked() {
                            app.fns.selected = Some(id);
                        } else if r.double_clicked() {
                            {
                                if !app.engine.with(|s| s.is_running(id)) {
                                    super::console::takeover(app, id);
                                }
                                app.engine.with(|s| s.toggle(id));
                            }
                        }
                    }
                }
                if app.project.functions.is_empty() {
                    theme::note(ui, &t("fn.empty"));
                }
            });
        });
    egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, ..Default::default() })).show_inside(
        ui,
        |ui| {
            let Some(id) = app.fns.selected else {
                theme::note(ui, &t("fn.select_hint"));
                return;
            };
            let Some(f) = app.project.function(id).cloned() else {
                app.fns.selected = None;
                return;
            };
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| editor(app, ui, f, running.contains(&id)));
        },
    );
    if let Some(id) = app.fns.confirm_delete {
        let name = app.function_name(Some(id));
        let mut close = false;
        egui::Modal::new(egui::Id::new("del_fn")).show(ui.ctx(), |ui| {
            ui.heading(t("fn.delete_title"));
            ui.label(crate::i18n::tf("fn.delete_text", &[("name", name)]));
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::STRONG())).fill(theme::RED)).clicked() {
                    delete_function(app, id);
                    close = true;
                }
                if ui.button(t("dlg.cancel")).clicked() {
                    close = true;
                }
            });
        });
        if close {
            app.fns.confirm_delete = None;
        }
    }
}

fn delete_function(app: &mut App, id: u32) {
    app.engine.with(|s| s.stop(id));
    app.project.functions.retain(|f| f.id != id);
    for f in app.project.functions.iter_mut() {
        match &mut f.body {
            FunctionBody::Chaser { steps, .. } => steps.retain(|s| s.function != id),
            FunctionBody::Collection { members } => members.retain(|m| *m != id),
            _ => {}
        }
    }
    for p in app.project.console.pages.iter_mut() {
        for w in p.widgets.iter_mut() {
            match &mut w.kind {
                WidgetKind::Button { function, .. } if *function == Some(id) => *function = None,
                WidgetKind::Slider { mode: SliderMode::Playback { function } | SliderMode::EffectSpeed { function }, .. }
                    if *function == Some(id) =>
                {
                    *function = None
                }
                WidgetKind::CueList { chaser } if *chaser == Some(id) => *chaser = None,
                _ => {}
            }
        }
    }
    app.fns.selected = None;
    app.touch();
}

fn editor(app: &mut App, ui: &mut egui::Ui, mut f: Function, running: bool) {
    let before = f.clone();
    ui.horizontal(|ui| {
        theme::tag(ui, f.ftype().icon(), theme::DIM());
        ui.add(egui::TextEdit::singleline(&mut f.name).font(egui::TextStyle::Heading).desired_width(320.0));
        ui.label(RichText::new(format!("{}  #{}", t(f.ftype().key()), f.id)).color(theme::DIM()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::RED))).clicked() {
                app.fns.confirm_delete = Some(f.id);
            }
            if ui.button(t("fn.duplicate")).clicked() {
                let id = app.project.alloc_id();
                let mut c = f.clone();
                c.id = id;
                c.name = format!("{} (2)", c.name);
                app.project.functions.push(c);
                app.fns.selected = Some(id);
                app.touch();
            }
            let txt = if running { t("fn.stop") } else { t("fn.test") };
            let b = egui::Button::new(RichText::new(txt).strong().color(if running { Color32::BLACK } else { theme::TEXT() }))
                .fill(if running { theme::GREEN } else { theme::CARD_HI() })
                .min_size(Vec2::new(80.0, 22.0));
            if ui.add(b).on_hover_text(t("fn.test_hint")).clicked() {
                let id = f.id;
                {
                    if !app.engine.with(|s| s.is_running(id)) {
                        super::console::takeover(app, id);
                    }
                    app.engine.with(|s| s.toggle(id));
                }
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label(t("fn.fade_in"));
        ui.add(egui::DragValue::new(&mut f.fade_in).range(0.0..=600.0).speed(0.05).suffix(" s").max_decimals(2));
        ui.label(t("fn.fade_out"));
        ui.add(egui::DragValue::new(&mut f.fade_out).range(0.0..=600.0).speed(0.05).suffix(" s").max_decimals(2));
    });
    ui.add_space(6.0);
    let fid = f.id;
    match &mut f.body {
        FunctionBody::Scene { values, palettes } => scene_editor(app, ui, fid, values, palettes),
        FunctionBody::Chaser { steps, order, bpm_mode } => chaser_editor(app, ui, steps, order, bpm_mode),
        FunctionBody::Effect(e) => effect_editor(app, ui, e),
        FunctionBody::Collection { members } => collection_editor(app, ui, fid, members),
        FunctionBody::PixelMap(pm) => pixelmap_editor(app, ui, fid, pm),
    }
    if f != before {
        if let Some(m) = app.project.function_mut(f.id) {
            *m = f;
        }
        app.touch();
    }
}

fn scene_palettes(app: &mut App, ui: &mut egui::Ui, values: &mut Vec<SceneValue>, palettes: &mut Vec<u32>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("pal.in_scene")).color(theme::DIM()));
        let mut remove = None;
        for (i, pid) in palettes.iter().enumerate() {
            let (name, kind) = app
                .project
                .palette(*pid)
                .map(|p| (p.name.clone(), t(p.kind.key())))
                .unwrap_or_else(|| (t("common.missing"), String::new()));
            let sw = app.project.palette_swatch(*pid);
            ui.add_space(2.0);
            egui::Frame::new()
                .fill(theme::CARD())
                .stroke(Stroke::new(1.0_f32, theme::LINE()))
                .inner_margin(egui::Margin::symmetric(6, 2))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(c) = sw {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                            ui.painter().rect_filled(r, egui::CornerRadius::same(1), theme::rgb(c));
                        }
                        ui.label(RichText::new(&name).color(theme::STRONG()));
                        ui.label(RichText::new(kind).size(10.5).color(theme::DIM()));
                        if ui.small_button("✖").on_hover_text(t("pal.remove_from_scene")).clicked() {
                            remove = Some(i);
                        }
                    });
                });
        }
        if let Some(i) = remove {
            palettes.remove(i);
        }
        let avail: Vec<(u32, String, String)> =
            app.project.palettes.iter().filter(|p| !palettes.contains(&p.id)).map(|p| (p.id, p.name.clone(), t(p.kind.key()))).collect();
        if !avail.is_empty() {
            egui::ComboBox::from_id_salt("scene_add_pal").selected_text(t("pal.add_to_scene")).width(150.0).show_ui(ui, |ui| {
                for (id, name, kind) in &avail {
                    if ui.selectable_label(false, format!("{name}  ·  {kind}")).clicked() {
                        if let Some(p) = app.project.palette(*id) {
                            values.retain(|v| !p.values.iter().any(|q| q.fixture == v.fixture && q.channel == v.channel));
                        }
                        palettes.push(*id);
                    }
                }
            });
        } else if app.project.palettes.is_empty() {
            ui.label(RichText::new(t("pal.none_yet")).size(11.5).color(theme::DIM()));
        }
        theme::hint(ui, &t("pal.scene_hint"));
    });
}

fn scene_editor(app: &mut App, ui: &mut egui::Ui, fid: u32, values: &mut Vec<SceneValue>, palettes: &mut Vec<u32>) {
    scene_palettes(app, ui, values, palettes);
    ui.add_space(4.0);
    {
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("scene.capture")).on_hover_text(t("scene.capture_hint")).clicked() {
                let out = app.engine.with(|s| s.output.clone());
                let mut ids: Vec<u32> = values.iter().map(|v| v.fixture).collect();
                ids.dedup();
                if ids.is_empty() {
                    ids = app.project.fixtures.iter().map(|f| f.id).collect();
                }
                values.clear();
                for id in ids {
                    let Some(fx) = app.project.fixture(id) else { continue };
                    for ch in 0..fx.channels.len() {
                        let a = fx.address as usize - 1 + ch;
                        if a < 512 {
                            let v = out.get(fx.universe).map(|u| u[a]).unwrap_or(0);
                            values.push(SceneValue { fixture: id, channel: ch as u16, value: v });
                        }
                    }
                }
            }
            if ui.button(t("scene.zero")).clicked() {
                for v in values.iter_mut() {
                    v.value = 0;
                }
            }
            if ui.button(t("scene.full")).on_hover_text(t("scene.full_hint")).clicked() {
                for v in values.iter_mut() {
                    let kind = app.project.fixture(v.fixture).and_then(|f| f.channels.get(v.channel as usize)).map(|c| c.kind);
                    if kind == Some(ChannelKind::Dimmer) {
                        v.value = 255;
                    }
                }
            }
            theme::hint(ui, &t("scene.hint"));
        });
    }
    ui.add_space(6.0);
    let fixtures = app.project.fixtures.clone();
    ui.collapsing(t("scene.fixtures"), |ui| {
        if fixtures.is_empty() {
            theme::note(ui, &t("scene.no_fixtures"));
        }
        ui.horizontal_wrapped(|ui| {
            for fx in &fixtures {
                let mut on = values.iter().any(|v| v.fixture == fx.id);
                if ui.checkbox(&mut on, &fx.name).changed() {
                    if on {
                        for (i, c) in fx.channels.iter().enumerate() {
                            values.push(SceneValue { fixture: fx.id, channel: i as u16, value: c.default });
                        }
                    } else {
                        values.retain(|v| v.fixture != fx.id);
                    }
                }
            }
        });
    });
    let _ = fid;
    for fx in &fixtures {
        if !values.iter().any(|v| v.fixture == fx.id) {
            continue;
        }
        egui::CollapsingHeader::new(RichText::new(format!("{}   U{} @{}", fx.name, fx.universe + 1, fx.address)).strong())
            .id_salt(("scfx", fx.id))
            .default_open(true)
            .show(ui, |ui| {
                let (r, g, b) = (fx.find(ChannelKind::Red), fx.find(ChannelKind::Green), fx.find(ChannelKind::Blue));
                if let (Some(r), Some(g), Some(b)) = (r, g, b) {
                    let get = |ch: usize, vals: &Vec<SceneValue>| {
                        vals.iter().find(|v| v.fixture == fx.id && v.channel == ch as u16).map(|v| v.value).unwrap_or(0)
                    };
                    let mut c = [get(r, values), get(g, values), get(b, values)];
                    ui.horizontal(|ui| {
                        ui.label(t("scene.color"));
                        if egui::color_picker::color_edit_button_srgb(ui, &mut c).changed() {
                            for (ch, v) in [(r, c[0]), (g, c[1]), (b, c[2])] {
                                set_value(values, fx.id, ch as u16, Some(v));
                            }
                        }
                    });
                }
                egui::Grid::new(("scgrid", fx.id)).num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
                    for (i, c) in fx.channels.iter().enumerate() {
                        let cur = values.iter().find(|v| v.fixture == fx.id && v.channel == i as u16).map(|v| v.value);
                        let mut on = cur.is_some();
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, 14.0), Sense::hover());
                        ui.painter().rect_filled(rect, CornerRadius::ZERO, theme::rgb(c.kind.color()));
                        if ui.checkbox(&mut on, format!("{}. {}", i + 1, c.name)).on_hover_text(t("scene.include_hint")).changed() {
                            set_value(values, fx.id, i as u16, if on { Some(c.default) } else { None });
                        }
                        let mut v = cur.unwrap_or(0) as f32;
                        let r = ui.add_enabled(on, egui::Slider::new(&mut v, 0.0..=255.0).step_by(1.0).trailing_fill(true));
                        if r.changed() {
                            set_value(values, fx.id, i as u16, Some(v as u8));
                        }
                        if !c.capabilities.is_empty() && on {
                            let label = c
                                .capabilities
                                .iter()
                                .find(|cap| (cap.min..=cap.max).contains(&(v as u8)))
                                .map(|cap| cap.name.clone())
                                .unwrap_or_default();
                            egui::ComboBox::from_id_salt(("cap", fx.id, i)).width(170.0).selected_text(label).show_ui(ui, |ui| {
                                for cap in &c.capabilities {
                                    if ui.selectable_label(false, format!("{}–{}  {}", cap.min, cap.max, cap.name)).clicked() {
                                        set_value(values, fx.id, i as u16, Some(cap.min));
                                    }
                                }
                            });
                        } else {
                            ui.label("");
                        }
                        ui.end_row();
                    }
                });
            });
    }
}

fn set_value(values: &mut Vec<SceneValue>, fixture: u32, channel: u16, v: Option<u8>) {
    match v {
        Some(v) => match values.iter_mut().find(|x| x.fixture == fixture && x.channel == channel) {
            Some(x) => x.value = v,
            None => values.push(SceneValue { fixture, channel, value: v }),
        },
        None => values.retain(|x| !(x.fixture == fixture && x.channel == channel)),
    }
}

fn chaser_editor(app: &mut App, ui: &mut egui::Ui, steps: &mut Vec<ChaserStep>, order: &mut RunOrder, bpm_mode: &mut bool) {
    let cur = app.fns.selected.and_then(|id| app.engine.with(|s| s.current_step(id)));
    {
        ui.horizontal(|ui| {
            ui.label(t("chaser.order"));
            egui::ComboBox::from_id_salt("order").selected_text(t(order.key())).show_ui(ui, |ui| {
                for o in RunOrder::ALL {
                    ui.selectable_value(order, o, t(o.key()));
                }
            });
            ui.checkbox(bpm_mode, t("chaser.bpm_mode")).on_hover_text(t("chaser.bpm_hint"));
            theme::hint(ui, &t("chaser.hint"));
        });
    }
    ui.add_space(6.0);
    let scenes: Vec<(u32, String)> =
        app.project.functions.iter().filter(|f| f.ftype() == FunctionType::Scene).map(|f| (f.id, f.name.clone())).collect();
    let unit = if *bpm_mode { t("chaser.beats") } else { "s".to_string() };
    let mut remove = None;
    let mut swap = None;
    egui::Grid::new("steps").striped(true).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
        ui.label(RichText::new("#").color(theme::DIM()));
        ui.label(RichText::new(t("chaser.scene")).color(theme::DIM()));
        ui.label(RichText::new(t("chaser.fade")).color(theme::DIM()));
        ui.label(RichText::new(t("chaser.hold")).color(theme::DIM()));
        ui.label(RichText::new(t("chaser.go")).color(theme::DIM())).on_hover_text(t("chaser.go_hint"));
        ui.label(RichText::new(t("chaser.note")).color(theme::DIM()));
        ui.label("");
        ui.end_row();
        let n = steps.len();
        for (i, s) in steps.iter_mut().enumerate() {
            let active = cur == Some(i);
            ui.label(RichText::new(format!("{}", i + 1)).color(if active { theme::ACCENT() } else { theme::TEXT() }).strong());
            let name = scenes.iter().find(|x| x.0 == s.function).map(|x| x.1.clone()).unwrap_or_else(|| t("common.missing"));
            egui::ComboBox::from_id_salt(("st", i)).width(200.0).selected_text(name).show_ui(ui, |ui| {
                for (id, n) in &scenes {
                    ui.selectable_value(&mut s.function, *id, n);
                }
            });
            ui.add(egui::DragValue::new(&mut s.fade).range(0.0..=600.0).speed(0.05).max_decimals(2).suffix(format!(" {unit}")));
            ui.add(egui::DragValue::new(&mut s.hold).range(0.0..=3600.0).speed(0.05).max_decimals(2).suffix(format!(" {unit}")))
                .on_hover_text(t("chaser.hold_hint"));
            ui.checkbox(&mut s.go, "").on_hover_text(t("chaser.go_hint"));
            ui.add(egui::TextEdit::singleline(&mut s.note).desired_width(140.0));
            ui.horizontal(|ui| {
                if i > 0 && theme::arrow_button(ui, true).clicked() {
                    swap = Some((i, i - 1));
                }
                if i + 1 < n && theme::arrow_button(ui, false).clicked() {
                    swap = Some((i, i + 1));
                }
                if ui.small_button("✖").clicked() {
                    remove = Some(i);
                }
            });
            ui.end_row();
        }
    });
    if let Some((a, b)) = swap {
        steps.swap(a, b);
    }
    if let Some(i) = remove {
        steps.remove(i);
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (fade, hold) = steps.last().map(|s| (s.fade, s.hold)).unwrap_or((0.0, 1.0));
        if ui.button(t("chaser.add_step")).clicked() {
            if let Some((id, _)) = scenes.first() {
                steps.push(ChaserStep { function: *id, fade, hold, note: String::new(), go: false });
            }
        }
        if ui.button(t("chaser.add_all")).clicked() {
            for (id, _) in &scenes {
                steps.push(ChaserStep { function: *id, fade, hold, note: String::new(), go: false });
            }
        }
        if ui.button(t("chaser.set_all")).on_hover_text(t("chaser.set_all_hint")).clicked() {
            for s in steps.iter_mut() {
                s.fade = fade;
                s.hold = hold;
            }
        }
    });
    if scenes.is_empty() {
        theme::note(ui, &t("chaser.no_scenes"));
    }
}

fn fits(f: &Fixture, g: EffectGroup) -> bool {
    match g {
        EffectGroup::Movement => f.has(ChannelKind::Pan) || f.has(ChannelKind::Tilt),
        EffectGroup::Color => f.has(ChannelKind::Red) && f.has(ChannelKind::Green) && f.has(ChannelKind::Blue),
        EffectGroup::Intensity => {
            f.has(ChannelKind::Dimmer) || f.has(ChannelKind::Red) || f.has(ChannelKind::White) || f.has(ChannelKind::Shutter)
        }
    }
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(130.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(130.0);
            ui.label(RichText::new(label).color(theme::DIM()));
        });
        add(ui);
    });
    ui.add_space(3.0);
}

fn effect_editor(app: &mut App, ui: &mut egui::Ui, e: &mut EffectParams) {
    let group = e.kind.group();
    row(ui, &t("fx.type"), |ui| {
        egui::ComboBox::from_id_salt("fxkind").width(240.0).height(560.0).selected_text(t(e.kind.key())).show_ui(ui, |ui| {
            for (g, key) in [
                (EffectGroup::Movement, "fx.group_move"),
                (EffectGroup::Color, "fx.group_color"),
                (EffectGroup::Intensity, "fx.group_intensity"),
            ] {
                ui.label(RichText::new(t(key)).color(theme::DIM()).small());
                for k in EffectKind::ALL.into_iter().filter(|k| k.group() == g) {
                    if ui.selectable_label(e.kind == k, t(k.key())).clicked() && e.kind != k {
                        let old_group = e.kind.group();
                        e.kind = k;
                        e.speed = k.default_speed();
                        if old_group != g && g == EffectGroup::Intensity {
                            e.color_a = [255, 255, 255];
                        } else if old_group == EffectGroup::Intensity && g == EffectGroup::Color {
                            e.color_a = [255, 40, 160];
                        }
                        let ok = e.fixtures.iter().any(|id| app.project.fixture(*id).map(|f| fits(f, g)).unwrap_or(false));
                        if !ok {
                            e.fixtures = crate::templates::fitting(&app.project, g);
                        } else {
                            e.fixtures.retain(|id| app.project.fixture(*id).map(|f| fits(f, g)).unwrap_or(false));
                        }
                    }
                }
            }
        });
    });
    theme::note(ui, &t(&format!("{}.desc", e.kind.key())));
    ui.add_space(6.0);
    preview(ui, app, e);
    ui.add_space(8.0);

    let fitting = crate::templates::fitting(&app.project, group);
    let good = e.fixtures.iter().filter(|id| app.project.fixture(**id).map(|f| fits(f, group)).unwrap_or(false)).count();
    theme::section(ui, &t("fx.fixtures"));
    if fitting.is_empty() {
        ui.label(
            RichText::new(t(match group {
                EffectGroup::Movement => "fx.need_movers",
                EffectGroup::Color => "fx.need_rgb",
                EffectGroup::Intensity => "fx.need_any",
            }))
            .color(theme::YELLOW),
        );
    } else if good == 0 {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("fx.no_fitting_chosen")).color(theme::YELLOW));
            if ui.add(theme::primary(tf("fx.use_all_fitting", &[("n", fitting.len().to_string())]))).clicked() {
                e.fixtures = fitting.clone();
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tf("fx.chosen_count", &[("n", good.to_string()), ("m", fitting.len().to_string())])).color(theme::TEXT()),
            );
            if good < fitting.len() && ui.small_button(tf("fx.use_all_fitting", &[("n", fitting.len().to_string())])).clicked() {
                e.fixtures = fitting.clone();
            }
            if ui.small_button(t("fx.none")).clicked() {
                e.fixtures.clear();
            }
        });
    }
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        for f in app.project.fixtures.iter().filter(|f| fits(f, group)) {
            let mut on = e.fixtures.contains(&f.id);
            let pos = e.fixtures.iter().position(|x| *x == f.id);
            let label = match pos {
                Some(i) => format!("{}. {}", i + 1, f.name),
                None => f.name.clone(),
            };
            if ui.toggle_value(&mut on, label).on_hover_text(t("fx.order_hint")).changed() {
                if on {
                    e.fixtures.push(f.id);
                } else {
                    e.fixtures.retain(|x| *x != f.id);
                }
            }
        }
    });
    ui.add_space(8.0);

    theme::section(ui, &t("fx.params"));
    row(ui, &t("fx.timing"), |ui| {
        ui.selectable_value(&mut e.bpm_sync, false, t("fx.free"));
        ui.selectable_value(&mut e.bpm_sync, true, t("fx.sync_bpm"));
    });
    if e.bpm_sync {
        row(ui, &t("fx.one_cycle"), |ui| {
            for b in [0.5f32, 1.0, 2.0, 4.0, 8.0, 16.0] {
                let txt = if b < 1.0 { "½".to_string() } else { format!("{b:.0}") };
                if ui.selectable_label((e.beats - b).abs() < 0.01, txt).clicked() {
                    e.beats = b;
                }
            }
            ui.label(RichText::new(t("chaser.beats")).color(theme::DIM()));
        });
    } else {
        row(ui, &t("fx.speed"), |ui| {
            let d = e.kind.default_speed();
            for (key, m) in [("fx.slow", 0.4f32), ("fx.normal", 1.0), ("fx.fast", 2.5)] {
                if ui.selectable_label((e.speed / d - m).abs() < 0.05, t(key)).clicked() {
                    e.speed = d * m;
                }
            }
            ui.add(egui::Slider::new(&mut e.speed, 0.01..=20.0).logarithmic(true).suffix(" Hz"));
        });
    }
    row(ui, &t("fx.spread_simple"), |ui| {
        ui.label(RichText::new(t("fx.together")).size(12.0).color(theme::DIM()));
        ui.add(egui::Slider::new(&mut e.spread, 0.0..=1.0).show_value(false));
        ui.label(RichText::new(t("fx.one_after")).size(12.0).color(theme::DIM()));
    });
    match group {
        EffectGroup::Movement => {
            row(ui, &t("fx.size"), |ui| {
                ui.label(RichText::new(t("fx.small")).size(12.0).color(theme::DIM()));
                ui.add(egui::Slider::new(&mut e.size, 0.0..=1.0).show_value(false));
                ui.label(RichText::new(t("fx.big")).size(12.0).color(theme::DIM()));
            });
        }
        EffectGroup::Color
            if !matches!(e.kind, EffectKind::Rainbow | EffectKind::Police | EffectKind::RandomColor | EffectKind::RainbowStrobe) =>
        {
            row(ui, &t("fx.colors"), |ui| {
                egui::color_picker::color_edit_button_srgb(ui, &mut e.color_a);
                if matches!(
                    e.kind,
                    EffectKind::ColorFade
                        | EffectKind::ColorChase
                        | EffectKind::Alternate
                        | EffectKind::ColorSparkle
                        | EffectKind::GradientWave
                        | EffectKind::ColorBounce
                ) {
                    egui::color_picker::color_edit_button_srgb(ui, &mut e.color_b);
                }
            });
        }
        EffectGroup::Color => {}
        EffectGroup::Intensity if e.kind != EffectKind::Fire => {
            row(ui, &t("fx.color_rgb"), |ui| {
                egui::color_picker::color_edit_button_srgb(ui, &mut e.color_a);
                theme::hint(ui, &t("fx.color_rgb_hint"));
            });
        }
        EffectGroup::Intensity => {}
    }
    ui.add_space(4.0);
    egui::CollapsingHeader::new(t("fx.more")).id_salt("fx_more").show(ui, |ui| {
        row(ui, &t("fx.reverse"), |ui| {
            ui.checkbox(&mut e.reverse, "");
        });
        if group != EffectGroup::Movement {
            row(ui, &t("fx.width"), |ui| {
                ui.add(egui::Slider::new(&mut e.width, 0.01..=1.0));
                theme::hint(ui, &t("fx.width_hint"));
            });
        } else {
            row(ui, &t("fx.center_x"), |ui| {
                ui.add(egui::Slider::new(&mut e.center_x, 0.0..=1.0));
            });
            row(ui, &t("fx.center_y"), |ui| {
                ui.add(egui::Slider::new(&mut e.center_y, 0.0..=1.0));
            });
        }
        row(ui, &t("fx.light_on"), |ui| {
            ui.checkbox(&mut e.open_dimmer, "");
            theme::hint(ui, &t("fx.light_on_hint"));
        });
        if group != EffectGroup::Movement {
            row(ui, &t("fx.use_white"), |ui| {
                ui.checkbox(&mut e.use_white, "");
                theme::hint(ui, &t("fx.use_white_hint"));
            });
        }
    });
}

fn preview(ui: &mut egui::Ui, app: &App, e: &EffectParams) {
    let time = ui.input(|i| i.time);
    let bpm = app.engine.with(|s| s.bpm) as f64;
    let phase = if e.bpm_sync { time * bpm / 60.0 / e.beats.max(0.0625) as f64 } else { time * e.speed as f64 };
    let n = e.fixtures.len().max(1).min(32);
    let h = if e.kind.group() == EffectGroup::Movement { 180.0 } else { 70.0 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(760.0), h), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, theme::R, theme::BG());
    p.rect_stroke(rect, theme::R, Stroke::new(1.0_f32, theme::LINE()), egui::StrokeKind::Inside);
    p.text(rect.left_top() + Vec2::new(8.0, 6.0), Align2::LEFT_TOP, t("fx.preview"), FontId::proportional(10.5), theme::DIM());
    if e.kind.group() == EffectGroup::Movement {
        let area = Rect::from_center_size(rect.center(), Vec2::splat(h - 20.0));
        p.rect_stroke(area, theme::R, Stroke::new(1.0_f32, theme::LINE()), egui::StrokeKind::Inside);
        for i in 0..n {
            let mut trail = Vec::new();
            for k in 0..40 {
                let s = effects::sample(e, phase - k as f64 * 0.01, i, n);
                trail
                    .push(Pos2::new(area.left() + s.pan.unwrap_or(0.5) * area.width(), area.top() + s.tilt.unwrap_or(0.5) * area.height()));
            }
            p.add(egui::Shape::line(trail.clone(), Stroke::new(1.0_f32, theme::ACCENT().gamma_multiply(0.3))));
            p.rect_filled(
                Rect::from_center_size(trail[0], Vec2::splat(8.0)),
                CornerRadius::same(1),
                theme::ACCENT().lerp_to_gamma(theme::BLUE, i as f32 / n as f32),
            );
        }
    } else {
        let gap = 8.0;
        let size = ((rect.width() - 40.0) / n as f32 - gap).clamp(8.0, 44.0);
        let total = n as f32 * (size + gap);
        let x0 = rect.center().x - total / 2.0 + size / 2.0;
        for i in 0..n {
            let s = effects::sample(e, phase, i, n);
            let base = s.rgb.unwrap_or([e.color_a[0] as f32 / 255.0, e.color_a[1] as f32 / 255.0, e.color_a[2] as f32 / 255.0]);
            let k = s.intensity.unwrap_or(1.0);
            let c = Color32::from_rgb((base[0] * k * 255.0) as u8, (base[1] * k * 255.0) as u8, (base[2] * k * 255.0) as u8);
            let center = Pos2::new(x0 + i as f32 * (size + gap), rect.center().y + 6.0);
            let cell = Rect::from_center_size(center, Vec2::splat(size));
            p.rect_filled(cell, theme::R, c);
            p.rect_stroke(cell, theme::R, Stroke::new(1.0_f32, theme::LINE()), egui::StrokeKind::Outside);
        }
    }
    ui.ctx().request_repaint();
}

fn collection_editor(app: &mut App, ui: &mut egui::Ui, fid: u32, members: &mut Vec<u32>) {
    theme::hint(ui, &t("collection.hint"));
    ui.add_space(4.0);
    let all: Vec<(u32, String, FunctionType)> =
        app.project.functions.iter().filter(|f| f.id != fid).map(|f| (f.id, f.name.clone(), f.ftype())).collect();
    for (id, name, ft) in all {
        let mut on = members.contains(&id);
        if ui.checkbox(&mut on, format!("{}  {}", ft.icon(), name)).changed() {
            if on {
                members.push(id);
            } else {
                members.retain(|m| *m != id);
            }
        }
    }
}

fn rgb_fixtures(app: &App) -> Vec<u32> {
    let mut v: Vec<&Fixture> =
        app.project.fixtures.iter().filter(|f| f.has(ChannelKind::Red) && f.has(ChannelKind::Green) && f.has(ChannelKind::Blue)).collect();
    v.sort_by_key(|f| (f.universe, f.address));
    v.into_iter().map(|f| f.id).collect()
}

fn fill_grid(pm: &mut PixelMapParams, fixtures: &[u32], snake: bool) {
    let cols = pm.cols.max(1) as usize;
    let need_rows = fixtures.len().div_ceil(cols).max(1) as u16;
    if need_rows > pm.rows {
        pm.resize(pm.cols, need_rows.min(64));
    }
    for c in pm.cells.iter_mut() {
        *c = None;
    }
    for (i, id) in fixtures.iter().enumerate() {
        let row = i / cols;
        let mut col = i % cols;
        if snake && row % 2 == 1 {
            col = cols - 1 - col;
        }
        if let Some(c) = pm.cells.get_mut(row * cols + col) {
            *c = Some(*id);
        }
    }
}

fn pixelmap_editor(app: &mut App, ui: &mut egui::Ui, fid: u32, pm: &mut PixelMapParams) {
    let rgb = rgb_fixtures(app);
    ui.horizontal_wrapped(|ui| {
        ui.label(t("px.grid"));
        let (mut c, mut r) = (pm.cols, pm.rows);
        let a = ui.add(egui::DragValue::new(&mut c).range(1..=64).speed(0.1).prefix(format!("{} ", t("px.cols"))));
        ui.label("×");
        let b = ui.add(egui::DragValue::new(&mut r).range(1..=64).speed(0.1).prefix(format!("{} ", t("px.rows"))));
        if (a.changed() || b.changed()) && (c != pm.cols || r != pm.rows) {
            pm.resize(c, r);
        }
        ui.separator();
        if ui.button(t("px.fill")).on_hover_text(t("px.fill_tip")).clicked() {
            fill_grid(pm, &rgb, false);
        }
        if ui.button(t("px.fill_snake")).on_hover_text(t("px.fill_snake_tip")).clicked() {
            fill_grid(pm, &rgb, true);
        }
        if ui.button(t("px.clear")).clicked() {
            for c in pm.cells.iter_mut() {
                *c = None;
            }
        }
        theme::hint(ui, &t("px.hint"));
    });
    ui.add_space(6.0);
    let running = app.engine.with(|s| s.is_running(fid));
    let (time, beat) = app.engine.with(|s| (s.time(), s.beat_phase()));
    let ph = crate::pixelmap::phase(pm, time, beat);
    let img = if pm.pattern == PixelPattern::Image { crate::pixelmap::image(&pm.image) } else { None };
    let avail = ui.available_width().min(900.0);
    let cell = (avail / pm.cols.max(1) as f32).clamp(14.0, 56.0);
    let size = Vec2::new(cell * pm.cols as f32, cell * pm.rows as f32);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::ZERO, theme::n(14, 14, 16));
    let hover = resp.hover_pos();
    let mut clicked_cell = None;
    let names: std::collections::HashMap<u32, String> = app.project.fixtures.iter().map(|f| (f.id, f.name.clone())).collect();
    for row in 0..pm.rows as usize {
        for col in 0..pm.cols as usize {
            let r = Rect::from_min_size(Pos2::new(rect.left() + col as f32 * cell, rect.top() + row as f32 * cell), Vec2::splat(cell))
                .shrink(1.5);
            let fx = pm.cell(col, row);
            let c = crate::pixelmap::sample(pm, col, row, ph, img.as_deref());
            let col32 = Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
            if fx.is_some() {
                p.rect_filled(r, CornerRadius::same(2), col32);
            } else {
                p.rect_filled(r, CornerRadius::same(2), col32.gamma_multiply(0.12));
                p.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0_f32, theme::n(44, 44, 50)), egui::StrokeKind::Inside);
            }
            if let Some(id) = fx {
                if cell >= 30.0 {
                    let name = names.get(&id).cloned().unwrap_or_default();
                    let short: String = name.chars().take(((cell / 7.0) as usize).max(2)).collect();
                    let lum = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1;
                    p.text(
                        r.center_bottom() + Vec2::new(0.0, -3.0),
                        Align2::CENTER_BOTTOM,
                        short,
                        FontId::proportional(9.5),
                        if lum > 0.55 { Color32::BLACK } else { Color32::WHITE },
                    );
                }
            }
            if hover.map(|h| r.expand(1.5).contains(h)).unwrap_or(false) {
                p.rect_stroke(r, CornerRadius::same(2), Stroke::new(2.0_f32, theme::ACCENT()), egui::StrokeKind::Inside);
                if resp.clicked() {
                    clicked_cell = Some((col, row, false));
                } else if resp.secondary_clicked() {
                    clicked_cell = Some((col, row, true));
                }
            }
        }
    }
    if let Some((col, row, clear)) = clicked_cell {
        let idx = row * pm.cols as usize + col;
        if clear {
            if let Some(c) = pm.cells.get_mut(idx) {
                *c = None;
            }
        } else if let Some(b) = app.fns.px_brush.or_else(|| rgb.iter().copied().find(|id| !pm.cells.contains(&Some(*id)))) {
            for c in pm.cells.iter_mut() {
                if *c == Some(b) {
                    *c = None;
                }
            }
            if let Some(c) = pm.cells.get_mut(idx) {
                *c = Some(b);
            }
            app.fns.px_brush = rgb.iter().copied().find(|id| !pm.cells.contains(&Some(*id)));
        }
    }
    let _ = running;
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("px.brush")).color(theme::DIM()));
        for id in &rgb {
            let placed = pm.cells.contains(&Some(*id));
            let sel = app.fns.px_brush == Some(*id);
            let name = names.get(id).cloned().unwrap_or_default();
            let txt = RichText::new(if placed { format!("{name} ✓") } else { name }).color(if placed && !sel {
                theme::DIM()
            } else {
                theme::TEXT()
            });
            if ui.selectable_label(sel, txt).clicked() {
                app.fns.px_brush = if sel { None } else { Some(*id) };
            }
        }
        if rgb.is_empty() {
            theme::note(ui, &t("px.no_rgb"));
        }
    });
    ui.add_space(8.0);
    egui::Grid::new("px_params").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
        ui.label(t("px.pattern"));
        egui::ComboBox::from_id_salt("px_pat").width(180.0).selected_text(t(pm.pattern.key())).show_ui(ui, |ui| {
            for pat in PixelPattern::ALL {
                ui.selectable_value(&mut pm.pattern, pat, t(pat.key()));
            }
        });
        ui.end_row();
        if pm.pattern.uses_colors() {
            ui.label(t("px.colors"));
            ui.horizontal(|ui| {
                egui::color_picker::color_edit_button_srgb(ui, &mut pm.color_a);
                ui.label(RichText::new(t("px.on")).color(theme::DIM()));
                egui::color_picker::color_edit_button_srgb(ui, &mut pm.color_b);
                ui.label(RichText::new(t("px.background")).color(theme::DIM()));
                if ui.small_button("⇄").on_hover_text(t("px.swap")).clicked() {
                    std::mem::swap(&mut pm.color_a, &mut pm.color_b);
                }
            });
            ui.end_row();
        }
        if pm.pattern == PixelPattern::Image {
            ui.label(t("px.image_file"));
            ui.horizontal(|ui| {
                let name = std::path::Path::new(&pm.image)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| t("px.no_image"));
                ui.label(RichText::new(name).color(theme::STRONG()));
                if ui.button(t("px.pick_image")).clicked() {
                    if let Some(f) = rfd::FileDialog::new().add_filter(t("px.images"), &["png", "jpg", "jpeg"]).pick_file() {
                        crate::pixelmap::forget_image(&pm.image);
                        pm.image = f.to_string_lossy().to_string();
                    }
                }
                if !pm.image.is_empty() && crate::pixelmap::image_failed(&pm.image) {
                    ui.label(RichText::new(t("px.image_failed")).color(theme::RED));
                }
            });
            ui.end_row();
        }
        ui.label(t("px.speed"));
        ui.horizontal(|ui| {
            if pm.bpm_sync {
                ui.add(egui::DragValue::new(&mut pm.beats).range(0.25..=64.0).speed(0.05).suffix(format!(" {}", t("chaser.beats"))));
            } else {
                ui.add(egui::Slider::new(&mut pm.speed, 0.0..=4.0).suffix(" /s").fixed_decimals(2));
            }
            ui.checkbox(&mut pm.bpm_sync, t("px.bpm"));
            ui.checkbox(&mut pm.reverse, t("px.reverse"));
        });
        ui.end_row();
        ui.label(t("px.direction"));
        ui.add(egui::Slider::new(&mut pm.angle, 0.0..=360.0).suffix("°").fixed_decimals(0));
        ui.end_row();
        ui.label(t("px.size"));
        ui.add(egui::Slider::new(&mut pm.scale, 0.25..=8.0).logarithmic(true).fixed_decimals(2));
        ui.end_row();
        ui.label(t("px.output"));
        ui.horizontal(|ui| {
            ui.checkbox(&mut pm.open_dimmer, t("fx.open_dimmer"));
            ui.checkbox(&mut pm.use_white, t("fx.use_white"));
        });
        ui.end_row();
    });
}
