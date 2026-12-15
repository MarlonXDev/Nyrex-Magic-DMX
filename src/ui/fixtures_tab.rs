use super::{theme, App};
use crate::diag::{self, Category};
use crate::fixtures::{ChannelKind, FixtureDef};
use crate::i18n::{t, tf};
use crate::library::{Entry, Source};
use crate::model::*;
use egui::{Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Default)]
pub struct State {
    pub selected: Option<u32>,
    add: Option<AddDialog>,
    highlight: Option<u32>,
}

struct AddDialog {
    search: String,
    entry: Option<Entry>,
    def: Option<FixtureDef>,
    mode: usize,
    count: u32,
    universe: usize,
    address: u16,
    name: String,
    gap: u16,
}

pub fn import_qxf(app: &mut App) {
    let Some(files) = rfd::FileDialog::new().add_filter("QLC+ Fixture", &["qxf"]).pick_files() else { return };
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    for f in files {
        match app.library.import_qxf(&f) {
            Ok(d) => ok.push(d.key()),
            Err(e) => {
                diag::warn(Category::Import, format!("{}: {e}", f.display()));
                bad.push(format!("{}: {e}", f.display()));
            }
        }
    }
    let mut text = String::new();
    if !ok.is_empty() {
        text.push_str(&tf("fixtures.imported", &[("list", ok.join(", "))]));
    }
    if !bad.is_empty() {
        text.push_str("\n\n");
        text.push_str(&bad.join("\n"));
    }
    app.message = Some((t("menu.import_qxf"), text));
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if theme::tip(ui.add(theme::primary(t("fixtures.add"))), &t("fixtures.add"), &t("fixtures.add_tip")).clicked() {
            let universe = app.fx.selected.and_then(|id| app.project.fixture(id)).map(|f| f.universe).unwrap_or(0);
            app.fx.add = Some(AddDialog {
                search: String::new(),
                entry: None,
                def: None,
                mode: 0,
                count: 1,
                universe,
                address: 1,
                name: String::new(),
                gap: 0,
            });
        }
        let count = app.library.qlc_count();
        ui.menu_button(t("fixtures.library"), |ui| {
            ui.set_min_width(300.0);
            if ui
                .add(egui::Button::new(t("fixtures.import_file")).frame(false).min_size(egui::vec2(290.0, 24.0)))
                .on_hover_text(t("fixtures.import_file_tip"))
                .clicked()
            {
                ui.close_menu();
                import_qxf(app);
            }
            if ui
                .add(egui::Button::new(t("fixtures.rescan")).frame(false).min_size(egui::vec2(290.0, 24.0)))
                .on_hover_text(t("fixtures.rescan_hint"))
                .clicked()
            {
                ui.close_menu();
                if let Ok(mut s) = app.library.qlc.lock() {
                    *s = None;
                }
                app.library.scan_qlc();
            }
            ui.separator();
            let line = match count {
                Some(n) => tf("fixtures.qlc_found", &[("n", n.to_string())]),
                None => t("fixtures.qlc_scanning"),
            };
            ui.label(RichText::new(line).size(11.5).color(theme::DIM));
            ui.label(RichText::new(tf("fixtures.own_count", &[("n", app.library.user.len().to_string())])).size(11.5).color(theme::DIM));
        })
        .response
        .on_hover_text(t("fixtures.library_tip"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let n = app.project.fixtures.len();
            let ch: usize = app.project.fixtures.iter().map(|f| f.channels.len()).sum();
            ui.label(RichText::new(tf("fixtures.summary", &[("n", n.to_string()), ("c", ch.to_string())])).color(theme::DIM));
        });
    });
    ui.add_space(6.0);
    if app.fx.selected.is_some() {
        egui::SidePanel::right("fx_edit")
            .resizable(true)
            .default_width(390.0)
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::same(8)))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| editor(app, ui));
            });
    }
    egui::TopBottomPanel::bottom("fx_map")
        .resizable(false)
        .frame(egui::Frame::new().inner_margin(egui::Margin::same(4)))
        .show_inside(ui, |ui| address_map(app, ui));
    egui::CentralPanel::default().frame(egui::Frame::new()).show_inside(ui, |ui| table(app, ui));
    add_dialog(app, ui.ctx());
}

