use super::{theme, App};
use crate::i18n::{t, tf};
use crate::io;
use crate::model::*;
use egui::{Color32, RichText};

#[derive(Default)]
pub struct State {
    selected: usize,
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    egui::SidePanel::left("uni_list")
        .resizable(true)
        .default_width(330.0)
        .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::same(4)))
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(t("io.universes"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t("io.remove_universe")).on_hover_text(t("io.remove_hint")).clicked() {
                        remove_universe(app);
                    }
                    if ui.button(t("io.add_universe")).clicked() {
                        let n = app.project.universes.len() as u16;
                        app.project.universes.push(Universe {
                            name: format!("Universe {}", n + 1),
                            outputs: vec![{
                                let mut o = OutputCfg::artnet_local(n);
                                o.enabled = false;
                                o
                            }],
                            input: None,
                        });
                        app.io_ui.selected = n as usize;
                        app.touch();
                    }
                });
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                for (i, u) in app.project.universes.iter().enumerate() {
                    let sel = app.io_ui.selected == i;
                    let active: Vec<String> = u.outputs.iter().filter(|o| o.enabled).map(|o| o.summary()).collect();
                    let inp = u
                        .input
                        .as_ref()
                        .filter(|x| x.enabled)
                        .map(|x| format!("{} {}:{}  U{}", x.protocol.label(), x.interface, x.port, x.universe));
                    let lines = 1 + active.len().max(1) + inp.is_some() as usize;
                    let h = 8.0 + lines as f32 * 16.0;
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::click());
                    let p = ui.painter();
                    p.rect_filled(
                        rect,
                        egui::CornerRadius::ZERO,
                        if sel {
                            theme::CARD_HI
                        } else if r.hovered() {
                            theme::CARD
                        } else {
                            theme::PANEL
                        },
                    );
                    if sel {
                        p.rect_filled(
                            egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())),
                            egui::CornerRadius::ZERO,
                            theme::ACCENT,
                        );
                    }
                    p.line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0_f32, theme::LINE));
                    let mut y = rect.top() + 4.0;
                    let x = rect.left() + 10.0;
                    p.text(
                        egui::pos2(x, y),
                        egui::Align2::LEFT_TOP,
                        format!("{:>2}  {}", i + 1, u.name),
                        egui::FontId::proportional(13.0),
                        Color32::WHITE,
                    );
                    let n = app.project.fixtures.iter().filter(|f| f.universe == i).count();
                    if n > 0 {
                        p.text(
                            egui::pos2(rect.right() - 8.0, y),
                            egui::Align2::RIGHT_TOP,
                            tf("io.fixture_count", &[("n", n.to_string())]),
                            egui::FontId::proportional(11.0),
                            theme::DIM,
                        );
                    }
                    y += 16.0;
                    if active.is_empty() {
                        p.text(
                            egui::pos2(x + 22.0, y),
                            egui::Align2::LEFT_TOP,
                            t("io.no_output"),
                            egui::FontId::monospace(11.0),
                            theme::DIM,
                        );
                        y += 16.0;
                    }
                    for o in &active {
                        p.text(
                            egui::pos2(x + 22.0, y),
                            egui::Align2::LEFT_TOP,
                            format!("OUT {o}"),
                            egui::FontId::monospace(11.0),
                            theme::GREEN,
                        );
                        y += 16.0;
                    }
                    if let Some(i) = &inp {
                        p.text(
                            egui::pos2(x + 22.0, y),
                            egui::Align2::LEFT_TOP,
                            format!("IN  {i}"),
                            egui::FontId::monospace(11.0),
                            theme::BLUE,
                        );
                    }
                    if r.clicked() {
                        app.io_ui.selected = i;
                    }
                }
                ui.add_space(8.0);
                theme::section(ui, &t("io.network"));
                for n in &app.netifs {
                    ui.label(RichText::new(n.label()).small());
                }
                if ui.small_button(t("io.refresh")).clicked() {
                    app.netifs = io::interfaces();
                }
            });
        });
    egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, ..Default::default() })).show_inside(
        ui,
        |ui| {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| editor(app, ui));
        },
    );
}

