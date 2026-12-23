use super::session::{self, my_name, Phase};
use super::{theme, App};
use crate::i18n::{t, tf};
use crate::session::rights::{Rights, Role};
use crate::session::tunnel::{self, State as Tun};
use crate::session::{crypto, invite, parse_invite};
use egui::{Align2, RichText, Vec2};
use std::time::Instant;

fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(theme::DIM()));
}

fn wrapped(ui: &mut egui::Ui, text: String) {
    ui.add(egui::Label::new(RichText::new(text).color(theme::DIM())).wrap());
}

fn big_button(ui: &mut egui::Ui, key: &str) -> bool {
    ui.horizontal(|ui| ui.add(theme::primary(t(key)).min_size(Vec2::new(150.0, 28.0))).clicked()).inner
}

fn dim(text: impl Into<String>) -> RichText {
    RichText::new(text).color(theme::DIM().gamma_multiply(0.7))
}

fn role_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, r: &mut Rights) -> bool {
    let role = r.role();
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).width(140.0).selected_text(t(role.key())).show_ui(ui, |ui| {
        for x in Role::PRESETS {
            if ui.selectable_label(role == x, t(x.key())).on_hover_text(t(x.tip())).clicked() {
                *r = Rights::of(x);
                changed = true;
            }
        }
    });
    changed
}

fn rights_grid(ui: &mut egui::Ui, id: impl std::hash::Hash, r: &mut Rights) -> bool {
    let mut changed = false;
    egui::Grid::new(id).num_columns(2).spacing([28.0, 6.0]).show(ui, |ui| {
        for (i, (key, on)) in r.fields().into_iter().enumerate() {
            changed |= ui.checkbox(on, t(key)).changed();
            if i % 2 == 1 {
                ui.end_row();
            }
        }
    });
    changed
}

fn copy_button(app: &mut App, ui: &mut egui::Ui, n: u8, key: &str, text: String) {
    let done = app.ses.copied.map(|c| c.0 == n && c.1.elapsed().as_millis() < 1600).unwrap_or(false);
    if ui.button(if done { t("ses.copied") } else { t(key) }).clicked() {
        ui.ctx().copy_text(text);
        app.ses.copied = Some((n, Instant::now()));
    }
}

fn value_box(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(theme::BG())
        .stroke(egui::Stroke::new(1.0_f32, theme::LINE()))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| ui.add(egui::Label::new(RichText::new(text).monospace().color(theme::STRONG())).selectable(true)));
}

pub fn page(app: &mut App, ui: &mut egui::Ui) {
    if !app.ses.form_init {
        app.ses.form_init = true;
        app.ses.form_link = app.settings.session.last_link.clone();
        if app.settings.session.password.is_empty() {
            app.settings.session.password = crypto::password();
        }
    }
    ui.heading(t("ses.title"));
    ui.add_space(2.0);
    wrapped(ui, t("ses.intro"));
    let before = app.settings.clone();
    if app.ses.guest.is_some() {
        guest(app, ui);
    } else if app.ses.host.is_some() {
        hosting(app, ui);
    } else {
        start(app, ui);
    }
    if app.settings != before {
        app.settings.save();
    }
}

fn name_row(app: &mut App, ui: &mut egui::Ui) {
    label(ui, &t("ses.name"));
    ui.add(
        egui::TextEdit::singleline(&mut app.settings.session.name).hint_text(dim(t("ses.name_hint"))).char_limit(24).desired_width(200.0),
    );
    ui.end_row();
}

