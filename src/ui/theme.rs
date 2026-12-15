use egui::{Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, RichText, Stroke, TextStyle, Vec2, Visuals};

use std::sync::atomic::{AtomicU8, Ordering};

struct Palette {
    bg: Color32,
    panel: Color32,
    card: Color32,
    card_hi: Color32,
    line: Color32,
    text: Color32,
    dim: Color32,
    accent: Color32,
    accent_dim: Color32,
    strong: Color32,
}

const DARK: Palette = Palette {
    bg: Color32::from_rgb(16, 16, 17),
    panel: Color32::from_rgb(24, 24, 26),
    card: Color32::from_rgb(31, 31, 33),
    card_hi: Color32::from_rgb(40, 40, 43),
    line: Color32::from_rgb(52, 52, 56),
    text: Color32::from_rgb(214, 214, 216),
    dim: Color32::from_rgb(128, 128, 134),
    accent: Color32::from_rgb(232, 137, 47),
    accent_dim: Color32::from_rgb(78, 52, 28),
    strong: Color32::WHITE,
};

const MIDNIGHT: Palette = Palette {
    bg: Color32::from_rgb(0, 0, 0),
    panel: Color32::from_rgb(7, 7, 9),
    card: Color32::from_rgb(14, 14, 17),
    card_hi: Color32::from_rgb(22, 22, 27),
    line: Color32::from_rgb(32, 32, 38),
    text: Color32::from_rgb(190, 190, 196),
    dim: Color32::from_rgb(104, 104, 112),
    accent: Color32::from_rgb(232, 137, 47),
    accent_dim: Color32::from_rgb(60, 38, 18),
    strong: Color32::from_rgb(236, 236, 240),
};

const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(226, 226, 230),
    panel: Color32::from_rgb(240, 240, 243),
    card: Color32::from_rgb(252, 252, 253),
    card_hi: Color32::from_rgb(232, 232, 236),
    line: Color32::from_rgb(200, 200, 207),
    text: Color32::from_rgb(36, 36, 40),
    dim: Color32::from_rgb(108, 108, 116),
    accent: Color32::from_rgb(214, 112, 20),
    accent_dim: Color32::from_rgb(250, 220, 190),
    strong: Color32::from_rgb(10, 10, 12),
};

static MODE: AtomicU8 = AtomicU8::new(1);

pub fn set_mode(mode: u8) {
    MODE.store(mode, Ordering::Relaxed);
}

pub fn mode() -> u8 {
    MODE.load(Ordering::Relaxed)
}

fn pal() -> &'static Palette {
    match mode() {
        0 => &LIGHT,
        2 => &MIDNIGHT,
        _ => &DARK,
    }
}

#[allow(non_snake_case)]
pub fn BG() -> Color32 {
    pal().bg
}
#[allow(non_snake_case)]
pub fn PANEL() -> Color32 {
    pal().panel
}
#[allow(non_snake_case)]
pub fn CARD() -> Color32 {
    pal().card
}
#[allow(non_snake_case)]
pub fn CARD_HI() -> Color32 {
    pal().card_hi
}
#[allow(non_snake_case)]
pub fn LINE() -> Color32 {
    pal().line
}
#[allow(non_snake_case)]
pub fn TEXT() -> Color32 {
    pal().text
}
#[allow(non_snake_case)]
pub fn DIM() -> Color32 {
    pal().dim
}
#[allow(non_snake_case)]
pub fn ACCENT() -> Color32 {
    pal().accent
}
#[allow(non_snake_case)]
pub fn ACCENT_DIM() -> Color32 {
    pal().accent_dim
}
#[allow(non_snake_case)]
pub fn STRONG() -> Color32 {
    pal().strong
}

pub fn n(r: u8, g: u8, b: u8) -> Color32 {
    match mode() {
        0 => {
            let f = |v: u8| (255.0 - v as f32 * 0.82).clamp(0.0, 255.0) as u8;
            Color32::from_rgb(f(r), f(g), f(b))
        }
        2 => {
            let f = |v: u8| if v < 110 { (v as f32 * 0.55) as u8 } else { v };
            Color32::from_rgb(f(r), f(g), f(b))
        }
        _ => Color32::from_rgb(r, g, b),
    }
}

