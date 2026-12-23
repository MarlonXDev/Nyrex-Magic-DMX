use super::{theme, App, Pending};
use crate::history::{Action, Entry};
use crate::i18n::{t, tf};
use crate::versions::{self, Kind, Version};
use chrono::{Local, TimeZone};
use egui::{Align2, FontId, RichText, Sense};
use std::time::Instant;

#[derive(Default)]
pub struct State {
    list: Option<Vec<Version>>,
    picked: Option<std::path::PathBuf>,
    loaded: Option<Instant>,
    who: Option<u32>,
    search: String,
}

impl State {
    pub fn refresh(&mut self) {
        self.list = None;
    }
}

pub fn clock(time: i64) -> String {
    let Some(d) = Local.timestamp_opt(time, 0).earliest() else { return String::new() };
    if d.date_naive() == Local::now().date_naive() {
        d.format("%H:%M:%S").to_string()
    } else {
        d.format("%d.%m.%Y  %H:%M").to_string()
    }
}

fn size(b: u64) -> String {
    if b < 1 << 20 {
        format!("{} KB", b.div_ceil(1024))
    } else {
        format!("{:.1} MB", b as f64 / (1 << 20) as f64)
    }
}

pub fn versions(app: &mut App, ui: &mut egui::Ui) {
    let dir = versions::folder(app.path.as_deref());
    if app.hist_ui.list.is_none() || app.hist_ui.loaded.map(|l| l.elapsed().as_secs() > 5).unwrap_or(true) {
        app.hist_ui.list = Some(versions::list(&dir));
        app.hist_ui.loaded = Some(Instant::now());
    }
    let list = app.hist_ui.list.clone().unwrap_or_default();
    egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(t("ver.text")).color(theme::DIM())).wrap());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(t("ver.every"));
            let label = |m: u32| if m == 0 { t("ver.off") } else { tf("ver.minutes", &[("n", m.to_string())]) };
            let mut m = app.settings.autosave_minutes;
            egui::ComboBox::from_id_salt("autosave").selected_text(label(m)).show_ui(ui, |ui| {
                for x in [1, 2, 5, 10, 0] {
                    ui.selectable_value(&mut m, x, label(x));
                }
            });
            if m != app.settings.autosave_minutes {
                app.settings.autosave_minutes = m;
                app.settings.save();
            }
            if ui.button(t("ver.now")).clicked() {
                app.with_live(|a| a.write_version(Kind::Saved));
            }
        });
        ui.add_space(8.0);
        let h = ui.available_height() - 46.0;
        egui::Frame::new().fill(theme::BG()).stroke(egui::Stroke::new(1.0_f32, theme::LINE())).show(ui, |ui| {
            ui.set_height(h);
            egui::ScrollArea::vertical().id_salt("versions").auto_shrink([false; 2]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if list.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| ui.label(RichText::new(t("ver.empty")).color(theme::DIM())));
                }
                for v in &list {
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), Sense::click());
                    let sel = app.hist_ui.picked.as_ref() == Some(&v.file);
                    if sel || r.hovered() {
                        ui.painter().rect_filled(rect, theme::R, if sel { theme::ACCENT_DIM() } else { theme::CARD() });
                    }
                    let p = ui.painter();
                    let y = rect.center().y;
                    let text = |x: f32, s: String, c: egui::Color32| {
                        p.text(egui::pos2(rect.left() + x, y), Align2::LEFT_CENTER, s, FontId::proportional(13.0), c);
                    };
                    text(12.0, clock(v.time), theme::STRONG());
                    text(170.0, t(v.kind.key()), if v.kind == Kind::Auto { theme::DIM() } else { theme::TEXT() });
                    text(350.0, tf("ver.count", &[("f", v.fixtures.to_string()), ("n", v.functions.to_string())]), theme::DIM());
                    p.text(
                        egui::pos2(rect.right() - 12.0, y),
                        Align2::RIGHT_CENTER,
                        size(v.size),
                        FontId::proportional(12.0),
                        theme::DIM(),
                    );
                    if r.clicked() {
                        app.hist_ui.picked = Some(v.file.clone());
                    }
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let picked = app.hist_ui.picked.clone().filter(|p| list.iter().any(|v| v.file == *p));
            if ui
                .add_enabled(picked.is_some() && !app.ses.is_guest(), theme::primary(t("ver.restore")))
                .on_hover_text(t("ver.restore_tip"))
                .clicked()
            {
                if let Some(p) = picked {
                    app.overlay = None;
                    app.request(Pending::Restore(p));
                }
            }
            if ui.button(t("ver.folder")).clicked() {
                let _ = std::fs::create_dir_all(&dir);
                let _ = open::that(&dir);
            }
        });
    });
}

fn describe(e: &Entry) -> String {
    let w = &e.what;
    let mut s = if w.action == Action::Blind {
        tf(w.action.key(), &[("n", w.more.to_string())])
    } else if w.name.is_empty() {
        tf(w.action.key(), &[("name", t(w.section.key()))])
    } else {
        tf(w.action.key(), &[("name", w.name.clone())])
    };
    if w.more > 0 && w.action != Action::Blind {
        s.push_str(&format!("  +{}", w.more));
    }
    s
}

