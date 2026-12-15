use super::{theme, App};
use crate::i18n::{t, tf};
use crate::io::{self, NetIf};
use crate::model::*;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Default)]
pub struct State {
    selected: usize,
    details: bool,
    midi_in: Option<Vec<String>>,
    midi_out: Option<Vec<String>>,
}

fn midi_lists(app: &mut App) -> (Vec<String>, Vec<String>) {
    if app.io_ui.midi_in.is_none() {
        app.io_ui.midi_in = Some(crate::midi::list_inputs().unwrap_or_default());
        app.io_ui.midi_out = Some(crate::midi::list_outputs().unwrap_or_default());
    }
    (app.io_ui.midi_in.clone().unwrap_or_default(), app.io_ui.midi_out.clone().unwrap_or_default())
}

fn midi_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, ports: &[String], value: &mut String) {
    let text = if value.is_empty() {
        t("io.midi_pick")
    } else if ports.contains(value) {
        value.clone()
    } else {
        format!("{}  ({})", value, t("io.midi_missing"))
    };
    egui::ComboBox::from_id_salt(id).width(260.0).selected_text(text).show_ui(ui, |ui| {
        if ports.is_empty() {
            ui.label(RichText::new(t("io.midi_none")).color(theme::DIM()));
        }
        for p in ports {
            ui.selectable_value(value, p.clone(), p);
        }
    });
}

fn midi_channel(ui: &mut egui::Ui, v: &mut u16) {
    *v = (*v).min(15);
    ui.add(
        egui::DragValue::new(v)
            .range(0..=15)
            .custom_formatter(|n, _| format!("{}", n as u16 + 1))
            .custom_parser(|s| s.trim().parse::<f64>().ok().map(|n| n - 1.0)),
    );
}

const LABEL_W: f32 = 150.0;

fn is_broadcast(target: &str, ifs: &[NetIf]) -> bool {
    let t = target.trim();
    t == "255.255.255.255" || ifs.iter().any(|n| !n.ip.is_loopback() && n.is_broadcast_of(t))
}

fn adapter_name(value: &str, ifs: &[NetIf], show: bool) -> String {
    let v = value.trim();
    if v.is_empty() || v == "0.0.0.0" {
        return t("io.all_interfaces");
    }
    if v == "127.0.0.1" {
        return t("io.this_pc_only");
    }
    match ifs.iter().find(|n| n.ip.to_string() == v) {
        Some(n) if show => format!("{}  ({})", n.name, n.ip),
        Some(n) => n.name.clone(),
        None if show => format!("{}  ({})", t("io.adapter_missing"), v),
        None => t("io.adapter_missing"),
    }
}

pub fn output_text(o: &OutputCfg, ifs: &[NetIf]) -> String {
    match o.protocol {
        Protocol::ArtNet => {
            let to = if o.target.trim() == "127.0.0.1" {
                t("io.to_this_pc")
            } else if is_broadcast(&o.target, ifs) {
                t("io.to_broadcast")
            } else {
                t("io.to_device")
            };
            format!("Art-Net {} · {to}", o.universe)
        }
        Protocol::Sacn => {
            let to = if o.multicast {
                t("io.to_multicast")
            } else if o.target.trim() == "127.0.0.1" {
                t("io.to_this_pc")
            } else {
                t("io.to_device")
            };
            format!("sACN {} · {to}", o.universe)
        }
        Protocol::Osc => format!("OSC · {} {}", t("io.port"), o.port),
        Protocol::Loopback => format!("{} {}", t("io.loop_line"), o.universe),
        Protocol::Midi => midi_text(&o.midi_device, o.universe),
    }
}

fn midi_text(device: &str, ch: u16) -> String {
    let d = if device.is_empty() { t("io.midi_pick") } else { device.to_string() };
    format!("MIDI · {d} · {} {}", t("io.midi_ch_short"), ch.min(15) + 1)
}

fn input_text(i: &InputCfg) -> String {
    match i.protocol {
        Protocol::Loopback => format!("{} {}", t("io.loop_line"), i.universe),
        Protocol::Midi => midi_text(&i.midi_device, i.universe),
        Protocol::Osc => format!("OSC · {} {}", t("io.port"), i.port),
        p => format!("{} {}", p.label(), i.universe),
    }
}