fn start(app: &mut App, ui: &mut egui::Ui) {
    if let Some(e) = app.ses.error.clone() {
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(e).color(theme::RED)).wrap());
    }
    theme::section(ui, &t("ses.start_title"));
    ui.add_space(4.0);
    egui::Grid::new("ses_host").num_columns(2).spacing([16.0, 9.0]).show(ui, |ui| {
        name_row(app, ui);
        label(ui, &t("ses.reach"));
        ui.vertical(|ui| {
            let s = &mut app.settings.session;
            ui.checkbox(&mut s.internet, t("ses.reach_net")).on_hover_text(t("ses.reach_net_tip"));
            ui.checkbox(&mut s.lan, t("ses.reach_lan")).on_hover_text(t("ses.reach_lan_tip"));
        });
        ui.end_row();
        label(ui, &t("ses.password"));
        ui.horizontal(|ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut app.settings.session.password)
                    .char_limit(40)
                    .desired_width(200.0)
                    .font(egui::TextStyle::Monospace),
            );
            r.on_hover_text(t("ses.password_tip"));
            if ui.button(t("ses.password_new")).clicked() {
                app.settings.session.password = crypto::password();
            }
        });
        ui.end_row();
        label(ui, &t("ses.default_rights"));
        ui.horizontal(|ui| {
            role_combo(ui, "ses_default_role", &mut app.settings.session.rights);
            let d = t("ses.details");
            ui.menu_button(d, |ui| {
                ui.set_min_width(360.0);
                rights_grid(ui, "ses_default_grid", &mut app.settings.session.rights);
            });
        });
        ui.end_row();
        label(ui, &t("ses.max"));
        ui.add(egui::DragValue::new(&mut app.settings.session.max_guests).range(1..=20).speed(0.1));
        ui.end_row();
        label(ui, &t("ses.port"));
        ui.add(egui::DragValue::new(&mut app.settings.session.port).range(1024..=65535).speed(1.0));
        ui.end_row();
    });
    ui.add_space(6.0);
    if big_button(ui, "ses.start") {
        if app.settings.session.internet && !tunnel::installed() && !app.settings.session.tunnel_ok {
            app.ses.ask_tunnel = true;
        } else {
            app.with_live(session::host);
        }
    }
    ui.add_space(10.0);
    theme::section(ui, &t("ses.join_title"));
    ui.add_space(4.0);
    egui::Grid::new("ses_join").num_columns(2).spacing([16.0, 9.0]).show(ui, |ui| {
        label(ui, &t("ses.link"));
        let r =
            ui.add(egui::TextEdit::singleline(&mut app.ses.form_link).hint_text(dim("https://….trycloudflare.com")).desired_width(380.0));
        if r.changed() {
            let pasted = ui.input(|i| i.events.iter().find_map(|e| if let egui::Event::Paste(p) = e { Some(p.clone()) } else { None }));
            if let Some((l, Some(p))) = pasted.map(|p| parse_invite(&p)) {
                app.ses.form_link = l;
                app.ses.form_password = p;
            }
        }
        r.on_hover_text(t("ses.link_tip"));
        ui.end_row();
        label(ui, &t("ses.password"));
        ui.add(egui::TextEdit::singleline(&mut app.ses.form_password).char_limit(40).desired_width(200.0).font(egui::TextStyle::Monospace));
        ui.end_row();
        name_row(app, ui);
        label(ui, "");
        ui.checkbox(&mut app.ses.form_backup, t("ses.as_backup")).on_hover_text(t("ses.as_backup_tip"));
        ui.end_row();
    });
    if app.ses.form_backup {
        backup_options(app, ui);
    }
    ui.add_space(6.0);
    if big_button(ui, "ses.join") {
        session::try_join(app);
    }
    ui.add_space(10.0);
    display(app, ui);
}

fn backup_options(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.checkbox(&mut app.settings.session.takeover_auto, t("ses.takeover_auto")).on_hover_text(t("ses.takeover_auto_tip"));
    ui.checkbox(&mut app.settings.session.takeover_to_host, t("ses.takeover_map")).on_hover_text(t("ses.takeover_map_tip"));
}

fn display(app: &mut App, ui: &mut egui::Ui) {
    theme::section(ui, &t("ses.display"));
    ui.add_space(4.0);
    ui.checkbox(&mut app.settings.session.cursors, t("ses.cursors")).on_hover_text(t("ses.cursors_tip"));
}

