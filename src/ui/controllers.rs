use super::{theme, App};
use crate::i18n::t;
use egui::RichText;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading(t("settings.controllers"));
        theme::hint(ui, &t("midi.hint"));
    });
    ui.add_space(6.0);
    ui.add(egui::Label::new(RichText::new(t("midi.intro")).color(theme::TEXT())).wrap());
    ui.add_space(10.0);
    if app.st.midi_ports.is_none() {
        app.st.midi_ports = Some(crate::midi::list_inputs());
    }
    theme::section(ui, &t("midi.devices"));
    let connected = app.midi.connected();
    let mut changed = false;
    match app.st.midi_ports.clone().unwrap_or(Ok(Vec::new())) {
        Err(e) => {
            ui.label(RichText::new(format!("{}: {e}", t("midi.unavailable"))).color(theme::YELLOW));
        }
        Ok(ports) if ports.is_empty() => {
            theme::note(ui, &t("midi.none"));
        }
        Ok(ports) => {
            for name in &ports {
                let mut on = app.settings.midi_inputs.contains(name);
                ui.horizontal(|ui| {
                    if theme::switch(ui, &mut on).changed() {
                        if on {
                            app.settings.midi_inputs.push(name.clone());
                        } else {
                            app.settings.midi_inputs.retain(|n| n != name);
                        }
                        changed = true;
                    }
                    ui.label(RichText::new(name).color(theme::STRONG()));
                    if connected.contains(name) {
                        theme::dot(ui, theme::GREEN);
                        ui.label(RichText::new(t("midi.connected")).size(12.0).color(theme::GREEN));
                    } else if let Some((_, e)) = app.midi.errors.iter().find(|(n, _)| n == name) {
                        theme::dot(ui, theme::RED);
                        ui.label(RichText::new(e).size(12.0).color(theme::RED)).on_hover_text(t("midi.busy_hint"));
                    }
                });
                ui.add_space(2.0);
            }
        }
    }
    for name in app.settings.midi_inputs.clone() {
        let listed = matches!(&app.st.midi_ports, Some(Ok(p)) if p.contains(&name));
        if !listed {
            ui.horizontal(|ui| {
                theme::dot(ui, theme::n(90, 90, 96));
                ui.label(RichText::new(format!("{name}  ·  {}", t("midi.missing"))).color(theme::DIM()));
                if theme::close_x(ui, ("midi_rm", name.clone())).on_hover_text(t("common.delete")).clicked() {
                    app.settings.midi_inputs.retain(|n| *n != name);
                    changed = true;
                }
            });
        }
    }
    ui.add_space(6.0);
    if ui.button(t("midi.refresh")).clicked() {
        app.st.midi_ports = Some(crate::midi::list_inputs());
        changed = true;
    }
    ui.add_space(12.0);
    theme::section(ui, &t("midi.options"));
    if ui.checkbox(&mut app.settings.midi_feedback, t("midi.feedback")).on_hover_text(t("midi.feedback_tip")).changed() {
        changed = true;
    }
    ui.add_space(12.0);
    theme::section(ui, &t("midi.monitor"));
    let last = app.midi.last.lock().ok().and_then(|l| l.clone());
    match last {
        Some((dev, m, at)) => {
            let fresh = at.elapsed().as_secs_f32() < 1.0;
            ui.horizontal(|ui| {
                theme::dot(ui, if fresh { theme::GREEN } else { theme::n(90, 90, 96) });
                ui.label(RichText::new(m.label()).monospace().color(if fresh { theme::STRONG() } else { theme::TEXT() }));
                ui.label(RichText::new(dev).size(12.0).color(theme::DIM()));
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        None => theme::note(ui, &t("midi.monitor_empty")),
    }
    ui.add_space(12.0);
    theme::section(ui, &t("midi.how"));
    for (i, k) in ["midi.how_1", "midi.how_2", "midi.how_3", "midi.how_4"].iter().enumerate() {
        ui.horizontal_top(|ui| {
            ui.label(RichText::new(format!("{}", i + 1)).strong().color(theme::ACCENT()));
            ui.add(egui::Label::new(t(k)).wrap());
        });
        ui.add_space(2.0);
    }
    if changed {
        app.settings.save();
        app.reconnect_midi();
    }
}