fn remove_universe(app: &mut App) {
    let i = app.io_ui.selected;
    if app.project.universes.len() <= 1 || i >= app.project.universes.len() {
        return;
    }
    if app.project.fixtures.iter().any(|f| f.universe == i) {
        app.message = Some((t("io.remove_universe"), t("io.remove_blocked")));
        return;
    }
    app.project.universes.remove(i);
    for f in app.project.fixtures.iter_mut() {
        if f.universe > i {
            f.universe -= 1;
        }
    }
    app.io_ui.selected = i.saturating_sub(1);
    app.touch();
}

fn iface_combo(ui: &mut egui::Ui, id: (&str, usize), app_ifs: &[io::NetIf], value: &mut String, allow_any: bool) {
    let label = if value.trim() == "0.0.0.0" || value.trim().is_empty() { t("io.all_interfaces") } else { value.clone() };
    egui::ComboBox::from_id_salt(id).width(250.0).selected_text(label).show_ui(ui, |ui| {
        if allow_any {
            ui.selectable_value(value, "0.0.0.0".to_string(), t("io.all_interfaces"));
        }
        for n in app_ifs {
            ui.selectable_value(value, n.ip.to_string(), n.label());
        }
    });
}

fn editor(app: &mut App, ui: &mut egui::Ui) {
    let i = app.io_ui.selected.min(app.project.universes.len().saturating_sub(1));
    app.io_ui.selected = i;
    let Some(mut u) = app.project.universes.get(i).cloned() else { return };
    let before = u.clone();
    let ifs = app.netifs.clone();
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut u.name).font(egui::TextStyle::Heading).desired_width(300.0));
        ui.label(RichText::new(tf("io.internal", &[("n", (i + 1).to_string())])).color(theme::DIM));
    });
    ui.add_space(6.0);
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("io.hnode_title")).strong());
            theme::hint(ui, &t("io.hnode_text"));
        });
        if ui.button(t("io.hnode_button")).clicked() {
            let target_uni = i as u16;
            if let Some(o) = u.outputs.iter_mut().find(|o| o.protocol == Protocol::ArtNet) {
                *o = OutputCfg::artnet_local(target_uni);
            } else {
                u.outputs.push(OutputCfg::artnet_local(target_uni));
            }
        }
    });
    ui.add_space(8.0);
    theme::section(ui, &t("io.outputs"));
    let mut remove = None;
    for (k, o) in u.outputs.iter_mut().enumerate() {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.checkbox(&mut o.enabled, RichText::new(o.protocol.label()).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✖").on_hover_text(t("common.delete")).clicked() {
                        remove = Some(k);
                    }
                });
            });
            egui::Grid::new(("out", i, k)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| match o.protocol {
                Protocol::ArtNet | Protocol::Sacn => {
                    ui.label(t("io.interface"));
                    let prev = o.interface.clone();
                    iface_combo(ui, ("oif", k), &ifs, &mut o.interface, true);
                    if prev != o.interface && o.protocol == Protocol::ArtNet {
                        if let Some(n) = ifs.iter().find(|n| n.ip.to_string() == o.interface) {
                            o.target = n.broadcast.to_string();
                        }
                    }
                    ui.end_row();
                    if o.protocol == Protocol::Sacn {
                        ui.label(t("io.multicast"));
                        ui.checkbox(&mut o.multicast, t("io.multicast_hint"));
                        ui.end_row();
                    }
                    if !(o.protocol == Protocol::Sacn && o.multicast) {
                        ui.label(t("io.target"));
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut o.target).desired_width(150.0));
                            if ui.small_button("127.0.0.1").clicked() {
                                o.target = "127.0.0.1".into();
                            }
                            if let Some(n) = ifs.iter().find(|n| n.ip.to_string() == o.interface && !n.ip.is_loopback()) {
                                if ui.small_button(t("io.broadcast")).on_hover_text(n.broadcast.to_string()).clicked() {
                                    o.target = n.broadcast.to_string();
                                }
                            }
                        });
                        ui.end_row();
                    }
                    ui.label(if o.protocol == Protocol::ArtNet { t("io.artnet_universe") } else { t("io.sacn_universe") });
                    let min = if o.protocol == Protocol::Sacn { 1 } else { 0 };
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut o.universe).range(min..=32767));
                        if o.protocol == Protocol::ArtNet {
                            ui.label(
                                RichText::new(format!(
                                    "Net {} · Sub {} · Uni {}",
                                    o.universe >> 8,
                                    (o.universe >> 4) & 15,
                                    o.universe & 15
                                ))
                                .small()
                                .color(theme::DIM),
                            );
                        }
                    });
                    ui.end_row();
                    if o.protocol == Protocol::Sacn {
                        ui.label(t("io.priority"));
                        ui.add(egui::DragValue::new(&mut o.priority).range(0..=200));
                        ui.end_row();
                    }
                    ui.label(t("io.port"));
                    ui.add(egui::DragValue::new(&mut o.port).range(1..=65535));
                    ui.end_row();
                }
                Protocol::Osc => {
                    ui.label(t("io.target"));
                    ui.add(egui::TextEdit::singleline(&mut o.target).desired_width(150.0));
                    ui.end_row();
                    ui.label(t("io.port"));
                    ui.add(egui::DragValue::new(&mut o.port).range(1..=65535));
                    ui.end_row();
                    ui.label(t("io.osc_path"));
                    ui.add(egui::TextEdit::singleline(&mut o.osc_path).desired_width(200.0)).on_hover_text(t("io.osc_path_hint"));
                    ui.end_row();
                }
                Protocol::Loopback => {
                    ui.label(t("io.loop_line"));
                    ui.add(egui::DragValue::new(&mut o.universe).range(0..=255));
                    ui.end_row();
                }
            });
        });
        ui.add_space(4.0);
    }
    if let Some(k) = remove {
        u.outputs.remove(k);
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("io.add_output")).color(theme::DIM));
        for p in Protocol::ALL {
            let key = match p {
                Protocol::ArtNet => "io.artnet_tip",
                Protocol::Sacn => "io.sacn_tip",
                Protocol::Osc => "io.osc_tip",
                Protocol::Loopback => "io.loopback_tip",
            };
            if theme::tip(ui.button(format!("+ {}", p.label())), p.label(), &t(key)).clicked() {
                u.outputs.push(OutputCfg::default_for(p, i as u16));
            }
        }
    });
    ui.add_space(10.0);
    theme::section(ui, &t("io.input"));
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut proto = u.input.as_ref().map(|x| x.protocol);
        ui.horizontal(|ui| {
            ui.label(t("io.input_type"));
            theme::hint(ui, &t("io.input_hint"));
            egui::ComboBox::from_id_salt(("inp", i))
                .selected_text(proto.map(|p| p.label().to_string()).unwrap_or_else(|| t("common.none")))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut proto, None, t("common.none"));
                    for p in Protocol::ALL {
                        ui.selectable_value(&mut proto, Some(p), p.label());
                    }
                });
        });
        if proto != u.input.as_ref().map(|x| x.protocol) {
            u.input = proto.map(|p| {
                let mut c = InputCfg::default_for(p, i as u16);
                c.enabled = true;
                c
            });
        }
        if let Some(inp) = u.input.as_mut() {
            egui::Grid::new(("inpg", i)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(t("io.enabled"));
                ui.checkbox(&mut inp.enabled, "");
                ui.end_row();
                if inp.protocol != Protocol::Loopback {
                    ui.label(t("io.interface"));
                    iface_combo(ui, ("iif", i), &ifs, &mut inp.interface, true);
                    ui.end_row();
                    ui.label(t("io.port"));
                    ui.add(egui::DragValue::new(&mut inp.port).range(1..=65535));
                    ui.end_row();
                }
                ui.label(match inp.protocol {
                    Protocol::Loopback => t("io.loop_line"),
                    Protocol::Osc => t("io.osc_universe"),
                    Protocol::Sacn => t("io.sacn_universe"),
                    Protocol::ArtNet => t("io.artnet_universe"),
                });
                ui.add(egui::DragValue::new(&mut inp.universe).range(0..=32767));
                ui.end_row();
                ui.label(t("io.passthrough"));
                ui.checkbox(&mut inp.passthrough, t("io.passthrough_hint"));
                ui.end_row();
            });
            let seen = app.engine.input.lock().ok().and_then(|s| s.seen.get(i).copied().flatten());
            match seen {
                Some(t0) if t0.elapsed().as_secs_f32() < 2.0 => {
                    ui.label(RichText::new(t("io.receiving")).color(theme::GREEN));
                }
                _ => {
                    ui.label(RichText::new(t("io.no_data")).color(theme::DIM));
                }
            }
            if inp.protocol == Protocol::ArtNet {
                ui.label(RichText::new(t("io.artnet_input_hint")).size(12.0).color(theme::YELLOW));
            }
        } else {
        }
    });
    if u != before {
        app.project.universes[i] = u;
        app.touch();
    }
}