fn fit(p: &egui::Painter, text: &str, font: FontId, width: f32) -> String {
    if p.layout_no_wrap(text.to_string(), font.clone(), theme::STRONG()).size().x <= width {
        return text.to_string();
    }
    let mut s = text.to_string();
    while !s.is_empty() {
        s.pop();
        let c = format!("{s}…");
        if p.layout_no_wrap(c.clone(), font.clone(), theme::STRONG()).size().x <= width {
            return c;
        }
    }
    String::new()
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    egui::SidePanel::left("uni_list")
        .resizable(true)
        .default_width(300.0)
        .width_range(240.0..=460.0)
        .frame(egui::Frame::new().fill(theme::PANEL()).inner_margin(egui::Margin { left: 0, right: 6, top: 2, bottom: 2 }))
        .show_inside(ui, |ui| list(app, ui));
    egui::CentralPanel::default()
        .frame(egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 6, ..Default::default() }))
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                if app.io_ui.details {
                    ui.set_max_width(820.0);
                    editor(app, ui)
                } else {
                    ui.set_max_width(1100.0);
                    overview(app, ui)
                }
            });
        });
}

fn list(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("io.universes")).size(14.0).strong().color(theme::STRONG()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::tip(ui.button(t("io.remove_universe")), &t("io.remove_universe"), &t("io.remove_hint")).clicked() {
                remove_universe(app);
            }
            if theme::tip(ui.button(t("io.add_universe")), &t("io.add_universe"), &t("io.add_universe_tip")).clicked() {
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
                app.io_ui.details = true;
                app.touch();
            }
        });
    });
    ui.add_space(6.0);
    let ifs = app.netifs.clone();
    {
        let sel = !app.io_ui.details;
        let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(
            rect,
            CornerRadius::ZERO,
            if sel {
                theme::CARD_HI()
            } else if r.hovered() {
                theme::CARD()
            } else {
                theme::PANEL()
            },
        );
        if sel {
            p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())), CornerRadius::ZERO, theme::ACCENT());
        }
        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, theme::LINE()));
        let g = Rect::from_center_size(Pos2::new(rect.left() + 24.0, rect.center().y), Vec2::splat(12.0));
        for k in 0..4 {
            let cell = Rect::from_min_size(g.min + Vec2::new((k % 2) as f32 * 7.0, (k / 2) as f32 * 7.0), Vec2::splat(5.0));
            p.rect_filled(cell, CornerRadius::ZERO, if sel { theme::ACCENT() } else { theme::DIM() });
        }
        p.text(
            Pos2::new(rect.left() + 40.0, rect.center().y),
            Align2::LEFT_CENTER,
            t("io.overview"),
            FontId::proportional(13.5),
            theme::STRONG(),
        );
        if r.clicked() {
            app.io_ui.details = false;
            app.io_ui.midi_in = None;
        }
    }
    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, u) in app.project.universes.iter().enumerate() {
            let sel = app.io_ui.details && app.io_ui.selected == i;
            let outs: Vec<String> = u.outputs.iter().filter(|o| o.enabled).map(|o| output_text(o, &ifs)).collect();
            let inp = u.input.as_ref().filter(|x| x.enabled).map(input_text);
            let lines = outs.len().max(1) + inp.is_some() as usize;
            let h = 30.0 + lines as f32 * 17.0;
            let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
            let p = ui.painter();
            p.rect_filled(
                rect,
                CornerRadius::ZERO,
                if sel {
                    theme::CARD_HI()
                } else if r.hovered() {
                    theme::CARD()
                } else {
                    theme::PANEL()
                },
            );
            if sel {
                p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())), CornerRadius::ZERO, theme::ACCENT());
            }
            p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, theme::LINE()));
            let x = rect.left() + 14.0;
            let w = rect.width() - 24.0;
            let mut y = rect.top() + 8.0;
            p.text(Pos2::new(x, y), Align2::LEFT_TOP, (i + 1).to_string(), FontId::monospace(12.0), theme::DIM());
            let n = app.project.fixtures.iter().filter(|f| f.universe == i).count();
            let count = if n > 0 { tf("io.fixture_count", &[("n", n.to_string())]) } else { String::new() };
            let cw = p.layout_no_wrap(count.clone(), FontId::proportional(11.0), theme::DIM()).size().x;
            p.text(rect.right_top() + Vec2::new(-10.0, 9.0), Align2::RIGHT_TOP, count, FontId::proportional(11.0), theme::DIM());
            let name = fit(p, &u.name, FontId::proportional(13.5), w - 26.0 - cw - 8.0);
            p.text(Pos2::new(x + 22.0, y - 1.0), Align2::LEFT_TOP, name, FontId::proportional(13.5), theme::STRONG());
            y += 22.0;
            let row = |text: &str, col: Color32, y: f32| {
                p.circle_filled(Pos2::new(x + 26.0, y + 7.0), 3.0, col);
                let s = fit(p, text, FontId::proportional(11.5), w - 36.0);
                p.text(Pos2::new(x + 36.0, y), Align2::LEFT_TOP, s, FontId::proportional(11.5), theme::TEXT().gamma_multiply(0.85));
            };
            if outs.is_empty() {
                p.circle_filled(Pos2::new(x + 26.0, y + 7.0), 3.0, theme::n(70, 70, 76));
                p.text(Pos2::new(x + 36.0, y), Align2::LEFT_TOP, t("io.no_output"), FontId::proportional(11.5), theme::DIM());
                y += 17.0;
            }
            for o in &outs {
                row(o, theme::GREEN, y);
                y += 17.0;
            }
            if let Some(s) = &inp {
                row(&format!("{}  {s}", t("io.in")), theme::BLUE, y);
            }
            if r.clicked() {
                app.io_ui.selected = i;
                app.io_ui.details = true;
            }
        }
    });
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