fn hosting(app: &mut App, ui: &mut egui::Ui) {
    let (password, tun, link, port, wrong) = {
        let Some(h) = &app.ses.host else { return };
        (h.password.clone(), h.tunnel.as_ref().map(|x| x.state()), h.link.clone(), app.settings.session.port, h.wrong)
    };
    theme::section(ui, &t("ses.invite_title"));
    ui.add_space(4.0);
    let lan: Vec<String> = if app.settings.session.lan {
        crate::web::lan_addresses().into_iter().map(|ip| format!("http://{ip}:{port}")).collect()
    } else {
        Vec::new()
    };
    egui::Grid::new("ses_links").num_columns(2).spacing([16.0, 9.0]).show(ui, |ui| {
        if let Some(st) = &tun {
            label(ui, &t("ses.reach_net"));
            ui.horizontal(|ui| match st {
                Tun::Ready(u) => {
                    value_box(ui, u);
                    copy_button(app, ui, 1, "ses.copy", u.clone());
                }
                Tun::Downloading(p) => {
                    ui.add(egui::ProgressBar::new(*p).desired_width(240.0).text(t("ses.tunnel_loading")));
                }
                Tun::Starting => {
                    ui.label(t("ses.tunnel_starting"));
                }
                Tun::Failed(e) => {
                    ui.add(egui::Label::new(RichText::new(tf("ses.tunnel_failed", &[("e", e.clone())])).color(theme::RED)).wrap());
                    if ui.button(t("ses.retry")).clicked() {
                        if let Some(h) = app.ses.host.as_mut() {
                            h.tunnel = None;
                            h.tunnel = Some(tunnel::Tunnel::start(port));
                        }
                    }
                }
            });
            ui.end_row();
        }
        if let Some(l) = lan.first() {
            label(ui, &t("ses.reach_lan"));
            ui.horizontal(|ui| {
                value_box(ui, l);
                copy_button(app, ui, 2, "ses.copy", l.clone());
                if lan.len() > 1 {
                    ui.label(RichText::new(lan[1..].join("  ")).size(11.5).color(theme::DIM()));
                }
            });
            ui.end_row();
        }
        label(ui, &t("ses.password"));
        ui.horizontal(|ui| {
            value_box(ui, &password);
            copy_button(app, ui, 3, "ses.copy", password.clone());
            if ui.button(t("ses.password_new")).on_hover_text(t("ses.password_new_tip")).clicked() {
                session::set_password(app, crypto::password());
            }
        });
        ui.end_row();
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if let Some(l) = link.or_else(|| lan.first().cloned()) {
            copy_button(app, ui, 4, "ses.copy_invite", invite(&l, &password));
        }
        if ui.button(RichText::new(t("ses.stop")).color(theme::RED)).clicked() {
            app.with_live(session::stop);
        }
    });
    if app.ses.host.is_none() {
        return;
    }
    if wrong > 0 {
        ui.label(RichText::new(tf("ses.wrong", &[("n", wrong.to_string())])).size(12.0).color(theme::YELLOW));
    }
    waiting(app, ui);
    theme::section(ui, &t("ses.people"));
    ui.add_space(4.0);
    people(app, ui);
    ui.add_space(10.0);
    theme::section(ui, &t("ses.for_new"));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        label(ui, &t("ses.default_rights"));
        role_combo(ui, "ses_default_role", &mut app.settings.session.rights);
        ui.menu_button(t("ses.details"), |ui| {
            ui.set_min_width(360.0);
            rights_grid(ui, "ses_default_grid", &mut app.settings.session.rights);
        });
        ui.add_space(12.0);
        label(ui, &t("ses.max"));
        ui.add(egui::DragValue::new(&mut app.settings.session.max_guests).range(1..=20).speed(0.1));
    });
    ui.add_space(8.0);
    theme::note(ui, &t("ses.locked_note"));
    ui.add_space(8.0);
    display(app, ui);
}

fn waiting(app: &mut App, ui: &mut egui::Ui) {
    let n = app.ses.host.as_ref().map(|h| h.waiting.len()).unwrap_or(0);
    if n == 0 {
        return;
    }
    theme::section(ui, &t("ses.waiting"));
    ui.add_space(4.0);
    let mut act = None;
    if let Some(h) = app.ses.host.as_mut() {
        for w in h.waiting.iter_mut() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&w.name).strong().color(theme::STRONG()));
                ui.label(RichText::new(origin(w)).size(12.0).color(theme::DIM()));
                if !w.backup {
                    role_combo(ui, ("ses_wait", w.conn), &mut w.rights);
                }
                if ui.add(theme::primary(t("ses.accept"))).clicked() {
                    act = Some((w.conn, true));
                }
                if ui.button(t("ses.refuse")).clicked() {
                    act = Some((w.conn, false));
                }
            });
        }
    }
    decide(app, act);
}

fn origin(w: &session::Knock) -> String {
    let place = if w.tunnel { t("ses.from_net") } else { t("ses.from_lan") };
    format!("{place}  {}  v{}", w.ip, w.version)
}