fn table(app: &mut App, ui: &mut egui::Ui) {
    if app.project.fixtures.is_empty() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(t("fixtures.empty_title")).strong());
            theme::note(ui, &t("fixtures.empty_text"));
        });
        return;
    }
    let mut order: Vec<usize> = (0..app.project.fixtures.len()).collect();
    order.sort_by_key(|i| (app.project.fixtures[*i].universe, app.project.fixtures[*i].address));
    let rows: Vec<(u32, [String; 6], Color32)> = order
        .iter()
        .map(|i| {
            let f = &app.project.fixtures[*i];
            let kind = f.channels.iter().find(|c| c.kind != ChannelKind::Generic).map(|c| c.kind.color()).unwrap_or([90, 90, 96]);
            (
                f.id,
                [
                    format!("{}", f.universe + 1),
                    format!("{:>3}–{:<3}", f.address, f.end_address()),
                    f.name.clone(),
                    format!("{} {}", f.manufacturer, f.model),
                    f.mode.clone(),
                    f.channels.len().to_string(),
                ],
                theme::rgb(kind),
            )
        })
        .collect();
    let mut clicked = None;
    egui_extras::TableBuilder::new(ui)
        .striped(true)
        .sense(Sense::click())
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(egui_extras::Column::exact(10.0))
        .column(egui_extras::Column::initial(44.0).at_least(36.0))
        .column(egui_extras::Column::initial(86.0).at_least(70.0))
        .column(egui_extras::Column::initial(220.0).at_least(80.0))
        .column(egui_extras::Column::initial(240.0).at_least(80.0))
        .column(egui_extras::Column::initial(150.0).at_least(60.0))
        .column(egui_extras::Column::remainder().at_least(30.0))
        .header(22.0, |mut h| {
            h.col(|_| {});
            for key in [
                "fixtures.col_universe_short",
                "fixtures.col_address",
                "fixtures.col_name",
                "fixtures.col_type",
                "fixtures.col_mode",
                "fixtures.col_channels",
            ] {
                h.col(|ui| {
                    ui.label(RichText::new(t(key).to_uppercase()).size(10.5).strong().color(theme::DIM));
                });
            }
        })
        .body(|body| {
            body.rows(22.0, rows.len(), |mut row| {
                let (id, cells, col) = &rows[row.index()];
                row.set_selected(app.fx.selected == Some(*id));
                row.col(|ui| {
                    let r = ui.max_rect();
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(r.min + Vec2::new(2.0, 4.0), Vec2::new(3.0, r.height() - 8.0)),
                        egui::CornerRadius::ZERO,
                        *col,
                    );
                });
                for (i, c) in cells.iter().enumerate() {
                    row.col(|ui| {
                        let txt = if i == 1 || i == 0 || i == 5 { RichText::new(c).monospace() } else { RichText::new(c) };
                        ui.add(egui::Label::new(txt).selectable(false).truncate());
                    });
                }
                if row.response().clicked() {
                    clicked = Some(*id);
                }
            });
        });
    if let Some(id) = clicked {
        app.fx.selected = Some(id);
    }
}