pub fn is_light() -> bool {
    mode() == 0
}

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
    let mut v = if is_light() { Visuals::light() } else { Visuals::dark() };
    v.panel_fill = PANEL();
    v.window_fill = PANEL();
    v.extreme_bg_color = BG();
    v.faint_bg_color = n(28, 28, 30);
    v.code_bg_color = BG();
    v.window_stroke = Stroke::new(1.0_f32, LINE());
    v.window_corner_radius = CornerRadius::same(3);
    v.menu_corner_radius = CornerRadius::same(2);
    v.window_shadow =
        egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if is_light() { 50 } else { 120 }) };
    v.popup_shadow =
        egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(if is_light() { 40 } else { 100 }) };
    v.selection.bg_fill = ACCENT_DIM();
    v.selection.stroke = Stroke::new(1.0_f32, STRONG());
    v.hyperlink_color = ACCENT();
    v.override_text_color = Some(TEXT());
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.45 };
    v.widgets.noninteractive.bg_fill = PANEL();
    v.widgets.noninteractive.weak_bg_fill = PANEL();
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT());
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = R;
        w.expansion = 0.0;
    }
    v.widgets.inactive.bg_fill = CARD_HI();
    v.widgets.inactive.weak_bg_fill = CARD();
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT());
    v.widgets.hovered.bg_fill = n(52, 52, 56);
    v.widgets.hovered.weak_bg_fill = n(44, 44, 47);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, n(78, 78, 84));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, STRONG());
    v.widgets.active.bg_fill = ACCENT_DIM();
    v.widgets.active.weak_bg_fill = ACCENT_DIM();
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT());
    v.widgets.open.weak_bg_fill = CARD_HI();
    style.visuals = v;
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    ctx.set_style_of(egui::Theme::Light, style.clone());
    ctx.set_style_of(egui::Theme::Dark, style);
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn card() -> egui::Frame {
    egui::Frame::new().fill(CARD()).stroke(Stroke::new(1.0_f32, LINE())).corner_radius(R).inner_margin(egui::Margin::same(8))
}

pub fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title.to_uppercase()).size(10.5).color(DIM()).strong());
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::ZERO, LINE());
    ui.add_space(2.0);
}

pub fn hint(ui: &mut egui::Ui, text: &str) {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(15.0, 15.0), egui::Sense::hover());
    let col = if r.hovered() { TEXT() } else { DIM() };
    ui.painter().rect_stroke(rect, R, Stroke::new(1.0_f32, if r.hovered() { DIM() } else { LINE() }), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "?", FontId::proportional(10.5), col);
    r.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(RichText::new(text).color(TEXT()));
    });
}

pub fn tip(r: egui::Response, title: &str, text: &str) -> egui::Response {
    r.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(RichText::new(title).strong().color(STRONG()));
        ui.add_space(2.0);
        ui.label(RichText::new(text).color(TEXT()));
    })
}

pub fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(DIM()));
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
    p.rect_filled(r, CornerRadius::same(1), if on { color } else { n(45, 45, 48) });
    p.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.0_f32, Color32::from_black_alpha(160)), egui::StrokeKind::Outside);
}

pub fn primary(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(Color32::BLACK).strong()).fill(ACCENT())
}

pub fn arrow_button(ui: &mut egui::Ui, up: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), egui::Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, R, if r.hovered() { CARD_HI() } else { CARD() });
    p.rect_stroke(rect, R, Stroke::new(1.0_f32, LINE()), egui::StrokeKind::Inside);
    let c = rect.center();
    let (a, b, t) = if up {
        (Pos2::new(c.x - 4.0, c.y + 2.5), Pos2::new(c.x + 4.0, c.y + 2.5), Pos2::new(c.x, c.y - 2.5))
    } else {
        (Pos2::new(c.x - 4.0, c.y - 2.5), Pos2::new(c.x + 4.0, c.y - 2.5), Pos2::new(c.x, c.y + 2.5))
    };
    p.add(egui::Shape::convex_polygon(vec![a, b, t], if r.hovered() { STRONG() } else { TEXT() }, Stroke::NONE));
    r
}

pub fn nav_item(ui: &mut egui::Ui, text: &str, selected: bool, indent: f32) -> egui::Response {
    let w = ui.available_width();
    let h = if indent > 0.0 { 24.0 } else { 30.0 };
    let (rect, r) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::ZERO, CARD_HI());
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())), CornerRadius::ZERO, ACCENT());
    } else if r.hovered() {
        p.rect_filled(rect, CornerRadius::ZERO, CARD());
    }
    let size = if indent > 0.0 { 12.5 } else { 13.0 };
    let col = if selected {
        STRONG()
    } else if indent > 0.0 {
        DIM().lerp_to_gamma(TEXT(), 0.6)
    } else {
        TEXT()
    };
    let galley = p.layout(text.to_string(), FontId::proportional(size), col, (w - 20.0 - indent).max(40.0));
    let pos = Pos2::new(rect.left() + 14.0 + indent, rect.center().y - galley.size().y / 2.0);
    p.galley(pos, galley, col);
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r
}

pub fn star(p: &Painter, c: Pos2, r: f32, filled: bool, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    for k in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
        let rr = if k % 2 == 0 { r } else { r * 0.45 };
        pts.push(Pos2::new(c.x + rr * a.cos(), c.y + rr * a.sin()));
    }
    if filled {
        for k in 0..5 {
            let tri = vec![c, pts[k * 2], pts[(k * 2 + 1) % 10]];
            p.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
            let tri = vec![c, pts[(k * 2 + 9) % 10], pts[k * 2]];
            p.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
        }
    } else {
        p.add(egui::Shape::closed_line(pts, Stroke::new(1.2_f32, color)));
    }
}