fn label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(Vec2::new(LABEL_W, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(LABEL_W);
        ui.label(RichText::new(text).color(theme::DIM()));
    });
}

fn row(ui: &mut egui::Ui, text: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        label(ui, text);
        add(ui);
    });
    ui.add_space(2.0);
}

fn adapter_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, ifs: &[NetIf], value: &mut String, allow_any: bool, show: bool) {
    egui::ComboBox::from_id_salt(id).width(260.0).selected_text(adapter_name(value, ifs, show)).show_ui(ui, |ui| {
        if allow_any {
            ui.selectable_value(value, "0.0.0.0".to_string(), t("io.all_interfaces"));
        }
        for n in ifs {
            let text = if n.ip.is_loopback() {
                t("io.this_pc_only")
            } else if show {
                format!("{}  ({})", n.name, n.ip)
            } else {
                n.name.clone()
            };
            ui.selectable_value(value, n.ip.to_string(), text);
        }
    });
}

#[derive(PartialEq, Clone, Copy)]
enum Dest {
    ThisPc,
    Broadcast,
    Device,
}

fn dest_row(ui: &mut egui::Ui, id: impl std::hash::Hash + Copy, o: &mut OutputCfg, ifs: &[NetIf]) {
    let adapter = ifs.iter().find(|n| n.ip.to_string() == o.interface.trim() && !n.ip.is_loopback());
    let cur = if o.target.trim() == "127.0.0.1" {
        Dest::ThisPc
    } else if is_broadcast(&o.target, ifs) {
        Dest::Broadcast
    } else {
        Dest::Device
    };
    let mut d = cur;
    row(ui, &t("io.send_to"), |ui| {
        let name = |d: Dest| match d {
            Dest::ThisPc => t("io.dest_this_pc"),
            Dest::Broadcast => t("io.dest_broadcast"),
            Dest::Device => t("io.dest_device"),
        };
        egui::ComboBox::from_id_salt(("dest", id)).width(260.0).selected_text(name(d)).show_ui(ui, |ui| {
            ui.selectable_value(&mut d, Dest::ThisPc, name(Dest::ThisPc));
            ui.selectable_value(&mut d, Dest::Broadcast, name(Dest::Broadcast));
            ui.selectable_value(&mut d, Dest::Device, name(Dest::Device));
        });
        theme::hint(ui, &t("io.send_to_hint"));
    });
    if d != cur {
        match d {
            Dest::ThisPc => {
                o.target = "127.0.0.1".into();
                o.interface = "127.0.0.1".into();
            }
            Dest::Broadcast => {
                let n = adapter.or_else(|| ifs.iter().find(|n| !n.ip.is_loopback()));
                match n {
                    Some(n) => {
                        o.interface = n.ip.to_string();
                        o.target = n.broadcast.to_string();
                    }
                    None => o.target = "255.255.255.255".into(),
                }
            }
            Dest::Device => {
                o.target.clear();
                if o.interface.trim() == "127.0.0.1" {
                    o.interface = "0.0.0.0".into();
                }
            }
        }
    }
    if d == Dest::Device {
        row(ui, &t("io.device_ip"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut o.target).hint_text("192.168.1.50").desired_width(160.0));
            theme::hint(ui, &t("io.device_ip_hint"));
        });
    }
}

