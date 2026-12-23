use super::{changelog_line, theme, App, HotkeyTarget};
use crate::changelog;
use crate::diag::{self, Level};
use crate::i18n::{self, t, tf};
use crate::model::*;
use crate::settings;
use crate::update::{self, REPO, VERSION};
use egui::RichText;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    General,
    Updates,
    Hotkeys,
    Controllers,
    Remote,
    Session,
    Performance,
    Diagnostics,
    About,
}

#[derive(Default)]
pub struct State {
    pub page: Page,
    lang_search: String,
    show_info: bool,
    pub midi_ports: Option<Result<Vec<String>, String>>,
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.max_rect();
    let nav = egui::Rect::from_min_size(full.min, egui::vec2(210.0, full.height()));
    let body = egui::Rect::from_min_max(egui::pos2(nav.right() + 1.0, full.top()), full.max);
    ui.painter().rect_filled(nav, egui::CornerRadius { sw: 3, ..Default::default() }, theme::BG().lerp_to_gamma(theme::PANEL(), 0.5));
    ui.painter().line_segment([nav.right_top(), nav.right_bottom()], egui::Stroke::new(1.0_f32, theme::LINE()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(nav.shrink2(egui::vec2(0.0, 8.0))), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (p, key) in [
            (Page::General, "settings.general"),
            (Page::Updates, "settings.updates"),
            (Page::Hotkeys, "settings.hotkeys"),
            (Page::Controllers, "settings.controllers"),
            (Page::Remote, "settings.remote"),
            (Page::Session, "ses.title"),
            (Page::Performance, "perf.title"),
            (Page::Diagnostics, "settings.diagnostics"),
            (Page::About, "settings.about"),
        ] {
            let mut txt = t(key);
            if p == Page::Diagnostics {
                let (e, w) = diag::counts();
                let n = e + w + app.conflicts.iter().filter(|c| c.level != Level::Info).count();
                if n > 0 {
                    txt = format!("{txt}  ({n})");
                }
            }
            if theme::nav_item(ui, &txt, app.st.page == p, 0.0).clicked() {
                app.st.page = p;
            }
        }
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(body.shrink2(egui::vec2(20.0, 14.0))), |ui| {
        egui::ScrollArea::vertical().id_salt(("settings", app.st.page as u8)).auto_shrink([false; 2]).show(ui, |ui| match app.st.page {
            Page::General => general(app, ui),
            Page::Hotkeys => hotkeys(app, ui),
            Page::Diagnostics => diagnostics(app, ui),
            Page::Updates => updates(app, ui),
            Page::Controllers => super::controllers::show(app, ui),
            Page::Remote => remote_page(app, ui),
            Page::Session => super::session_page::page(app, ui),
            Page::Performance => performance(app, ui),
            Page::About => about_page(app, ui),
        });
    });
}

fn general(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(t("settings.general"));
    ui.add_space(6.0);
    let before = app.settings.clone();
    egui::Grid::new("gen").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
        ui.label(t("settings.language"));
        let langs: Vec<(String, String)> = i18n::languages()
            .into_iter()
            .map(|(c, n)| {
                let n = if crate::rtl::is_rtl(&c) { crate::rtl::display(&n) } else { n };
                (c, n)
            })
            .collect();
        let cur = langs.iter().find(|l| l.0 == app.settings.language).map(|l| l.1.clone()).unwrap_or_else(|| app.settings.language.clone());
        let popup = ui.make_persistent_id("lang_popup");
        let btn = ui.add(egui::Button::new(cur).min_size(egui::vec2(220.0, 0.0)));
        {
            let c = egui::pos2(btn.rect.right() - 12.0, btn.rect.center().y);
            let col = ui.visuals().widgets.inactive.fg_stroke.color;
            ui.painter().add(egui::Shape::convex_polygon(
                vec![egui::pos2(c.x - 4.0, c.y - 2.0), egui::pos2(c.x + 4.0, c.y - 2.0), egui::pos2(c.x, c.y + 3.0)],
                col,
                egui::Stroke::NONE,
            ));
        }
        if btn.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup));
            app.st.lang_search.clear();
        }
        egui::popup_below_widget(ui, popup, &btn, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            ui.set_min_width(300.0);
            let r = ui.add(egui::TextEdit::singleline(&mut app.st.lang_search).hint_text(t("settings.lang_search")).desired_width(280.0));
            r.request_focus();
            let q = app.st.lang_search.to_lowercase();
            let all = i18n::languages();
            let mut scored: Vec<(u8, &(String, String))> = langs
                .iter()
                .filter_map(|l| {
                    if q.is_empty() {
                        return Some((0, l));
                    }
                    let code = l.0.as_str();
                    let raw = all.iter().find(|x| x.0 == code).map(|x| x.1.to_lowercase()).unwrap_or_default();
                    let names = [raw, i18n::english_name(code).to_lowercase(), i18n::german_name(code).to_lowercase()];
                    let code_l = code.to_lowercase();
                    if code_l == q || code_l.split('-').next() == Some(q.as_str()) {
                        Some((0, l))
                    } else if names.iter().any(|n| n.split(' ').any(|w| w.starts_with(&q))) {
                        Some((1, l))
                    } else if names.iter().any(|n| n.contains(&q)) || code_l.contains(&q) {
                        Some((2, l))
                    } else {
                        None
                    }
                })
                .collect();
            scored.sort_by_key(|x| x.0);
            let hits: Vec<&(String, String)> = scored.into_iter().map(|x| x.1).collect();
            let count = if q.is_empty() { langs.len() } else { hits.len() };
            ui.label(RichText::new(tf("settings.lang_count", &[("n", count.to_string())])).size(11.0).color(theme::DIM()));
            ui.add_space(4.0);
            let mut pick: Option<String> = None;
            egui::ScrollArea::vertical().max_height(420.0).min_scrolled_height(420.0).show(ui, |ui| {
                for (code, name) in &hits {
                    let en = i18n::english_name(code);
                    ui.horizontal(|ui| {
                        let r = ui.selectable_label(app.settings.language == *code, name.as_str());
                        if !en.is_empty() {
                            ui.label(RichText::new(en).size(11.0).color(theme::DIM()));
                        }
                        if r.clicked() {
                            pick = Some(code.clone());
                        }
                    });
                }
                if hits.is_empty() {
                    ui.label(RichText::new(t("settings.lang_none")).color(theme::DIM()));
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !q.is_empty() {
                pick = hits.first().map(|h| h.0.clone());
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                ui.memory_mut(|m| m.close_popup());
            }
            if let Some(code) = pick {
                app.settings.language = code.clone();
                i18n::set_language(&code);
                theme::setup_fonts(ui.ctx(), &code);
                app.rev += 1;
                ui.memory_mut(|m| m.close_popup());
            }
        });
        ui.end_row();
        ui.label(t("settings.theme")).on_hover_text(t("settings.theme_hint"));
        ui.horizontal(|ui| {
            for m in settings::ThemeMode::ALL {
                ui.selectable_value(&mut app.settings.theme, m, t(m.key()));
            }
        });
        ui.end_row();
        ui.label(t("settings.scale"));
        ui.add(
            egui::Slider::new(&mut app.settings.ui_scale, 0.8..=1.6).step_by(0.05).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
        ui.end_row();
        ui.label(t("settings.rate")).on_hover_text(t("settings.rate_hint"));
        ui.add(egui::Slider::new(&mut app.settings.engine_rate, 20.0..=60.0).step_by(1.0).suffix(" Hz"));
        ui.end_row();
        ui.label(t("settings.open_last"));
        ui.checkbox(&mut app.settings.open_last, "");
        ui.end_row();
        ui.label(t("settings.qlc_fixtures")).on_hover_text(t("settings.qlc_fixtures_hint"));
        ui.checkbox(&mut app.settings.load_qlc_fixtures, "");
        ui.end_row();
        ui.label(t("settings.osc_control")).on_hover_text(t("settings.osc_control_hint"));
        ui.horizontal(|ui| {
            ui.checkbox(&mut app.settings.osc_control, "");
            ui.add_enabled(app.settings.osc_control, egui::DragValue::new(&mut app.settings.osc_control_port).range(1024..=65535));
        });
        ui.end_row();
    });
    if app.settings != before {
        app.settings.save();
        app.sync_engine_settings();
    }
    ui.add_space(12.0);
    theme::section(ui, &t("settings.folders"));
    ui.horizontal(|ui| {
        if ui.button(t("settings.open_data")).clicked() {
            let d = settings::data_dir();
            let _ = std::fs::create_dir_all(&d);
            let _ = open::that(d);
        }
        if ui.button(t("settings.export_lang")).on_hover_text(t("settings.export_lang_hint")).clicked() {
            let dir = settings::data_dir().join("lang");
            let _ = std::fs::create_dir_all(&dir);
            let mut keys = i18n::english_keys();
            keys.sort();
            let map: serde_json::Map<String, serde_json::Value> = keys
                .into_iter()
                .map(|k| {
                    let v = if k == "_code" {
                        "xx".to_string()
                    } else if k == "_name" {
                        "New language".to_string()
                    } else {
                        i18n::t_in("en", &k)
                    };
                    (k, serde_json::Value::String(v))
                })
                .collect();
            let path = dir.join("template.json.txt");
            match serde_json::to_string_pretty(&map)
                .map_err(|e| e.to_string())
                .and_then(|s| std::fs::write(&path, s).map_err(|e| e.to_string()))
            {
                Ok(()) => {
                    let _ = open::that(&dir);
                }
                Err(e) => app.message = Some((t("settings.export_lang"), e)),
            }
        }
    });
    ui.add_space(4.0);
    theme::note(ui, &t("settings.lang_hint"));
}

