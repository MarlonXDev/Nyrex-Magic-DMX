use egui::{Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, RichText, Stroke, TextStyle, Vec2, Visuals};

pub const BG: Color32 = Color32::from_rgb(16, 16, 17);
pub const PANEL: Color32 = Color32::from_rgb(24, 24, 26);
pub const CARD: Color32 = Color32::from_rgb(31, 31, 33);
pub const CARD_HI: Color32 = Color32::from_rgb(40, 40, 43);
pub const LINE: Color32 = Color32::from_rgb(52, 52, 56);
pub const TEXT: Color32 = Color32::from_rgb(214, 214, 216);
pub const DIM: Color32 = Color32::from_rgb(128, 128, 134);
pub const ACCENT: Color32 = Color32::from_rgb(232, 137, 47);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(78, 52, 28);
pub const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
pub const BLUE: Color32 = Color32::from_rgb(80, 150, 230);
pub const ORANGE: Color32 = Color32::from_rgb(230, 140, 50);
pub const RED: Color32 = Color32::from_rgb(214, 64, 58);
pub const YELLOW: Color32 = Color32::from_rgb(215, 180, 60);

pub const R: CornerRadius = CornerRadius::same(2);

pub fn apply(ctx: &egui::Context, scale: f32) {
    ctx.set_zoom_factor(scale.clamp(0.75, 2.0));
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 3.0);
    style.spacing.interact_size.y = 22.0;
    style.spacing.slider_width = 150.0;
    style.spacing.menu_margin = egui::Margin::same(4);
    style.spacing.window_margin = egui::Margin::same(12);
    style.spacing.tooltip_width = 340.0;
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 12.0,
        handle_min_length: 36.0,
        bar_inner_margin: 2.0,
        bar_outer_margin: 0.0,
        ..egui::style::ScrollStyle::solid()
    };
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = BG;
    v.faint_bg_color = Color32::from_rgb(28, 28, 30);
    v.code_bg_color = BG;
    v.window_stroke = Stroke::new(1.0_f32, LINE);
    v.window_corner_radius = CornerRadius::same(3);
    v.menu_corner_radius = CornerRadius::same(2);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(120) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(100) };
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = ACCENT;
    v.override_text_color = Some(TEXT);
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.45 };
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = R;
        w.expansion = 0.0;
    }
    v.widgets.inactive.bg_fill = CARD_HI;
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.bg_fill = Color32::from_rgb(52, 52, 56);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(44, 44, 47);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(78, 78, 84));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.weak_bg_fill = CARD_HI;
    style.visuals = v;
    ctx.set_style(style);
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn card() -> egui::Frame {
    egui::Frame::new().fill(CARD).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(R).inner_margin(egui::Margin::same(8))
}

pub fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title.to_uppercase()).size(10.5).color(DIM).strong());
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::ZERO, LINE);
    ui.add_space(2.0);
}

pub fn hint(ui: &mut egui::Ui, text: &str) {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(15.0, 15.0), egui::Sense::hover());
    let col = if r.hovered() { TEXT } else { DIM };
    ui.painter().rect_stroke(rect, R, Stroke::new(1.0_f32, if r.hovered() { DIM } else { LINE }), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "?", FontId::proportional(10.5), col);
    r.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(RichText::new(text).color(TEXT));
    });
}

pub fn tip(r: egui::Response, title: &str, text: &str) -> egui::Response {
    r.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(RichText::new(title).strong().color(Color32::WHITE));
        ui.add_space(2.0);
        ui.label(RichText::new(text).color(TEXT));
    })
}

pub fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(DIM));
}

pub fn tag(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::monospace(10.5), color);
    let size = galley.size() + Vec2::new(8.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_stroke(rect, R, Stroke::new(1.0_f32, color.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    ui.painter().galley(rect.min + Vec2::new(4.0, 2.0), galley, color);
}

pub fn led(p: &Painter, center: Pos2, on: bool, color: Color32) {
    let r = Rect::from_center_size(center, Vec2::splat(7.0));
    p.rect_filled(r, CornerRadius::same(1), if on { color } else { Color32::from_rgb(45, 45, 48) });
    p.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.0_f32, Color32::from_black_alpha(160)), egui::StrokeKind::Outside);
}

pub fn primary(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(Color32::BLACK).strong()).fill(ACCENT)
}

pub fn arrow_button(ui: &mut egui::Ui, up: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), egui::Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, R, if r.hovered() { CARD_HI } else { CARD });
    p.rect_stroke(rect, R, Stroke::new(1.0_f32, LINE), egui::StrokeKind::Inside);
    let c = rect.center();
    let (a, b, t) = if up {
        (Pos2::new(c.x - 4.0, c.y + 2.5), Pos2::new(c.x + 4.0, c.y + 2.5), Pos2::new(c.x, c.y - 2.5))
    } else {
        (Pos2::new(c.x - 4.0, c.y - 2.5), Pos2::new(c.x + 4.0, c.y - 2.5), Pos2::new(c.x, c.y + 2.5))
    };
    p.add(egui::Shape::convex_polygon(vec![a, b, t], if r.hovered() { Color32::WHITE } else { TEXT }, Stroke::NONE));
    r
}

pub fn nav_item(ui: &mut egui::Ui, text: &str, selected: bool, indent: f32) -> egui::Response {
    let w = ui.available_width();
    let h = if indent > 0.0 { 24.0 } else { 30.0 };
    let (rect, r) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::ZERO, CARD_HI);
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())), CornerRadius::ZERO, ACCENT);
    } else if r.hovered() {
        p.rect_filled(rect, CornerRadius::ZERO, CARD);
    }
    let size = if indent > 0.0 { 12.5 } else { 13.0 };
    let col = if selected {
        Color32::WHITE
    } else if indent > 0.0 {
        DIM.lerp_to_gamma(TEXT, 0.6)
    } else {
        TEXT
    };
    let galley = p.layout(text.to_string(), FontId::proportional(size), col, (w - 20.0 - indent).max(40.0));
    let pos = Pos2::new(rect.left() + 14.0 + indent, rect.center().y - galley.size().y / 2.0);
    p.galley(pos, galley, col);
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r
}