fn editor(app: &mut App, ui: &mut egui::Ui) {
    let Some(id) = app.fx.selected else { return };
    let Some(mut f) = app.project.fixture(id).cloned() else {
        app.fx.selected = None;
        return;
    };
    let before = f.clone();
    ui.horizontal(|ui| {
        ui.heading(t("fixtures.edit"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("✖").clicked() {
                app.fx.selected = None;
            }
        });
    });
    egui::Grid::new("fx_props").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label(t("fixtures.col_name"));
        ui.text_edit_singleline(&mut f.name);
        ui.end_row();
        ui.label(t("fixtures.col_universe"));
        egui::ComboBox::from_id_salt("fx_uni")
            .selected_text(app.project.universes.get(f.universe).map(|u| u.name.clone()).unwrap_or_default())
            .show_ui(ui, |ui| {
                for (i, u) in app.project.universes.iter().enumerate() {
                    ui.selectable_value(&mut f.universe, i, &u.name);
                }
            });
        ui.end_row();
        ui.label(t("fixtures.col_address"));
        let max = 513 - f.channels.len() as u16;
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut f.address).range(1..=max.max(1)));
            ui.label(RichText::new(format!("– {}", f.address + f.channels.len() as u16 - 1)).color(theme::DIM));
        });
        ui.end_row();
        ui.label(t("fixtures.col_type"));
        ui.label(format!("{} {}  ({})", f.manufacturer, f.model, f.mode));
        ui.end_row();
    });
    ui.horizontal(|ui| {
        let on = app.fx.highlight == Some(id);
        if ui
            .add(egui::Button::new(t("fixtures.highlight")).fill(if on { theme::ACCENT_DIM } else { theme::CARD_HI }))
            .on_hover_text(t("fixtures.highlight_hint"))
            .clicked()
        {
            highlight(app, &f, !on);
            app.fx.highlight = if on { None } else { Some(id) };
        }
        if ui.add(egui::Button::new(RichText::new(t("common.delete")).color(theme::RED))).clicked() {
            delete_fixture(app, id);
        }
    });
    if app.fx.selected.is_none() {
        return;
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("fixtures.channels").to_uppercase()).size(10.5).color(theme::DIM).strong());
        theme::hint(ui, &t("fixtures.channels_hint"));
    });
    egui::Grid::new("fx_ch").num_columns(3).spacing([8.0, 4.0]).striped(true).show(ui, |ui| {
        for (i, c) in f.channels.iter_mut().enumerate() {
            ui.label(RichText::new(format!("{}", f.address as usize + i)).color(theme::DIM));
            ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut c.name));
            egui::ComboBox::from_id_salt(("kind", i)).width(110.0).selected_text(t(c.kind.key())).show_ui(ui, |ui| {
                for k in ChannelKind::ALL {
                    ui.selectable_value(&mut c.kind, k, t(k.key()));
                }
            });
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        if ui.small_button(t("fixtures.add_channel")).clicked() && f.end_address() < 512 {
            let n = f.channels.len() + 1;
            f.channels.push(crate::fixtures::ChannelDef::new(&format!("Channel {n}"), ChannelKind::Generic));
        }
        if f.channels.len() > 1 && ui.small_button(t("fixtures.remove_channel")).clicked() {
            f.channels.pop();
        }
    });
    if f != before {
        if let Some(m) = app.project.fixtures.iter_mut().find(|x| x.id == id) {
            *m = f;
        }
        app.touch();
    }
}

fn highlight(app: &App, f: &Fixture, on: bool) {
    for (i, c) in f.channels.iter().enumerate() {
        let a = f.address as usize - 1 + i;
        if a >= 512 {
            continue;
        }
        let v = match c.kind {
            ChannelKind::Dimmer | ChannelKind::Red | ChannelKind::Green | ChannelKind::Blue | ChannelKind::White => Some(255),
            _ => None,
        };
        if v.is_some() {
            let u = f.universe;
            app.engine.with(|s| s.set_programmer(u, a, if on { v } else { None }));
        }
    }
}

fn delete_fixture(app: &mut App, id: u32) {
    app.project.fixtures.retain(|f| f.id != id);
    for f in app.project.functions.iter_mut() {
        match &mut f.body {
            FunctionBody::Scene { values } => values.retain(|v| v.fixture != id),
            FunctionBody::Effect(e) => e.fixtures.retain(|x| *x != id),
            _ => {}
        }
    }
    for p in app.project.console.pages.iter_mut() {
        for w in p.widgets.iter_mut() {
            match &mut w.kind {
                WidgetKind::XyPad { fixtures, .. } | WidgetKind::ColorPicker { fixtures, .. } => fixtures.retain(|x| *x != id),
                WidgetKind::Slider { mode: SliderMode::Level { channels }, .. } => channels.retain(|c| c.0 != id),
                _ => {}
            }
        }
    }
    app.fx.selected = None;
    app.touch();
}