fn hotkeys(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading(t("settings.hotkeys"));
        theme::hint(ui, &t("hotkeys.hint"));
    });
    ui.add_space(6.0);
    theme::section(ui, &t("hotkeys.global"));
    let mut remove = None;
    let n = app.project.hotkeys.len();
    egui::Grid::new("ghk").num_columns(3).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
        for i in 0..n {
            let mut action = app.project.hotkeys[i].action;
            egui::ComboBox::from_id_salt(("ga", i)).width(300.0).selected_text(t(action.key())).show_ui(ui, |ui| {
                for a in GlobalAction::ALL {
                    ui.selectable_value(&mut action, a, t(a.key()));
                }
            });
            if action != app.project.hotkeys[i].action {
                app.project.hotkeys[i].action = action;
                app.touch();
            }
            let capturing = app.capture_hotkey == Some(HotkeyTarget::Global(i));
            let txt = if capturing { t("vc.press_key") } else { app.project.hotkeys[i].hotkey.label() };
            if ui
                .add(
                    egui::Button::new(RichText::new(txt).color(if capturing { theme::ACCENT() } else { theme::TEXT() }))
                        .min_size(egui::vec2(140.0, 26.0)),
                )
                .clicked()
            {
                app.capture_hotkey = Some(HotkeyTarget::Global(i));
            }
            if theme::close_x(ui, ("ghk_rm", i)).on_hover_text(t("common.delete")).clicked() {
                remove = Some(i);
            }
            ui.end_row();
        }
    });
    if let Some(i) = remove {
        app.project.hotkeys.remove(i);
        app.touch();
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(t("hotkeys.add")).clicked() {
            app.project
                .hotkeys
                .push(GlobalHotkey { action: GlobalAction::Blackout, hotkey: Hotkey { key: "F12".into(), ..Default::default() } });
            let i = app.project.hotkeys.len() - 1;
            app.capture_hotkey = Some(HotkeyTarget::Global(i));
            app.touch();
        }
        if theme::tip(ui.button(t("hotkeys.add_defaults")), &t("hotkeys.add_defaults"), &t("hotkeys.add_defaults_tip")).clicked() {
            let mut used: Vec<Hotkey> = app.project.hotkeys.iter().map(|g| g.hotkey.clone()).collect();
            used.extend(app.project.console.pages.iter().flat_map(|p| p.widgets.iter().filter_map(|w| w.hotkey.clone())));
            let mut n = 0;
            for d in default_hotkeys() {
                if app.project.hotkeys.iter().any(|g| g.action == d.action) || used.contains(&d.hotkey) {
                    continue;
                }
                used.push(d.hotkey.clone());
                app.project.hotkeys.push(d);
                n += 1;
            }
            app.message = Some((t("hotkeys.add_defaults"), tf("hotkeys.added", &[("n", n.to_string())])));
            app.touch();
        }
    });
    ui.add_space(12.0);
    theme::section(ui, &t("hotkeys.widgets"));
    let mut any = false;
    egui::Grid::new("whk").num_columns(3).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
        for p in &app.project.console.pages {
            for w in &p.widgets {
                if let Some(h) = &w.hotkey {
                    any = true;
                    ui.label(RichText::new(h.label()).strong().color(theme::ACCENT()));
                    ui.label(&w.caption);
                    ui.label(RichText::new(&p.name).color(theme::DIM()));
                    ui.end_row();
                }
            }
        }
    });
    if !any {
        theme::note(ui, &t("hotkeys.none"));
    }
    let clashes: Vec<String> = app
        .conflicts
        .iter()
        .filter(|c| c.text.contains('+') || c.text.to_lowercase().contains("hotkey") || c.text.to_lowercase().contains("taste"))
        .map(|c| c.text.clone())
        .collect();
    for c in clashes {
        ui.label(RichText::new(c).color(theme::YELLOW));
    }
}