pub fn changes(app: &mut App, ui: &mut egui::Ui) {
    let mut toggle = None;
    let mut people: Vec<(u32, String, [u8; 3])> = Vec::new();
    for e in &app.history.entries {
        if !people.iter().any(|p| p.0 == e.author.id) {
            people.push((e.author.id, e.author.name.clone(), e.author.color));
        }
    }
    egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(t("hist.text")).color(theme::DIM())).wrap());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.hist_ui.search)
                    .hint_text(RichText::new(t("hist.search")).color(theme::DIM()))
                    .desired_width(200.0),
            );
            if people.len() > 1 {
                if ui.selectable_label(app.hist_ui.who.is_none(), t("hist.all")).clicked() {
                    app.hist_ui.who = None;
                }
                for (id, name, c) in &people {
                    theme::dot(ui, theme::rgb(*c));
                    if ui.selectable_label(app.hist_ui.who == Some(*id), name).clicked() {
                        app.hist_ui.who = Some(*id);
                    }
                }
            }
        });
        ui.add_space(8.0);
        let h = ui.available_height() - 4.0;
        egui::Frame::new().fill(theme::BG()).stroke(egui::Stroke::new(1.0_f32, theme::LINE())).show(ui, |ui| {
            ui.set_height(h);
            egui::ScrollArea::vertical().id_salt("changes").auto_shrink([false; 2]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let q = app.hist_ui.search.to_lowercase();
                let who = app.hist_ui.who.filter(|w| people.iter().any(|p| p.0 == *w));
                let rows: Vec<(&Entry, String)> = app
                    .history
                    .entries
                    .iter()
                    .rev()
                    .filter(|e| who.map(|w| w == e.author.id).unwrap_or(true))
                    .map(|e| (e, describe(e)))
                    .filter(|(e, d)| q.is_empty() || d.to_lowercase().contains(&q) || t(e.what.section.key()).to_lowercase().contains(&q))
                    .collect();
                if rows.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| ui.label(RichText::new(t("hist.empty")).color(theme::DIM())));
                }
                let can = app.blind.is_some() || app.ses.may_edit();
                for (e, d) in rows {
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::hover());
                    if r.hovered() {
                        ui.painter().rect_filled(rect, theme::R, theme::CARD());
                    }
                    let p = ui.painter_at(rect);
                    let y = rect.center().y;
                    let main = if e.undone { theme::DIM() } else { theme::STRONG() };
                    p.rect_filled(
                        egui::Rect::from_min_size(rect.min + egui::vec2(0.0, 3.0), egui::vec2(3.0, 26.0)),
                        egui::CornerRadius::ZERO,
                        theme::rgb(e.author.color).gamma_multiply(if e.undone { 0.4 } else { 1.0 }),
                    );
                    let cell = |x: f32, s: String, c: egui::Color32, z: f32| {
                        p.text(egui::pos2(rect.left() + x, y), Align2::LEFT_CENTER, s, FontId::proportional(z), c)
                    };
                    cell(14.0, clock(e.time), theme::DIM(), 12.5);
                    cell(150.0, e.author.name.clone(), theme::TEXT(), 12.5);
                    cell(270.0, t(e.what.section.key()), theme::DIM(), 12.5);
                    let tr = cell(400.0, d, main, 13.0);
                    if e.undone {
                        p.line_segment([tr.left_center(), tr.right_center()], egui::Stroke::new(1.0_f32, theme::DIM()));
                    }
                    if can {
                        let label = if e.undone { t("hist.again") } else { t("hist.revert") };
                        let w = p.layout_no_wrap(label.clone(), FontId::proportional(12.5), main).size().x + 20.0;
                        let b = egui::Rect::from_min_size(egui::pos2(rect.right() - w - 8.0, y - 11.0), egui::vec2(w, 22.0));
                        p.rect_filled(
                            b.expand2(egui::vec2(6.0, 4.0)),
                            egui::CornerRadius::ZERO,
                            if r.hovered() { theme::CARD() } else { theme::BG() },
                        );
                        if ui.put(b, egui::Button::new(RichText::new(label).size(12.5))).on_hover_text(t("hist.revert_tip")).clicked() {
                            toggle = Some(e.n);
                        }
                    }
                }
            });
        });
    });
    if let Some(n) = toggle {
        app.commit_now();
        if app.history.toggle(n, &mut app.project) {
            app.adopt();
        }
    }
}

pub fn recover_dialog(app: &mut App, ctx: &egui::Context) {
    let Some(m) = app.recover.clone() else { return };
    if app.ses.is_guest() {
        return;
    }
    let mut choice = None;
    egui::Modal::new(egui::Id::new("recover")).show(ctx, |ui| {
        ui.set_width(430.0);
        ui.heading(t("ver.recover_title"));
        let name = m
            .path
            .as_ref()
            .and_then(|p| std::path::Path::new(p).file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| t("status.unsaved"));
        ui.label(tf("ver.recover_text", &[("name", name), ("time", clock(m.time))]));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(theme::primary(t("ver.recover_yes"))).clicked() {
                choice = Some(true);
            }
            if ui.button(t("ver.recover_no")).clicked() {
                choice = Some(false);
            }
        });
    });
    if let Some(yes) = choice {
        app.recover = None;
        if yes {
            app.restore_version(std::path::Path::new(&m.file));
            app.path = m.path.map(std::path::PathBuf::from);
        } else {
            versions::clear_marker();
        }
    }
}