fn editor(app: &mut App, ui: &mut egui::Ui) {
    let i = app.io_ui.selected.min(app.project.universes.len().saturating_sub(1));
    app.io_ui.selected = i;
    let Some(mut u) = app.project.universes.get(i).cloned() else { return };
    let before = u.clone();
    let ifs = app.netifs.clone();
    let show = app.settings.show_addresses;
    let (midi_in, midi_out) = midi_lists(app);
    let controllers = app.settings.midi_inputs.clone();
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut u.name).font(egui::TextStyle::Heading).desired_width(280.0));
        ui.label(RichText::new(tf("io.internal", &[("n", (i + 1).to_string())])).color(theme::DIM()));
    });
    ui.add_space(10.0);
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(t("io.hnode_title")).strong().color(theme::STRONG()));
        ui.add(egui::Label::new(RichText::new(t("io.hnode_text")).size(12.0).color(theme::DIM())).wrap());
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button(t("io.hnode_button")).clicked() {
                let target_uni = i as u16;
                if let Some(o) = u.outputs.iter_mut().find(|o| o.protocol == Protocol::ArtNet) {
                    *o = OutputCfg::artnet_local(target_uni);
                } else {
                    u.outputs.push(OutputCfg::artnet_local(target_uni));
                }
            }
        });
    });
    ui.add_space(8.0);
    theme::section(ui, &t("io.outputs"));
    ui.add_space(2.0);
    let mut remove = None;
    for (k, o) in u.outputs.iter_mut().enumerate() {
        egui::Frame::new()
            .fill(theme::CARD())
            .stroke(Stroke::new(1.0_f32, if o.enabled { theme::LINE().lerp_to_gamma(theme::GREEN, 0.25) } else { theme::LINE() }))
            .corner_radius(theme::R)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::switch(ui, &mut o.enabled).on_hover_text(t("io.switch_tip"));
                    ui.label(RichText::new(o.protocol.label()).strong().size(14.0).color(theme::STRONG()));
                    ui.label(RichText::new(if o.enabled { output_text(o, &ifs) } else { t("io.off") }).size(12.0).color(theme::DIM()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::close_x(ui, ("orm", i, k)).on_hover_text(t("io.remove_output")).clicked() {
                            remove = Some(k);
                        }
                    });
                });
                ui.add_space(8.0);
                match o.protocol {
                    Protocol::ArtNet | Protocol::Sacn => {
                        if o.protocol == Protocol::Sacn {
                            row(ui, &t("io.multicast"), |ui| {
                                ui.checkbox(&mut o.multicast, t("io.multicast_hint"));
                            });
                        }
                        if !(o.protocol == Protocol::Sacn && o.multicast) {
                            dest_row(ui, (i, k), o, &ifs);
                        }
                        if o.target.trim() != "127.0.0.1" || o.protocol == Protocol::Sacn {
                            row(ui, &t("io.interface"), |ui| {
                                adapter_combo(ui, ("oif", i, k), &ifs, &mut o.interface, true, show);
                                theme::hint(ui, &t("io.interface_hint"));
                            });
                        }
                        let ul = if o.protocol == Protocol::ArtNet { t("io.artnet_universe") } else { t("io.sacn_universe") };
                        row(ui, &ul, |ui| {
                            let min = if o.protocol == Protocol::Sacn { 1 } else { 0 };
                            ui.add(egui::DragValue::new(&mut o.universe).range(min..=32767));
                            if o.protocol == Protocol::ArtNet {
                                ui.label(
                                    RichText::new(format!(
                                        "Net {} · Sub {} · Uni {}",
                                        o.universe >> 8,
                                        (o.universe >> 4) & 15,
                                        o.universe & 15
                                    ))
                                    .size(11.5)
                                    .color(theme::DIM()),
                                );
                            }
                            theme::hint(
                                ui,
                                &t(if o.protocol == Protocol::ArtNet { "io.artnet_universe_hint" } else { "io.sacn_universe_hint" }),
                            );
                        });
                        if o.protocol == Protocol::Sacn {
                            row(ui, &t("io.priority"), |ui| {
                                ui.add(egui::DragValue::new(&mut o.priority).range(0..=200));
                                theme::hint(ui, &t("io.priority_hint"));
                            });
                        }
                        row(ui, &t("io.port"), |ui| {
                            ui.add(egui::DragValue::new(&mut o.port).range(1..=65535));
                            theme::hint(ui, &t("io.port_hint"));
                        });
                    }
                    Protocol::Osc => {
                        row(ui, &t("io.device_ip"), |ui| {
                            ui.add(egui::TextEdit::singleline(&mut o.target).desired_width(160.0));
                            if ui.small_button(t("io.this_pc")).clicked() {
                                o.target = "127.0.0.1".into();
                            }
                        });
                        row(ui, &t("io.port"), |ui| {
                            ui.add(egui::DragValue::new(&mut o.port).range(1..=65535));
                        });
                        row(ui, &t("io.osc_path"), |ui| {
                            ui.add(egui::TextEdit::singleline(&mut o.osc_path).desired_width(200.0));
                            theme::hint(ui, &t("io.osc_path_hint"));
                        });
                    }
                    Protocol::Loopback => {
                        row(ui, &t("io.loop_line"), |ui| {
                            ui.add(egui::DragValue::new(&mut o.universe).range(0..=255));
                            theme::hint(ui, &t("io.loopback_tip"));
                        });
                    }
                    Protocol::Midi => {
                        row(ui, &t("io.midi_device"), |ui| {
                            midi_combo(ui, ("omidi", i, k), &midi_out, &mut o.midi_device);
                        });
                        if o.midi_device.is_empty() {
                            ui.label(RichText::new(t("io.midi_not_set")).size(12.0).color(theme::YELLOW));
                        }
                        row(ui, &t("io.midi_channel"), |ui| {
                            midi_channel(ui, &mut o.universe);
                            theme::hint(ui, &t("io.midi_map_hint"));
                        });
                        ui.label(RichText::new(t("io.midi_out_text")).size(12.0).color(theme::DIM()));
                    }
                }
            });
        ui.add_space(6.0);
    }
    if let Some(k) = remove {
        u.outputs.remove(k);
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("io.add_output")).color(theme::DIM()));
        for p in Protocol::ALL {
            let key = match p {
                Protocol::ArtNet => "io.artnet_tip",
                Protocol::Sacn => "io.sacn_tip",
                Protocol::Osc => "io.osc_tip",
                Protocol::Loopback => "io.loopback_tip",
                Protocol::Midi => "io.midi_tip",
            };
            if theme::tip(ui.button(format!("+ {}", p.label())), p.label(), &t(key)).clicked() {
                let mut o = OutputCfg::default_for(p, i as u16);
                if p == Protocol::Midi {
                    o.midi_device = midi_out.first().cloned().unwrap_or_default();
                }
                u.outputs.push(o);
            }
        }
    });
    ui.add_space(14.0);
    theme::section(ui, &t("io.input"));
    ui.add_space(2.0);
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut proto = u.input.as_ref().map(|x| x.protocol);
        row(ui, &t("io.input_type"), |ui| {
            egui::ComboBox::from_id_salt(("inp", i))
                .width(260.0)
                .selected_text(proto.map(|p| p.label().to_string()).unwrap_or_else(|| t("io.no_input")))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut proto, None, t("io.no_input"));
                    for p in Protocol::ALL {
                        ui.selectable_value(&mut proto, Some(p), p.label());
                    }
                });
            theme::hint(ui, &t("io.input_hint"));
        });
        if proto != u.input.as_ref().map(|x| x.protocol) {
            u.input = proto.map(|p| {
                let mut c = InputCfg::default_for(p, i as u16);
                c.enabled = true;
                c
            });
        }
        if let Some(inp) = u.input.as_mut() {
            row(ui, &t("io.enabled"), |ui| {
                theme::switch(ui, &mut inp.enabled);
            });
            if inp.protocol == Protocol::Midi {
                row(ui, &t("io.midi_device"), |ui| {
                    midi_combo(ui, ("imidi", i), &midi_in, &mut inp.midi_device);
                });
                if controllers.contains(&inp.midi_device) {
                    ui.label(RichText::new(t("io.midi_also_controller")).size(12.0).color(theme::YELLOW));
                }
            } else if inp.protocol != Protocol::Loopback {
                row(ui, &t("io.interface"), |ui| {
                    adapter_combo(ui, ("iif", i), &ifs, &mut inp.interface, true, show);
                });
                row(ui, &t("io.port"), |ui| {
                    ui.add(egui::DragValue::new(&mut inp.port).range(1..=65535));
                });
            }
            let ul = match inp.protocol {
                Protocol::Loopback => t("io.loop_line"),
                Protocol::Osc => t("io.osc_universe"),
                Protocol::Sacn => t("io.sacn_universe"),
                Protocol::ArtNet => t("io.artnet_universe"),
                Protocol::Midi => t("io.midi_channel"),
            };
            row(ui, &ul, |ui| {
                if inp.protocol == Protocol::Midi {
                    midi_channel(ui, &mut inp.universe);
                    theme::hint(ui, &t("io.midi_map_hint"));
                } else {
                    ui.add(egui::DragValue::new(&mut inp.universe).range(0..=32767));
                }
            });
            row(ui, &t("io.passthrough"), |ui| {
                ui.checkbox(&mut inp.passthrough, t("io.passthrough_hint"));
            });
            let seen = app.engine.input.lock().ok().and_then(|s| s.seen.get(i).copied().flatten());
            row(ui, &t("io.status"), |ui| match seen {
                Some(t0) if t0.elapsed().as_secs_f32() < 2.0 => {
                    theme::dot(ui, theme::GREEN);
                    ui.label(RichText::new(t("io.receiving")).color(theme::GREEN));
                }
                _ => {
                    theme::dot(ui, theme::n(80, 80, 86));
                    ui.label(RichText::new(t("io.no_data")).color(theme::DIM()));
                }
            });
            if inp.protocol == Protocol::ArtNet {
                ui.add_space(4.0);
                ui.label(RichText::new(t("io.artnet_input_hint")).size(12.0).color(theme::YELLOW));
            }
        }
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if ui.small_button(t("io.refresh")).on_hover_text(t("io.refresh_tip")).clicked() {
            app.netifs = io::interfaces();
            app.io_ui.midi_in = None;
        }
        let mut s = app.settings.show_addresses;
        if ui.checkbox(&mut s, t("io.show_addresses")).on_hover_text(t("io.show_addresses_tip")).changed() {
            app.settings.show_addresses = s;
            app.settings.save();
        }
    });
    if u != before {
        app.project.universes[i] = u;
        app.touch();
    }
}