fn encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}

pub fn open_issue(text: &str, tag: &str) {
    let mut body = text.to_string();
    body.push_str("\n### What were you doing?\n\n");
    while body.len() > 6000 {
        body.pop();
    }
    let url = format!("https://github.com/{REPO}/issues/new?title={}&body={}", encode(&format!("{tag} v{VERSION}: ")), encode(&body));
    let _ = open::that(url);
}

pub fn report(app: &App) -> String {
    crate::crash::scrub(&report_raw(app))
}

fn report_raw(app: &App) -> String {
    let (_, entries) = diag::snapshot();
    let mut s = String::new();
    s.push_str(&format!("**Nyrex Magic DMX** {VERSION}\nOS: {} {}\n", std::env::consts::OS, std::env::consts::ARCH));
    s.push_str(&format!(
        "Universes: {} · Fixtures: {} · Functions: {} · Widgets: {}\n\n",
        app.project.universes.len(),
        app.project.fixtures.len(),
        app.project.functions.len(),
        app.project.console.pages.iter().map(|p| p.widgets.len()).sum::<usize>()
    ));
    if !app.conflicts.is_empty() {
        s.push_str("### Conflicts\n");
        for c in &app.conflicts {
            s.push_str(&format!("- [{:?}] {}\n", c.level, c.text));
        }
        s.push('\n');
    }
    s.push_str("### Log\n```\n");
    for e in entries.iter().rev().filter(|e| e.level != Level::Info).take(40).collect::<Vec<_>>().into_iter().rev() {
        s.push_str(&format!(
            "{} {:?} {:?} {}{}\n",
            diag::format_time(e.time),
            e.level,
            e.category,
            e.message,
            if e.count > 1 { format!(" (x{})", e.count) } else { String::new() }
        ));
    }
    s.push_str("```\n");
    s
}