fn decide(app: &mut App, act: Option<(u32, bool)>) {
    match act {
        Some((c, true)) => app.with_live(|a| session::accept(a, c)),
        Some((c, false)) => session::refuse(app, c),
        None => {}
    }
}

fn people(app: &mut App, ui: &mut egui::Ui) {
    let me = my_name(&app.settings);
    let rows: Vec<(crate::session::Peer, bool, String)> = app
        .ses
        .host
        .as_ref()
        .map(|h| {
            h.members
                .iter()
                .map(|m| {
                    (
                        m.peer.clone(),
                        m.conn.is_some(),
                        format!("{}  {}", if m.tunnel { t("ses.from_net") } else { t("ses.from_lan") }, m.ip),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let mut new_rights = None;
    egui::Grid::new("ses_people").num_columns(5).spacing([16.0, 8.0]).show(ui, |ui| {
        ui.horizontal(|ui| {
            theme::dot(ui, theme::rgb(crate::session::HOST_COLOR));
            ui.label(RichText::new(me).strong().color(theme::STRONG()));
        });
        label(ui, &t("ses.host"));
        ui.end_row();
        for (p, online, from) in rows {
            ui.horizontal(|ui| {
                theme::dot(ui, theme::rgb(p.color).gamma_multiply(if online { 1.0 } else { 0.35 }));
                ui.label(RichText::new(&p.name).strong().color(if online { theme::STRONG() } else { theme::DIM() }));
            });
            label(ui, &if online { from } else { t("ses.offline") });
            if p.backup {
                label(ui, &t("ses.backup_pc"));
                ui.label("");
            } else {
                let mut r = p.rights;
                if role_combo(ui, ("ses_role", p.id), &mut r) {
                    new_rights = Some((p.id, r));
                }
                let open = app.ses.open_member == Some(p.id);
                if ui.selectable_label(open, t("ses.details")).clicked() {
                    app.ses.open_member = (!open).then_some(p.id);
                }
            }
            if ui.button(t("ses.kick")).on_hover_text(t("ses.kick_tip")).clicked() {
                app.ses.kick = Some((p.id, true));
            }
            ui.end_row();
        }
    });
    let picked = app
        .ses
        .open_member
        .and_then(|id| app.ses.host.as_ref()?.members.iter().find(|m| m.peer.id == id).map(|m| (id, m.peer.rights, m.peer.name.clone())));
    if let Some((id, mut r, name)) = picked {
        ui.add_space(6.0);
        theme::card().show(ui, |ui| {
            ui.label(RichText::new(tf("ses.may", &[("name", name)])).strong().color(theme::STRONG()));
            ui.add_space(2.0);
            if rights_grid(ui, ("ses_member", id), &mut r) {
                new_rights = Some((id, r));
            }
        });
    }
    if let Some((id, r)) = new_rights {
        app.with_live(|a| session::set_rights(a, id, r));
    }
}

fn guest(app: &mut App, ui: &mut egui::Ui) {
    let Some(g) = &app.ses.guest else { return };
    let (phase, host, mut rights, peers, active) = (g.phase, g.host.clone(), g.rights, g.peers.clone(), g.active);
    let backup = app.ses.form_backup;
    ui.add_space(10.0);
    let (text, col) = match phase {
        Phase::Connecting => (t("ses.connecting"), theme::TEXT()),
        Phase::Waiting => (t("ses.waiting_host"), theme::ACCENT()),
        Phase::Joined => (tf("ses.with", &[("name", host)]), theme::GREEN),
        Phase::Reconnecting => (t("ses.bar_lost"), theme::YELLOW),
        Phase::Failed(k) => (t(k), theme::RED),
    };
    ui.horizontal(|ui| {
        theme::led(ui.painter(), ui.cursor().min + Vec2::new(6.0, 9.0), true, col);
        ui.add_space(16.0);
        ui.add(egui::Label::new(RichText::new(text).size(14.0).color(theme::STRONG())).wrap());
    });
    ui.add_space(8.0);
    let failed = matches!(phase, Phase::Failed(_));
    if ui
        .button(if failed {
            t("ses.back_to_form")
        } else if phase == Phase::Joined {
            t("ses.leave")
        } else {
            t("dlg.cancel")
        })
        .clicked()
    {
        session::leave(app, None);
        return;
    }
    if phase != Phase::Joined {
        return;
    }
    if backup || active {
        backup_options(app, ui);
    }
    theme::section(ui, &t("ses.my_rights"));
    ui.add_space(4.0);
    ui.add_enabled_ui(false, |ui| rights_grid(ui, "ses_mine", &mut rights));
    theme::section(ui, &t("ses.people"));
    ui.add_space(4.0);
    for p in peers.iter().filter(|p| p.online) {
        ui.horizontal(|ui| {
            theme::dot(ui, theme::rgb(p.color));
            ui.label(RichText::new(&p.name).strong().color(theme::STRONG()));
            let what = if p.id == 0 {
                t("ses.host")
            } else if p.backup {
                t("ses.backup_pc")
            } else {
                t(p.rights.role().key())
            };
            label(ui, &what);
        });
    }
    ui.add_space(10.0);
    display(app, ui);
}

pub fn popups(app: &mut App, ctx: &egui::Context) {
    let on_page = app.overlay == Some(super::Overlay::Settings) && app.st.page == super::settings_tab::Page::Session;
    let mut act = None;
    if let Some(h) = app.ses.host.as_mut().filter(|h| !h.waiting.is_empty() && !on_page) {
        egui::Area::new(egui::Id::new("ses_knock")).anchor(Align2::RIGHT_TOP, Vec2::new(-14.0, 80.0)).order(egui::Order::Foreground).show(
            ctx,
            |ui| {
                for w in h.waiting.iter_mut().take(4) {
                    egui::Frame::new()
                        .fill(theme::CARD())
                        .stroke(egui::Stroke::new(1.0_f32, theme::ACCENT()))
                        .corner_radius(theme::R)
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(330.0);
                            let key = if w.backup { "ses.knock_backup" } else { "ses.knock" };
                            ui.label(RichText::new(tf(key, &[("name", w.name.clone())])).strong().color(theme::STRONG()));
                            ui.label(RichText::new(origin(w)).size(12.0).color(theme::DIM()));
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui.add(theme::primary(t("ses.accept"))).clicked() {
                                    act = Some((w.conn, true));
                                }
                                if ui.button(t("ses.refuse")).clicked() {
                                    act = Some((w.conn, false));
                                }
                                if !w.backup {
                                    role_combo(ui, ("ses_knock", w.conn), &mut w.rights);
                                }
                            });
                        });
                    ui.add_space(6.0);
                }
            },
        );
    }
    decide(app, act);
    if let Some((id, mut fresh)) = app.ses.kick {
        let name = app.ses.host.as_ref().and_then(|h| h.members.iter().find(|m| m.peer.id == id)).map(|m| m.peer.name.clone());
        let Some(name) = name else {
            app.ses.kick = None;
            return;
        };
        let mut choice = None;
        let r = egui::Modal::new(egui::Id::new("ses_kick")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(tf("ses.kick_title", &[("name", name)]));
            ui.label(t("ses.kick_text"));
            ui.add_space(4.0);
            ui.checkbox(&mut fresh, t("ses.kick_password"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(t("ses.kick")).strong().color(theme::STRONG())).fill(theme::RED)).clicked() {
                    choice = Some(true);
                }
                if ui.button(t("dlg.cancel")).clicked() {
                    choice = Some(false);
                }
            });
        });
        app.ses.kick = Some((id, fresh));
        if choice == Some(true) {
            session::kick(app, id, fresh);
        }
        if choice.is_some() || r.should_close() {
            app.ses.kick = None;
        }
    }
    if app.ses.ask_tunnel {
        let mut choice = None;
        egui::Modal::new(egui::Id::new("ses_tunnel")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.heading(t("ses.cf_title"));
            ui.label(t("ses.cf_text"));
            ui.add_space(4.0);
            ui.hyperlink_to("github.com/cloudflare/cloudflared", "https://github.com/cloudflare/cloudflared");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(theme::primary(t("ses.cf_yes"))).clicked() {
                    choice = Some(1);
                }
                if ui.button(t("ses.cf_lan")).clicked() {
                    choice = Some(2);
                }
                if ui.button(t("dlg.cancel")).clicked() {
                    choice = Some(0);
                }
            });
        });
        if let Some(c) = choice {
            app.ses.ask_tunnel = false;
            match c {
                1 => app.settings.session.tunnel_ok = true,
                2 => {
                    app.settings.session.internet = false;
                    app.settings.session.lan = true;
                }
                _ => return,
            }
            app.settings.save();
            app.with_live(session::host);
        }
    }
}
