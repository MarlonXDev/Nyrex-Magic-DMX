use super::{console, theme, App};
use crate::engine::Engine;
use crate::history::History;
use crate::i18n::{t, tf};
use crate::model::Project;
use crate::patch;
use egui::RichText;
use std::collections::HashSet;
use std::sync::Arc;

pub struct Blind {
    side: Side,
    start: Arc<Project>,
}

struct Side {
    project: Project,
    base: Arc<Project>,
    engine: Engine,
    history: History,
    held: HashSet<u32>,
    rev: u64,
    pushed_rev: u64,
    committed_rev: u64,
    dirty: bool,
}

impl App {
    fn swap_side(&mut self, s: &mut Side) {
        std::mem::swap(&mut self.project, &mut s.project);
        std::mem::swap(&mut self.base, &mut s.base);
        std::mem::swap(&mut self.engine, &mut s.engine);
        std::mem::swap(&mut self.history, &mut s.history);
        std::mem::swap(&mut self.held, &mut s.held);
        std::mem::swap(&mut self.rev, &mut s.rev);
        std::mem::swap(&mut self.pushed_rev, &mut s.pushed_rev);
        std::mem::swap(&mut self.committed_rev, &mut s.committed_rev);
        std::mem::swap(&mut self.dirty, &mut s.dirty);
    }

    pub fn with_live<R>(&mut self, f: impl FnOnce(&mut App) -> R) -> R {
        let Some(mut b) = self.blind.take() else { return f(self) };
        self.swap_side(&mut b.side);
        self.behind = true;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self)));
        self.behind = false;
        self.swap_side(&mut b.side);
        self.blind = Some(b);
        if std::mem::take(&mut self.drop_blind) {
            discard(self);
        }
        match r {
            Ok(r) => r,
            Err(e) => std::panic::resume_unwind(e),
        }
    }
}

pub fn enter(app: &mut App) {
    if app.blind.is_some() || app.behind {
        return;
    }
    app.push_project();
    app.commit_now();
    let engine = Engine::preview(Arc::new(app.project.clone()));
    let snap = app.engine.with(|s| s.snapshot());
    engine.with(|s| s.apply_snapshot(&snap));
    let mut side = Side {
        project: app.project.clone(),
        base: app.base.clone(),
        engine,
        history: History::default(),
        held: app.held.clone(),
        rev: app.rev,
        pushed_rev: app.rev,
        committed_rev: app.rev,
        dirty: app.dirty,
    };
    app.swap_side(&mut side);
    app.blind = Some(Box::new(Blind { side, start: app.base.clone() }));
}

fn leave(app: &mut App) -> Option<(Project, Arc<Project>, crate::engine::Snapshot, HashSet<u32>)> {
    app.commit_now();
    let mut b = app.blind.take()?;
    let snap = app.engine.with(|s| s.snapshot());
    app.swap_side(&mut b.side);
    app.fix_selection();
    Some((std::mem::take(&mut b.side.project), b.start, snap, std::mem::take(&mut b.side.held)))
}

pub fn discard(app: &mut App) {
    leave(app);
}

pub fn changed(app: &App) -> bool {
    app.blind.as_ref().map(|b| !app.history.entries.is_empty() && *b.start != app.project).unwrap_or(false)
}

pub fn take(app: &mut App, show: Option<f32>) {
    let Some((draft, start, snap, held)) = leave(app) else { return };
    let fwd = patch::diff_project(&start, &draft);
    let mut soft = Vec::new();
    if show.is_some() {
        soft = patch::soft_values(&draft).into_iter().collect();
    }
    if !fwd.is_empty() {
        app.commit_now();
        let before = app.project.clone();
        patch::apply_project(&mut app.project, &fwd);
        app.project.next_id = app.project.next_id.max(draft.next_id);
        let ops = patch::diff_project(&before, &app.project);
        let back = patch::diff_project(&app.project, &before);
        let me = app.author();
        app.history.blind(me, ops, back);
        app.adopt();
    }
    if let Some(fade) = show {
        patch::apply_soft(&mut app.project, &soft);
        app.held = held;
        let from = app.engine.with(|s| s.output.clone());
        app.push_project();
        let guest = app.ses.is_guest();
        app.engine.with(|s| {
            if guest {
                return s.switch_to(&snap);
            }
            let (gm, blackout) = (s.grand_master, s.blackout);
            s.apply_snapshot(&snap);
            s.grand_master = gm;
            s.blackout = blackout;
            s.crossfade_from(from, fade as f64);
        });
    }
    app.fix_selection();
    console::sync_markers(app);
}

pub fn bar(app: &mut App, ctx: &egui::Context) {
    if app.blind.is_none() {
        return;
    }
    let col = egui::Color32::from_rgb(204, 146, 24);
    let mut action = 0;
    egui::TopBottomPanel::top("blind_bar")
        .exact_height(36.0)
        .frame(egui::Frame::new().fill(col.gamma_multiply(0.16)).inner_margin(egui::Margin::symmetric(10, 4)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                theme::tag(ui, &t("blind.button"), col);
                ui.add_space(4.0);
                let n = app.history.entries.iter().filter(|e| !e.undone).count();
                let text = if n == 0 { t("blind.text") } else { tf("blind.text_n", &[("n", n.to_string())]) };
                ui.add(egui::Label::new(RichText::new(crate::rtl::one_line(&text)).color(theme::STRONG())).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t("blind.discard")).on_hover_text(t("blind.discard_tip")).clicked() {
                        action = 1;
                    }
                    ui.separator();
                    ui.add(egui::DragValue::new(&mut app.blind_fade).range(0.0..=30.0).speed(0.05).max_decimals(1).suffix(" s"))
                        .on_hover_text(t("blind.fade_tip"));
                    if ui.add(theme::primary(t("blind.take_show"))).on_hover_text(t("blind.take_show_tip")).clicked() {
                        action = 3;
                    }
                    if ui.button(t("blind.take")).on_hover_text(t("blind.take_tip")).clicked() {
                        action = 2;
                    }
                });
            });
        });
    match action {
        1 if changed(app) => app.blind_ask = true,
        1 => discard(app),
        2 => take(app, None),
        3 => take(app, Some(app.blind_fade)),
        _ => {}
    }
    if app.blind_ask {
        let mut choice = None;
        egui::Modal::new(egui::Id::new("blind_ask")).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.heading(t("blind.ask_title"));
            ui.label(t("blind.ask_text"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(t("blind.discard")).clicked() {
                    choice = Some(true);
                }
                if ui.button(t("dlg.cancel")).clicked() {
                    choice = Some(false);
                }
            });
        });
        if let Some(yes) = choice {
            app.blind_ask = false;
            if yes {
                discard(app);
            }
        }
    }
}