fn diagnostics(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading(t("settings.diagnostics"));
        theme::hint(ui, &t("diag.hint"));
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("diag.copy")).clicked() {
            ui.ctx().copy_text(report(app));
        }
        if ui.add(theme::primary(t("diag.github"))).on_hover_text(t("diag.github_hint")).clicked() {
            open_issue(&report(app), "[Bug]");
        }
        if ui.button(t("crash.open_folder")).on_hover_text(t("crash.folder_tip")).clicked() {
            let _ = std::fs::create_dir_all(crate::crash::dir());
            let _ = open::that(crate::crash::dir());
        }
        if ui.button(t("diag.open_logs")).clicked() {
            if let Some(dir) = diag::log_file().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
                let _ = std::fs::create_dir_all(&dir);
                let _ = open::that(dir);
            }
        }
        if ui.button(t("diag.clear")).clicked() {
            diag::clear();
        }
        ui.checkbox(&mut app.st.show_info, t("diag.show_info"));
    });
    ui.add_space(8.0);
    theme::section(ui, &t("diag.conflicts"));
    if app.conflicts.is_empty() {
        ui.label(RichText::new(t("diag.no_conflicts")).color(theme::GREEN));
    }
    for c in &app.conflicts {
        let (icon, col) = match c.level {
            Level::Error => (t("level.error"), theme::RED),
            Level::Warning => (t("level.warning"), theme::YELLOW),
            Level::Info => (t("level.info"), theme::BLUE),
        };
        ui.horizontal_top(|ui| {
            theme::tag(ui, &icon.to_uppercase(), col);
            ui.add(egui::Label::new(RichText::new(&c.text)).wrap());
        });
    }
    ui.add_space(10.0);
    theme::section(ui, &t("diag.log"));
    let (_, entries) = diag::snapshot();
    let shown: Vec<_> = entries.iter().rev().filter(|e| app.st.show_info || e.level != Level::Info).collect();
    if shown.is_empty() {
        ui.label(RichText::new(t("diag.no_errors")).color(theme::GREEN));
    }
    egui::Grid::new("log").num_columns(4).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
        for e in shown.into_iter().take(300) {
            let col = match e.level {
                Level::Error => theme::RED,
                Level::Warning => theme::YELLOW,
                Level::Info => theme::DIM(),
            };
            ui.label(RichText::new(diag::format_time(e.time)).small().color(theme::DIM()));
            ui.label(RichText::new(t(&format!("level.{:?}", e.level).to_lowercase())).small().color(col));
            ui.label(RichText::new(t(e.category.key())).small().color(theme::DIM()));
            let msg = if e.count > 1 { format!("{}  (×{})", e.message, e.count) } else { e.message.clone() };
            ui.add(egui::Label::new(RichText::new(msg).small()).wrap());
            ui.end_row();
        }
    });
}