fn address_map(app: &App, ui: &mut egui::Ui) {
    theme::section(ui, &t("fixtures.map"));
    for (ui_idx, u) in app.project.universes.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.add_sized([110.0, 14.0], egui::Label::new(RichText::new(&u.name).size(11.0).color(theme::DIM)).truncate());
            let w = ui.available_width().max(200.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 14.0), Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, theme::R, theme::BG);
            let cw = rect.width() / 512.0;
            for (k, f) in app.project.fixtures.iter().filter(|f| f.universe == ui_idx).enumerate() {
                let x0 = rect.left() + (f.address as f32 - 1.0) * cw;
                let x1 = rect.left() + f.end_address().min(512) as f32 * cw;
                let col = if k % 2 == 0 { Color32::from_rgb(120, 120, 128) } else { Color32::from_rgb(88, 88, 96) };
                let r = Rect::from_min_max(Pos2::new(x0, rect.top() + 1.0), Pos2::new(x1.max(x0 + 1.5), rect.bottom() - 1.0));
                p.rect_filled(r, CornerRadius::ZERO, if app.fx.selected == Some(f.id) { theme::ACCENT } else { col });
            }
            p.rect_stroke(rect, theme::R, Stroke::new(1.0_f32, theme::LINE), egui::StrokeKind::Inside);
            if let Some(pos) = resp.hover_pos() {
                let addr = (((pos.x - rect.left()) / cw) as u16 + 1).min(512);
                let who = app.project.fixtures.iter().find(|f| f.universe == ui_idx && (f.address..=f.end_address()).contains(&addr));
                resp.on_hover_text(format!("{addr}  {}", who.map(|f| f.name.clone()).unwrap_or_else(|| t("fixtures.free"))));
            }
        });
    }
}

