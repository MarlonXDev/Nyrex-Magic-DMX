use super::{theme, App};
use crate::i18n::{t, tf};
use crate::unity::{self, File, Plan};
use egui::RichText;

#[derive(Default)]
pub struct State {
    file: Option<(File, Plan)>,
    error: Option<String>,
    done: Option<Plan>,
    no_model: bool,
    saved: bool,
}

fn step(ui: &mut egui::Ui, n: u8, title: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(20.0), egui::Sense::hover());
        ui.painter().rect_filled(r, theme::R, theme::ACCENT_DIM());
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, n.to_string(), egui::FontId::proportional(12.0), theme::STRONG());
        ui.label(RichText::new(title).size(14.0).strong().color(theme::STRONG()));
    });
    ui.add_space(2.0);
}

fn text(ui: &mut egui::Ui, s: String) {
    ui.add(egui::Label::new(RichText::new(s).color(theme::DIM())).wrap());
    ui.add_space(4.0);
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 12)).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            text(ui, t("uni.intro"));
            step(ui, 1, &t("uni.step1"));
            text(ui, t("uni.step1_text"));
            ui.horizontal(|ui| {
                if ui.button(t("uni.save_script")).clicked() {
                    if let Some(p) = rfd::FileDialog::new().set_file_name(unity::SCRIPT_NAME).add_filter("C#", &["cs"]).save_file() {
                        match std::fs::write(&p, unity::SCRIPT) {
                            Ok(()) => app.unity_ui.saved = true,
                            Err(e) => app.unity_ui.error = Some(e.to_string()),
                        }
                    }
                }
                if app.unity_ui.saved {
                    ui.label(RichText::new(t("uni.saved")).color(theme::GREEN));
                }
            });
            step(ui, 2, &t("uni.step2"));
            text(ui, t("uni.step2_text"));
            step(ui, 3, &t("uni.step3"));
            text(ui, t("uni.step3_text"));
            if ui.add(theme::primary(t("uni.pick"))).clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Magic DMX", &[unity::FILE_EXT]).pick_file() {
                    app.unity_ui.done = None;
                    app.unity_ui.error = None;
                    match unity::load(&p) {
                        Ok(f) => {
                            let plan = unity::apply(&mut app.project.clone(), &f, false);
                            app.unity_ui.file = Some((f, plan));
                        }
                        Err(e) => app.unity_ui.error = Some(e),
                    }
                }
            }
            if let Some(e) = &app.unity_ui.error {
                ui.add_space(4.0);
                ui.label(RichText::new(e).color(theme::RED));
            }
            let mut go = false;
            if let Some((f, plan)) = &app.unity_ui.file {
                ui.add_space(8.0);
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&f.scene).strong().size(14.0).color(theme::STRONG()));
                    ui.label(tf(
                        "uni.found",
                        &[
                            ("n", f.lights.len().to_string()),
                            ("new", plan.new.to_string()),
                            ("known", plan.known.to_string()),
                            ("copies", plan.copies.to_string()),
                        ],
                    ));
                    if plan.skipped > 0 {
                        ui.label(RichText::new(tf("uni.skipped", &[("n", plan.skipped.to_string())])).color(theme::YELLOW));
                    }
                    match &f.model_path {
                        Some(_) => {
                            let mut on = !app.unity_ui.no_model;
                            if ui.checkbox(&mut on, t("uni.model")).changed() {
                                app.unity_ui.no_model = !on;
                            }
                        }
                        None => theme::note(ui, &t("uni.no_model")),
                    }
                    ui.add_space(4.0);
                    go = ui.add(theme::primary(t("uni.import"))).clicked();
                });
            }
            if go {
                if let Some((f, _)) = app.unity_ui.file.take() {
                    app.commit_now();
                    let plan = unity::apply(&mut app.project, &f, !app.unity_ui.no_model);
                    app.touch();
                    app.unity_ui.done = Some(plan);
                }
            }
            if let Some(p) = &app.unity_ui.done {
                ui.add_space(8.0);
                ui.label(RichText::new(tf("uni.done", &[("new", p.new.to_string()), ("known", p.known.to_string())])).color(theme::GREEN));
            }
            ui.add_space(10.0);
            theme::note(ui, &t("uni.local"));
        });
    });
}