fn updates(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(t("settings.updates"));
    ui.add_space(8.0);
    let state = app.updater.get();
    let (txt, col) = match &state {
        update::State::Idle => (t("updates.idle"), theme::DIM()),
        update::State::Checking => (t("updates.checking"), theme::DIM()),
        update::State::UpToDate => (t("updates.uptodate"), theme::GREEN),
        update::State::Available(r) => (tf("updates.available", &[("v", r.version.clone())]), theme::ACCENT()),
        update::State::Downloading { .. } => (t("update.downloading"), theme::ACCENT()),
        update::State::Ready { .. } => (t("updates.ready"), theme::ACCENT()),
        update::State::Installing => (t("update.installing"), theme::ACCENT()),
        update::State::Failed(e) => (format!("{}: {e}", t("updates.failed")), theme::RED),
    };
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Grid::new("upd_state").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            ui.label(RichText::new(t("updates.installed")).color(theme::DIM()));
            ui.label(RichText::new(format!("v{VERSION}")).monospace());
            ui.end_row();
            ui.label(RichText::new(t("updates.status")).color(theme::DIM()));
            ui.label(RichText::new(txt).color(col));
            ui.end_row();
            ui.label(RichText::new(t("updates.last_check")).color(theme::DIM()));
            let last = app.settings.last_update_check;
            ui.label(
                RichText::new(if last == 0 {
                    t("updates.never_checked")
                } else {
                    format!("{} {}", diag::format_date(last), diag::format_time(last))
                })
                .monospace(),
            );
            ui.end_row();
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(t("updates.check")).clicked() {
                app.settings.last_update_check = diag::now_secs();
                app.settings.save();
                app.updater.check();
            }
            if let update::State::Available(_) | update::State::Ready { .. } = state {
                if ui.add(theme::primary(t("update.now"))).clicked() {
                    app.settings.skipped_version = None;
                    app.update_hidden = false;
                    app.overlay = None;
                }
            }
        });
    });
    ui.add_space(12.0);
    theme::section(ui, &t("updates.options"));
    let before = app.settings.clone();
    egui::Grid::new("upd_opts").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
        ui.label(t("updates.when"));
        egui::ComboBox::from_id_salt("upd_check").width(260.0).selected_text(t(app.settings.update_check.key())).show_ui(ui, |ui| {
            for c in settings::UpdateCheck::ALL {
                ui.selectable_value(&mut app.settings.update_check, c, t(c.key()));
            }
        });
        ui.end_row();
        ui.label(t("updates.while_running"));
        ui.add_enabled(
            app.settings.update_check != settings::UpdateCheck::Never,
            egui::Checkbox::new(&mut app.settings.check_while_running, t("updates.while_running_hint")),
        )
        .on_hover_text(t("updates.while_running_tip"));
        ui.end_row();
        ui.label(t("updates.found"));
        ui.vertical(|ui| {
            egui::ComboBox::from_id_salt("upd_action").width(260.0).selected_text(t(app.settings.update_action.key())).show_ui(ui, |ui| {
                for a in settings::UpdateAction::ALL {
                    ui.selectable_value(&mut app.settings.update_action, a, t(a.key())).on_hover_text(t(&format!("{}_tip", a.key())));
                }
            });
            theme::note(ui, &t(&format!("{}_tip", app.settings.update_action.key())));
        });
        ui.end_row();
        ui.label(t("updates.whats_new"));
        ui.checkbox(&mut app.settings.show_whats_new, t("updates.whats_new_hint"));
        ui.end_row();
    });
    if app.settings != before {
        app.update_hidden = app.settings.update_action != settings::UpdateAction::Ask;
        app.settings.save();
    }
    ui.add_space(12.0);
    theme::section(ui, &t("updates.history"));
    for v in changelog::versions(&app.settings.language) {
        ui.label(RichText::new(format!("v{}   {}", v.version, v.date)).strong());
        ui.add_space(2.0);
        for e in &v.entries {
            changelog_line(ui, e);
        }
        ui.add_space(10.0);
    }
}