fn add_dialog(app: &mut App, ctx: &egui::Context) {
    let Some(mut d) = app.fx.add.take() else { return };
    let mut close = false;
    let mut add = false;
    egui::Modal::new(egui::Id::new("add_fixture")).show(ctx, |ui| {
        ui.set_width(760.0);
        ui.heading(t("fixtures.add_title"));
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            ui.add(egui::TextEdit::singleline(&mut d.search).hint_text(t("fixtures.search_hint")).desired_width(f32::INFINITY));
            let q = d.search.to_lowercase();
            let entries = app.library.entries();
            egui::ScrollArea::vertical().id_salt("lib").max_height(380.0).auto_shrink([false; 2]).show(ui, |ui| {
                let mut shown = 0;
                let mut last_m = String::new();
                for e in entries.iter().filter(|e| q.is_empty() || format!("{} {}", e.manufacturer, e.model).to_lowercase().contains(&q)) {
                    if shown > 400 {
                        ui.label(RichText::new(t("fixtures.refine")).color(theme::DIM));
                        break;
                    }
                    shown += 1;
                    if e.manufacturer != last_m {
                        last_m = e.manufacturer.clone();
                        ui.label(RichText::new(&e.manufacturer).small().strong().color(theme::DIM));
                    }
                    let tag = match e.source {
                        Source::Builtin(_) => "",
                        Source::User(_) => "  ★",
                        Source::Qlc(_) => "  QLC+",
                    };
                    let sel = d.entry.as_ref() == Some(e);
                    if ui.selectable_label(sel, format!("   {}{}", e.model, tag)).clicked() {
                        d.entry = Some(e.clone());
                        d.def = app.library.get(e);
                        d.mode = 0;
                        d.name = e.model.clone();
                        let n = d.def.as_ref().and_then(|df| df.modes.first()).map(|m| m.channels.len() as u16).unwrap_or(1);
                        d.address = app.project.next_free_address(d.universe, n).unwrap_or(1);
                    }
                }
            });
            let ui = &mut cols[1];
            match &d.def {
                None => theme::note(ui, &t("fixtures.pick_hint")),
                Some(def) => {
                    ui.label(RichText::new(format!("{} {}", def.manufacturer, def.model)).strong());
                    if !def.kind.is_empty() {
                        ui.label(RichText::new(&def.kind).color(theme::DIM));
                    }
                    ui.add_space(4.0);
                    let modes: Vec<String> = def.modes.iter().map(|m| format!("{} ({} ch)", m.name, m.channels.len())).collect();
                    let nch = def.modes.get(d.mode).map(|m| m.channels.len() as u16).unwrap_or(1);
                    egui::Grid::new("add_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label(t("fixtures.col_mode"));
                        egui::ComboBox::from_id_salt("add_mode")
                            .width(220.0)
                            .selected_text(modes.get(d.mode).cloned().unwrap_or_default())
                            .show_ui(ui, |ui| {
                                for (i, m) in modes.iter().enumerate() {
                                    ui.selectable_value(&mut d.mode, i, m);
                                }
                            });
                        ui.end_row();
                        ui.label(t("fixtures.col_name"));
                        ui.text_edit_singleline(&mut d.name);
                        ui.end_row();
                        ui.label(t("fixtures.count"));
                        ui.add(egui::DragValue::new(&mut d.count).range(1..=128));
                        ui.end_row();
                        ui.label(t("fixtures.col_universe"));
                        let prev = d.universe;
                        egui::ComboBox::from_id_salt("add_uni")
                            .selected_text(app.project.universes.get(d.universe).map(|u| u.name.clone()).unwrap_or_default())
                            .show_ui(ui, |ui| {
                                for (i, u) in app.project.universes.iter().enumerate() {
                                    ui.selectable_value(&mut d.universe, i, &u.name);
                                }
                            });
                        if prev != d.universe {
                            d.address = app.project.next_free_address(d.universe, nch).unwrap_or(1);
                        }
                        ui.end_row();
                        ui.label(t("fixtures.col_address"));
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut d.address).range(1..=512));
                            if ui.small_button(t("fixtures.next_free")).clicked() {
                                d.address = app.project.next_free_address(d.universe, nch).unwrap_or(1);
                            }
                        });
                        ui.end_row();
                        ui.label(t("fixtures.gap"));
                        ui.add(egui::DragValue::new(&mut d.gap).range(0..=100));
                        ui.end_row();
                    });
                    let span = (nch + d.gap) as u32 * d.count - d.gap as u32;
                    let end = d.address as u32 + span - 1;
                    ui.label(
                        RichText::new(tf("fixtures.range", &[("a", d.address.to_string()), ("b", end.to_string())])).color(if end > 512 {
                            theme::RED
                        } else {
                            theme::DIM
                        }),
                    );
                    if let Some(m) = def.modes.get(d.mode) {
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical().id_salt("chlist").max_height(160.0).show(ui, |ui| {
                            for (i, c) in m.channels.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(4.0, 12.0), Sense::hover());
                                    ui.painter().rect_filled(r, CornerRadius::ZERO, theme::rgb(c.kind.color()));
                                    ui.label(RichText::new(format!("{}. {}", i + 1, c.name)).small());
                                });
                            }
                        });
                    }
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            let can = d.def.is_some();
            if ui.add_enabled(can, theme::primary(t("fixtures.add_button"))).clicked() {
                add = true;
            }
            if ui.button(t("dlg.cancel")).clicked() {
                close = true;
            }
        });
    });
    if add {
        if let Some(def) = &d.def {
            if let Some(m) = def.modes.get(d.mode) {
                let n = m.channels.len() as u16;
                let mut addr = d.address;
                let mut added = 0;
                for i in 0..d.count {
                    if addr as u32 + n as u32 - 1 > 512 {
                        app.message = Some((t("fixtures.add_title"), tf("fixtures.no_room", &[("n", added.to_string())])));
                        break;
                    }
                    let id = app.project.alloc_id();
                    let name = if d.count > 1 { format!("{} {}", d.name, i + 1) } else { d.name.clone() };
                    app.project.fixtures.push(Fixture {
                        id,
                        name,
                        manufacturer: def.manufacturer.clone(),
                        model: def.model.clone(),
                        mode: m.name.clone(),
                        universe: d.universe,
                        address: addr,
                        channels: m.channels.clone(),
                    });
                    app.fx.selected = Some(id);
                    added += 1;
                    addr += n + d.gap;
                }
                app.touch();
            }
        }
        close = true;
    }
    if !close {
        app.fx.add = Some(d);
    }
}