fn uses_adapter(value: &str, ip: &str) -> bool {
    let v = value.trim();
    v == ip || ((v.is_empty() || v == "0.0.0.0") && ip != "127.0.0.1")
}

fn panel(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0_f32, theme::LINE()))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong().color(theme::STRONG()));
            ui.add_space(6.0);
            add(ui);
        });
}

fn small(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).size(12.0).color(theme::DIM()));
}

fn overview(app: &mut App, ui: &mut egui::Ui) {
    let ifs = app.netifs.clone();
    let show = app.settings.show_addresses;
    let (midi_in, midi_out) = midi_lists(app);
    let (out, seen_in): (Vec<Vec<u8>>, Vec<bool>) = {
        let o = app.engine.with(|e| e.output.iter().map(|u| u.to_vec()).collect());
        let s = app
            .engine
            .input
            .lock()
            .map(|s| s.seen.iter().map(|x| x.map(|t0| t0.elapsed().as_secs_f32() < 2.0).unwrap_or(false)).collect())
            .unwrap_or_default();
        (o, s)
    };
    ui.add_space(2.0);
    ui.label(RichText::new(t("io.overview")).size(18.0).strong().color(theme::STRONG()));
    small(ui, t("io.overview_text"));
    ui.add_space(10.0);
    let mut open = None;
    let cols = [40.0, 190.0, 80.0, 300.0, 230.0, 120.0];
    let heads = ["#", "io.col_universe", "io.col_fixtures", "io.col_out", "io.col_in", "io.col_activity"];
    let width: f32 = cols.iter().sum::<f32>();
    let (hr, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(hr, CornerRadius::ZERO, theme::n(40, 40, 46));
    let mut x = hr.left();
    for (w, h) in cols.iter().zip(heads) {
        let text = if h == "#" { h.to_string() } else { t(h) };
        p.text(Pos2::new(x + 8.0, hr.center().y), Align2::LEFT_CENTER, text.to_uppercase(), FontId::proportional(10.5), theme::DIM());
        x += w;
    }
    for (i, u) in app.project.universes.iter().enumerate() {
        let outs: Vec<String> = u.outputs.iter().filter(|o| o.enabled).map(|o| output_text(o, &ifs)).collect();
        let inp = u.input.as_ref().filter(|x| x.enabled).map(input_text);
        let lines = outs.len().max(1);
        let h = 10.0 + lines as f32 * 18.0;
        let (rect, r) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
        let p = ui.painter();
        p.rect_filled(
            rect,
            CornerRadius::ZERO,
            if r.hovered() {
                theme::CARD_HI()
            } else if i % 2 == 0 {
                theme::CARD()
            } else {
                theme::PANEL()
            },
        );
        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, theme::LINE()));
        let y = rect.top() + 6.0;
        let mut x = rect.left();
        let f = FontId::proportional(12.5);
        p.text(Pos2::new(x + 8.0, y), Align2::LEFT_TOP, (i + 1).to_string(), FontId::monospace(12.0), theme::DIM());
        x += cols[0];
        p.text(Pos2::new(x + 8.0, y), Align2::LEFT_TOP, fit(p, &u.name, f.clone(), cols[1] - 14.0), f.clone(), theme::STRONG());
        x += cols[1];
        let n = app.project.fixtures.iter().filter(|f| f.universe == i).count();
        p.text(Pos2::new(x + 8.0, y), Align2::LEFT_TOP, n.to_string(), f.clone(), theme::TEXT());
        x += cols[2];
        if outs.is_empty() {
            p.text(Pos2::new(x + 8.0, y), Align2::LEFT_TOP, t("io.no_output"), f.clone(), theme::YELLOW);
        }
        for (k, o) in outs.iter().enumerate() {
            let yy = y + k as f32 * 18.0;
            p.circle_filled(Pos2::new(x + 12.0, yy + 7.0), 3.0, theme::GREEN);
            p.text(Pos2::new(x + 22.0, yy), Align2::LEFT_TOP, fit(p, o, f.clone(), cols[3] - 30.0), f.clone(), theme::TEXT());
        }
        x += cols[3];
        match &inp {
            Some(s) => {
                let live = seen_in.get(i).copied().unwrap_or(false);
                p.circle_filled(Pos2::new(x + 12.0, y + 7.0), 3.0, if live { theme::BLUE } else { theme::n(80, 80, 86) });
                p.text(Pos2::new(x + 22.0, y), Align2::LEFT_TOP, fit(p, s, f.clone(), cols[4] - 30.0), f.clone(), theme::TEXT());
            }
            None => {
                p.text(Pos2::new(x + 8.0, y), Align2::LEFT_TOP, "–", f.clone(), theme::DIM());
            }
        }
        x += cols[4];
        let used = out.get(i).map(|d| d.iter().filter(|v| **v > 0).count()).unwrap_or(0);
        let bar = Rect::from_min_size(Pos2::new(x + 8.0, y + 3.0), Vec2::new(cols[5] - 50.0, 8.0));
        p.rect_filled(bar, CornerRadius::ZERO, theme::n(14, 14, 16));
        let fill = (used as f32 / 512.0).clamp(0.0, 1.0);
        if used > 0 {
            p.rect_filled(
                Rect::from_min_size(bar.min, Vec2::new((bar.width() * fill).max(2.0), bar.height())),
                CornerRadius::ZERO,
                theme::ACCENT(),
            );
        }
        p.text(Pos2::new(bar.right() + 6.0, bar.center().y), Align2::LEFT_CENTER, used.to_string(), FontId::monospace(10.5), theme::DIM());
        if r.on_hover_text(t("io.open_universe")).clicked() {
            open = Some(i);
        }
    }
    if let Some(i) = open {
        app.io_ui.selected = i;
        app.io_ui.details = true;
    }
    ui.add_space(6.0);
    small(ui, t("io.activity_hint"));
    ui.add_space(14.0);
    ui.label(RichText::new(t("io.connections")).size(15.0).strong().color(theme::STRONG()));
    ui.add_space(6.0);
    let unis = app.project.universes.clone();
    ui.columns(2, |c| {
        panel(&mut c[0], &t("io.net_adapters"), |ui| {
            for n in &ifs {
                let ip = n.ip.to_string();
                let mut used = Vec::new();
                for (i, u) in unis.iter().enumerate() {
                    if u.outputs
                        .iter()
                        .any(|o| o.enabled && matches!(o.protocol, Protocol::ArtNet | Protocol::Sacn) && uses_adapter(&o.interface, &ip))
                    {
                        used.push(format!("{} {}", t("io.out_short"), i + 1));
                    }
                    if u.input.as_ref().is_some_and(|x| {
                        x.enabled
                            && matches!(x.protocol, Protocol::ArtNet | Protocol::Sacn | Protocol::Osc)
                            && uses_adapter(&x.interface, &ip)
                    }) {
                        used.push(format!("{} {}", t("io.in_short"), i + 1));
                    }
                }
                ui.horizontal(|ui| {
                    theme::dot(ui, if used.is_empty() { theme::n(80, 80, 86) } else { theme::GREEN });
                    let name = if n.ip.is_loopback() { t("io.this_pc_only") } else { n.name.clone() };
                    ui.label(RichText::new(name).color(theme::TEXT()));
                    if show {
                        ui.label(RichText::new(&ip).monospace().size(11.0).color(theme::DIM()));
                    }
                });
                if !used.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        small(ui, format!("{}: {}", t("io.used_by"), used.join(", ")));
                    });
                }
            }
            ui.add_space(4.0);
            small(ui, t("io.adapters_hint"));
        });
        c[0].add_space(8.0);
        panel(&mut c[0], &t("io.loop_lines"), |ui| {
            let mut lines: Vec<u16> = unis
                .iter()
                .flat_map(|u| u.outputs.iter().filter(|o| o.enabled && o.protocol == Protocol::Loopback).map(|o| o.universe))
                .chain(
                    unis.iter()
                        .filter_map(|u| u.input.as_ref().filter(|x| x.enabled && x.protocol == Protocol::Loopback).map(|x| x.universe)),
                )
                .collect();
            lines.sort();
            lines.dedup();
            if lines.is_empty() {
                small(ui, t("io.loop_none"));
            }
            for l in lines {
                let w: Vec<String> = unis
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| u.outputs.iter().any(|o| o.enabled && o.protocol == Protocol::Loopback && o.universe == l))
                    .map(|(i, _)| (i + 1).to_string())
                    .collect();
                let r: Vec<String> = unis
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| u.input.as_ref().is_some_and(|x| x.enabled && x.protocol == Protocol::Loopback && x.universe == l))
                    .map(|(i, _)| (i + 1).to_string())
                    .collect();
                let none = "–".to_string();
                ui.label(
                    RichText::new(tf(
                        "io.loop_line_use",
                        &[
                            ("l", l.to_string()),
                            ("w", if w.is_empty() { none.clone() } else { w.join(", ") }),
                            ("r", if r.is_empty() { none } else { r.join(", ") }),
                        ],
                    ))
                    .color(theme::TEXT()),
                );
            }
        });
        panel(&mut c[1], &t("io.midi_devices"), |ui| {
            let ctrl = &app.settings.midi_inputs;
            let role = |name: &str, input: bool| -> Vec<String> {
                let mut v = Vec::new();
                if input && ctrl.iter().any(|c| c == name) {
                    v.push(t("io.role_controller"));
                }
                for (i, u) in unis.iter().enumerate() {
                    if input && u.input.as_ref().is_some_and(|x| x.enabled && x.protocol == Protocol::Midi && x.midi_device == name) {
                        v.push(format!("{} {}", t("io.in_short"), i + 1));
                    }
                    if !input && u.outputs.iter().any(|o| o.enabled && o.protocol == Protocol::Midi && o.midi_device == name) {
                        v.push(format!("{} {}", t("io.out_short"), i + 1));
                    }
                }
                v
            };
            if midi_in.is_empty() && midi_out.is_empty() {
                small(ui, t("io.midi_none"));
            }
            for (list, input, head) in [(&midi_in, true, "io.midi_inputs"), (&midi_out, false, "io.midi_outputs")] {
                if list.is_empty() {
                    continue;
                }
                ui.label(RichText::new(t(head)).size(11.0).color(theme::DIM()));
                for n in list.iter() {
                    let r = role(n, input);
                    ui.horizontal(|ui| {
                        theme::dot(
                            ui,
                            if r.is_empty() {
                                theme::n(80, 80, 86)
                            } else if input {
                                theme::BLUE
                            } else {
                                theme::GREEN
                            },
                        );
                        ui.label(RichText::new(n).color(theme::TEXT()));
                        if !r.is_empty() {
                            small(ui, format!("· {}", r.join(", ")));
                        }
                    });
                }
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                if ui.small_button(t("io.refresh_devices")).clicked() {
                    app.io_ui.midi_in = None;
                    app.netifs = io::interfaces();
                }
            });
        });
        c[1].add_space(8.0);
        panel(&mut c[1], &t("io.controller_ready"), |ui| {
            let n = app.midi.connected().len();
            let feedback = app.midi.has_feedback();
            ui.horizontal(|ui| {
                theme::dot(ui, if n > 0 { theme::GREEN } else { theme::n(80, 80, 86) });
                ui.label(RichText::new(tf("io.ctrl_midi", &[("n", n.to_string())])).color(theme::TEXT()));
                if feedback {
                    small(ui, t("io.ctrl_feedback"));
                }
            });
            let osc = app.settings.osc_control;
            ui.horizontal(|ui| {
                theme::dot(ui, if osc { theme::GREEN } else { theme::n(80, 80, 86) });
                let text =
                    if osc { tf("io.ctrl_osc_on", &[("p", app.settings.osc_control_port.to_string())]) } else { t("io.ctrl_osc_off") };
                ui.label(RichText::new(text).color(theme::TEXT()));
            });
            let consoles = unis.iter().filter(|u| u.input.as_ref().is_some_and(|x| x.enabled)).count();
            ui.horizontal(|ui| {
                theme::dot(ui, if consoles > 0 { theme::GREEN } else { theme::n(80, 80, 86) });
                ui.label(RichText::new(tf("io.ctrl_inputs", &[("n", consoles.to_string())])).color(theme::TEXT()));
            });
            ui.add_space(6.0);
            small(ui, t("io.controller_text"));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button(t("io.open_controllers")).clicked() {
                    app.st.page = super::settings_tab::Page::Controllers;
                    app.overlay = Some(super::Overlay::Settings);
                }
            });
        });
    });
}