const THIRD_PARTY: &[(&str, &str)] = &[
    ("Noto Sans CJK (SIL Open Font License 1.1)", "https://github.com/notofonts/noto-cjk"),
    ("Noto Sans, Arabic, Hebrew, Thai, Georgian, Armenian, Ethiopic (SIL Open Font License 1.1)", "https://github.com/notofonts"),
    ("egui / eframe", "https://github.com/emilk/egui"),
    ("serde", "https://serde.rs"),
    ("roxmltree", "https://github.com/RazrFalcon/roxmltree"),
    ("ureq + rustls", "https://github.com/algesten/ureq"),
    ("midir", "https://github.com/Boddlnagg/midir"),
    ("sha2", "https://github.com/RustCrypto/hashes"),
    ("socket2", "https://github.com/rust-lang/socket2"),
    ("if-addrs", "https://github.com/messense/if-addrs"),
    ("rfd", "https://github.com/PolyMeilex/rfd"),
    ("image", "https://github.com/image-rs/image"),
    ("dirs", "https://github.com/dirs-dev/dirs-rs"),
    ("open", "https://github.com/Byron/open-rs"),
    ("midir", "https://github.com/Boddlnagg/midir"),
    ("glam", "https://github.com/bitshifter/glam-rs"),
    ("gltf", "https://github.com/gltf-rs/gltf"),
    ("tobj", "https://github.com/Twinklebear/tobj"),
    ("miniz_oxide", "https://github.com/Frommi/miniz_oxide"),
    ("chrono", "https://github.com/chronotope/chrono"),
    ("unicode-bidi", "https://github.com/servo/unicode-bidi"),
    ("arabic_reshaper", "https://github.com/YouSafe/arabic_reshaper"),
    ("rodio", "https://github.com/RustAudio/rodio"),
    ("cpal", "https://github.com/RustAudio/cpal"),
    ("Symphonia", "https://github.com/pdeljanov/Symphonia"),
    ("tungstenite", "https://github.com/snapview/tungstenite-rs"),
    ("rustls", "https://github.com/rustls/rustls"),
    ("spake2", "https://github.com/RustCrypto/PAKEs"),
    ("chacha20poly1305", "https://github.com/RustCrypto/AEADs"),
    ("hkdf", "https://github.com/RustCrypto/KDFs"),
    ("tiny_http", "https://github.com/tiny-http/tiny-http"),
    ("qrcode", "https://github.com/kennytm/qrcode-rust"),
];

const LICENSE: &str = include_str!("../../LICENSE");

fn about_head(app: &App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if let Some(l) = &app.logo {
            ui.add(egui::Image::new(l).fit_to_exact_size(egui::vec2(64.0, 64.0)));
        }
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new("Nyrex Magic DMX").size(22.0).strong().color(theme::STRONG()));
            ui.label(RichText::new(format!("{}  v{VERSION}", t("about.version"))).monospace().color(theme::DIM()));
            ui.label(RichText::new(t("about.by")).color(theme::TEXT()));
        });
    });
    ui.add_space(8.0);
    ui.add(egui::Label::new(RichText::new(t("about.text")).color(theme::TEXT())).wrap());
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("about.github")).clicked() {
            let _ = open::that(format!("https://github.com/{REPO}"));
        }
        if ui.button(t("about.releases")).clicked() {
            let _ = open::that(format!("https://github.com/{REPO}/releases"));
        }
        if ui.button(t("about.report")).clicked() {
            let _ = open::that(format!("https://github.com/{REPO}/issues/new"));
        }
    });
}