pub fn chevron(p: &Painter, c: Pos2, open: bool, color: Color32) {
    let pts = if open {
        vec![Pos2::new(c.x - 4.0, c.y - 2.0), Pos2::new(c.x + 4.0, c.y - 2.0), Pos2::new(c.x, c.y + 3.0)]
    } else {
        vec![Pos2::new(c.x - 2.0, c.y - 4.0), Pos2::new(c.x + 3.0, c.y), Pos2::new(c.x - 2.0, c.y + 4.0)]
    };
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn group_header(ui: &mut egui::Ui, text: &str, count: usize, open: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), egui::Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, if r.hovered() { CARD_HI() } else { CARD() });
    p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, BG()));
    chevron(p, rect.left_center() + Vec2::new(12.0, 0.0), open, if r.hovered() { STRONG() } else { DIM() });
    p.text(rect.left_center() + Vec2::new(24.0, 0.0), egui::Align2::LEFT_CENTER, text, FontId::proportional(13.0), STRONG());
    p.text(rect.right_center() - Vec2::new(10.0, 0.0), egui::Align2::RIGHT_CENTER, count.to_string(), FontId::monospace(11.0), DIM());
    r
}

pub fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let (rect, mut r) = ui.allocate_exact_size(Vec2::new(34.0, 18.0), egui::Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    let p = ui.painter();
    p.rect_filled(rect, R, if *on { ACCENT_DIM() } else { CARD_HI() });
    p.rect_stroke(rect, R, Stroke::new(1.0_f32, if *on { ACCENT() } else { LINE() }), egui::StrokeKind::Inside);
    let knob = if *on {
        Rect::from_min_max(Pos2::new(rect.center().x + 1.0, rect.top() + 3.0), Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0))
    } else {
        Rect::from_min_max(Pos2::new(rect.left() + 3.0, rect.top() + 3.0), Pos2::new(rect.center().x - 1.0, rect.bottom() - 3.0))
    };
    p.rect_filled(knob, CornerRadius::same(1), if *on { ACCENT() } else { DIM() });
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r
}

pub fn close_x(ui: &mut egui::Ui, id: impl std::hash::Hash) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), egui::Sense::hover());
    let r = ui.interact(rect, egui::Id::new(id), egui::Sense::click());
    let c = if r.hovered() { RED } else { DIM() };
    if r.hovered() {
        ui.painter().rect_filled(rect, R, CARD_HI());
    }
    for (a, b) in [(Vec2::new(-4.5, -4.5), Vec2::new(4.5, 4.5)), (Vec2::new(-4.5, 4.5), Vec2::new(4.5, -4.5))] {
        ui.painter().line_segment([rect.center() + a, rect.center() + b], Stroke::new(1.5_f32, c));
    }
    r
}

pub fn dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

pub fn menu_row(ui: &mut egui::Ui, text: &str, width: f32) -> egui::Response {
    let w = width.max(ui.available_width());
    let (rect, r) = ui.allocate_exact_size(Vec2::new(w, 24.0), egui::Sense::click());
    let hot = r.hovered();
    if hot {
        ui.painter().rect_filled(rect, R, ACCENT_DIM());
    }
    ui.painter().text(
        rect.left_center() + Vec2::new(8.0, 0.0),
        egui::Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.0),
        if hot { STRONG() } else { TEXT() },
    );
    r
}

static CJK: &[u8] = include_bytes!("../../assets/fonts/NotoSansCJK-Regular.ttc");

pub fn setup_fonts(ctx: &egui::Context, lang: &str) {
    let index = match lang {
        "ko" => 1,
        "zh" | "zh-CN" => 2,
        "zh-TW" => 3,
        _ => 0,
    };
    let mut fonts = egui::FontDefinitions::default();
    let mut data = egui::FontData::from_static(CJK);
    data.index = index;
    fonts.font_data.insert("cjk".into(), std::sync::Arc::new(data));
    let extra: [(&str, &'static [u8]); 7] = [
        ("latinext", include_bytes!("../../assets/fonts/NotoSans-LatinExt.ttf")),
        ("arabic", include_bytes!("../../assets/fonts/NotoSansArabic-Regular.ttf")),
        ("hebrew", include_bytes!("../../assets/fonts/NotoSansHebrew-Regular.ttf")),
        ("thai", include_bytes!("../../assets/fonts/NotoSansThai-Regular.ttf")),
        ("georgian", include_bytes!("../../assets/fonts/NotoSansGeorgian-Regular.ttf")),
        ("armenian", include_bytes!("../../assets/fonts/NotoSansArmenian-Regular.ttf")),
        ("ethiopic", include_bytes!("../../assets/fonts/NotoSansEthiopic-Regular.ttf")),
    ];
    for (name, bytes) in extra {
        fonts.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
    }
    for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        if let Some(list) = fonts.families.get_mut(&fam) {
            for (name, _) in extra {
                list.push(name.into());
            }
            list.push("cjk".into());
        }
    }
    ctx.set_fonts(fonts);
}