fn about_page(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(t("settings.about"));
    ui.add_space(10.0);
    about_head(app, ui);
    ui.add_space(14.0);
    theme::section(ui, &t("about.made_by"));
    egui::Grid::new("about_info").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
        ui.label(RichText::new(t("about.author")).color(theme::DIM()));
        ui.label("NyrexFur (MarlonXDev)");
        ui.end_row();
        ui.label(RichText::new(t("about.source")).color(theme::DIM()));
        ui.hyperlink_to(format!("github.com/{REPO}"), format!("https://github.com/{REPO}"));
        ui.end_row();
        ui.label(RichText::new(t("about.license")).color(theme::DIM()));
        ui.label("MIT License · Copyright (c) 2026 NyrexFur (MarlonXDev)");
        ui.end_row();
        ui.label(RichText::new(t("about.system")).color(theme::DIM()));
        ui.label(RichText::new(format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)).monospace());
        ui.end_row();
    });
    ui.add_space(6.0);
    theme::note(ui, &t("about.license_text"));
    ui.add_space(8.0);
    egui::CollapsingHeader::new(t("about.full_license")).id_salt("lic").show(ui, |ui| {
        egui::Frame::new().fill(theme::BG()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(LICENSE).monospace().size(11.5).color(theme::TEXT())).wrap());
        });
    });
    ui.add_space(14.0);
    theme::section(ui, &t("about.third_party"));
    ui.add(egui::Label::new(RichText::new(t("about.third_party_text")).color(theme::DIM()).size(12.0)).wrap());
    ui.add_space(4.0);
    egui::Grid::new("tp").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
        for (name, url) in THIRD_PARTY {
            ui.label(*name);
            ui.hyperlink_to(RichText::new(url.trim_start_matches("https://")).size(12.0), *url);
            ui.end_row();
        }
    });
    ui.add_space(8.0);
    theme::note(ui, &t("about.thanks"));
    theme::note(ui, &t("about.trademark"));
}

pub fn about(app: &mut App, ui: &mut egui::Ui) {
    egui::Frame::new().inner_margin(egui::Margin::same(20)).show(ui, |ui| {
        about_head(app, ui);
        ui.add_space(12.0);
        ui.label(RichText::new("MIT License · Copyright (c) 2026 NyrexFur (MarlonXDev)").size(12.0).color(theme::DIM()));
        ui.add_space(6.0);
        if ui.link(t("about.more")).clicked() {
            app.st.page = Page::About;
            app.overlay = Some(super::Overlay::Settings);
        }
    });
}

fn performance(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(t("perf.title"));
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(t("perf.intro")).color(theme::DIM())).wrap());
    ui.add_space(10.0);
    let before = app.settings.clone();
    egui::Grid::new("perf_grid").num_columns(2).spacing([16.0, 12.0]).show(ui, |ui| {
        ui.label(t("perf.vrchat"));
        ui.vertical(|ui| {
            for m in settings::VrchatMode::ALL {
                ui.radio_value(&mut app.settings.vrchat_mode, m, t(m.key()));
            }
            let on = app.settings.vrchat_mode.active();
            ui.label(RichText::new(t(if on { "perf.vrchat_now_on" } else { "perf.vrchat_now_off" })).size(12.0).color(if on {
                theme::GREEN
            } else {
                theme::DIM()
            }));
        });
        ui.end_row();
        ui.label(t("perf.ui_fps"));
        ui.horizontal(|ui| {
            for f in [20.0, 30.0, 60.0] {
                ui.selectable_value(&mut app.settings.ui_fps, f, format!("{f:.0}"));
            }
            ui.label(RichText::new(t("perf.ui_fps_hint")).size(12.0).color(theme::DIM()));
        });
        ui.end_row();
        ui.label(t("perf.stage_fps"));
        ui.horizontal(|ui| {
            for f in [15.0, 30.0, 60.0] {
                ui.selectable_value(&mut app.settings.stage_fps, f, format!("{f:.0}"));
            }
        });
        ui.end_row();
    });
    if app.settings != before {
        app.settings.save();
    }
    ui.add_space(8.0);
    theme::note(ui, &t("perf.dmx_note"));
}

fn remote_page(app: &mut App, ui: &mut egui::Ui) {
    ui.heading(t("settings.remote"));
    ui.add_space(4.0);
    ui.label(RichText::new(t("web.intro")).color(theme::DIM()));
    ui.add_space(10.0);
    let before = app.settings.clone();
    egui::Grid::new("remote_grid").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
        ui.label(t("web.enable"));
        ui.checkbox(&mut app.settings.web_enabled, t("web.enable_text"));
        ui.end_row();
        ui.label(t("web.port"));
        ui.add(egui::DragValue::new(&mut app.settings.web_port).range(1024..=65535).speed(1.0));
        ui.end_row();
        ui.label(t("web.pin"));
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut app.settings.web_pin).desired_width(110.0).char_limit(8).password(false));
            if r.changed() {
                app.settings.web_pin.retain(|c| c.is_ascii_digit());
            }
            ui.label(RichText::new(t("web.pin_hint")).size(11.5).color(theme::DIM()));
        });
        ui.end_row();
    });
    if app.settings != before {
        app.settings.save();
    }
    ui.add_space(12.0);
    if !app.settings.web_enabled {
        theme::note(ui, &t("web.off"));
        return;
    }
    let typed = app.settings.web_pin.trim().chars().count();
    if (1..4).contains(&typed) {
        ui.label(RichText::new(t("web.pin_short")).size(12.0).color(theme::YELLOW));
        ui.add_space(6.0);
    }
    if let Some(e) = &app.remote.error {
        ui.label(RichText::new(tf("web.error", &[("e", e.clone()), ("p", app.settings.web_port.to_string())])).color(theme::RED));
        ui.label(RichText::new(t("web.retrying")).size(12.0).color(theme::DIM()));
        return;
    }
    if app.remote.server.is_none() {
        ui.label(RichText::new(t("web.starting")).color(theme::DIM()));
        return;
    }
    let Some(srv) = app.remote.server.as_ref() else { return };
    let port = srv.port;
    let clients = srv.active_clients();
    let urls: Vec<String> = crate::web::lan_addresses().into_iter().map(|ip| format!("http://{ip}:{port}")).collect();
    ui.horizontal(|ui| {
        theme::led(ui.painter(), ui.cursor().min + egui::vec2(6.0, 9.0), true, theme::GREEN);
        ui.add_space(16.0);
        ui.label(RichText::new(tf("web.running", &[("p", port.to_string())])).color(theme::STRONG()));
        ui.label(RichText::new(tf("web.clients", &[("n", clients.to_string())])).color(theme::DIM()));
    });
    ui.add_space(8.0);
    if urls.is_empty() {
        theme::note(ui, &t("web.no_network"));
        return;
    }
    ui.horizontal_top(|ui| {
        if let Some((w, m)) = crate::web::qr_modules(&urls[0]) {
            let quiet = 3;
            let n = w + quiet * 2;
            let size = 190.0;
            let cell = size / n as f32;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, egui::CornerRadius::ZERO, egui::Color32::WHITE);
            for y in 0..w {
                for x in 0..w {
                    if m[y * w + x] {
                        let r = egui::Rect::from_min_size(
                            rect.min + egui::vec2((x + quiet) as f32 * cell, (y + quiet) as f32 * cell),
                            egui::vec2(cell + 0.3, cell + 0.3),
                        );
                        p.rect_filled(r, egui::CornerRadius::ZERO, egui::Color32::BLACK);
                    }
                }
            }
        }
        ui.add_space(16.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(t("web.open_on_phone")).color(theme::DIM()));
            ui.add_space(4.0);
            for u in &urls {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(u).monospace().size(14.0).color(theme::STRONG()));
                    if ui.small_button(t("web.copy")).clicked() {
                        ui.ctx().copy_text(u.clone());
                    }
                    if ui.small_button(t("web.open")).clicked() {
                        let _ = open::that(u);
                    }
                });
            }
            ui.add_space(10.0);
            ui.label(RichText::new(t("web.steps")).size(12.0).color(theme::TEXT()));
            if app.remote.pin_active.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(t("web.no_pin_warning")).size(12.0).color(theme::YELLOW));
            }
        });
    });
}
