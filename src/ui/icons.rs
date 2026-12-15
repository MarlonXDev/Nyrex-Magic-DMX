use crate::fixtures::ChannelKind;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

fn arrow(p: &Painter, a: Pos2, b: Pos2, s: Stroke) {
    p.line_segment([a, b], s);
    let d = (b - a).normalized() * 3.5;
    let n = Vec2::new(-d.y, d.x);
    for (tip, back) in [(b, -d), (a, d)] {
        p.line_segment([tip, tip + back + n], s);
        p.line_segment([tip, tip + back - n], s);
    }
}

pub fn paint(p: &Painter, rect: Rect, kind: ChannelKind, line: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let s = Stroke::new(1.3_f32, line);
    let kc = {
        let k = kind.color();
        Color32::from_rgb(k[0], k[1], k[2])
    };
    use ChannelKind::*;
    match kind {
        Dimmer => {
            p.circle_stroke(c, r * 0.8, s);
            let mut pts = vec![c + Vec2::new(0.0, -r * 0.8)];
            for k in 0..=12 {
                let a = std::f32::consts::PI * (0.5 + k as f32 / 12.0);
                pts.push(c + Vec2::new(a.cos(), -a.sin()) * r * 0.8);
            }
            p.add(Shape::convex_polygon(pts, line, Stroke::NONE));
        }
        Red | Green | Blue | White | Amber | Lime | Cyan | Magenta | Yellow => {
            p.circle_filled(c, r * 0.72, kc);
            p.circle_stroke(c, r * 0.72, Stroke::new(1.0_f32, Color32::from_black_alpha(140)));
        }
        Uv => {
            p.circle_filled(c, r * 0.45, kc);
            for k in 0..8 {
                let a = std::f32::consts::TAU * k as f32 / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * r * 0.62, c + d * r * 0.92], Stroke::new(1.2_f32, kc));
            }
        }
        Pan | PanFine => {
            arrow(p, c - Vec2::new(r * 0.9, 0.0), c + Vec2::new(r * 0.9, 0.0), s);
            if kind == PanFine {
                for dx in [-0.4, 0.0, 0.4] {
                    p.line_segment([c + Vec2::new(dx * r, 2.0), c + Vec2::new(dx * r, 5.0)], Stroke::new(1.0_f32, line));
                }
            }
        }
        Tilt | TiltFine => {
            arrow(p, c - Vec2::new(0.0, r * 0.9), c + Vec2::new(0.0, r * 0.9), s);
            if kind == TiltFine {
                for dy in [-0.4, 0.0, 0.4] {
                    p.line_segment([c + Vec2::new(2.0, dy * r), c + Vec2::new(5.0, dy * r)], Stroke::new(1.0_f32, line));
                }
            }
        }
        Speed => {
            for dx in [-0.45, 0.25] {
                let x = c.x + dx * r;
                p.line_segment([Pos2::new(x - r * 0.3, c.y - r * 0.6), Pos2::new(x + r * 0.3, c.y)], s);
                p.line_segment([Pos2::new(x + r * 0.3, c.y), Pos2::new(x - r * 0.3, c.y + r * 0.6)], s);
            }
        }
        Shutter => {
            let pts = vec![
                c + Vec2::new(r * 0.2, -r * 0.95),
                c + Vec2::new(-r * 0.45, r * 0.1),
                c + Vec2::new(0.0, r * 0.1),
                c + Vec2::new(-r * 0.2, r * 0.95),
                c + Vec2::new(r * 0.45, -r * 0.1),
                c + Vec2::new(0.0, -r * 0.1),
                c + Vec2::new(r * 0.2, -r * 0.95),
            ];
            p.add(Shape::line(pts, s));
        }
        ColorWheel => {
            let cols = [[235, 70, 70], [240, 220, 60], [70, 205, 100], [80, 130, 250]];
            for (k, col) in cols.iter().enumerate() {
                let a0 = std::f32::consts::FRAC_PI_2 * k as f32;
                let mut pts = vec![c];
                for j in 0..=6 {
                    let a = a0 + std::f32::consts::FRAC_PI_2 * j as f32 / 6.0;
                    pts.push(c + Vec2::new(a.cos(), a.sin()) * r * 0.82);
                }
                p.add(Shape::convex_polygon(pts, Color32::from_rgb(col[0], col[1], col[2]), Stroke::NONE));
            }
            p.circle_stroke(c, r * 0.82, Stroke::new(1.0_f32, Color32::from_black_alpha(140)));
        }
        Gobo => {
            p.circle_stroke(c, r * 0.85, s);
            for k in 0..3 {
                let a = std::f32::consts::TAU * k as f32 / 3.0 - std::f32::consts::FRAC_PI_2;
                p.circle_filled(c + Vec2::new(a.cos(), a.sin()) * r * 0.4, r * 0.18, line);
            }
        }
        Prism => {
            let pts = vec![c + Vec2::new(0.0, -r * 0.85), c + Vec2::new(r * 0.85, r * 0.65), c + Vec2::new(-r * 0.85, r * 0.65)];
            p.add(Shape::closed_line(pts, s));
        }
        Beam => {
            let top = c.y - r * 0.85;
            p.line_segment([Pos2::new(c.x - r * 0.2, top), Pos2::new(c.x + r * 0.2, top)], s);
            p.line_segment([Pos2::new(c.x - r * 0.2, top), Pos2::new(c.x - r * 0.85, c.y + r * 0.85)], s);
            p.line_segment([Pos2::new(c.x + r * 0.2, top), Pos2::new(c.x + r * 0.85, c.y + r * 0.85)], s);
        }
        Effect => {
            let pts: Vec<Pos2> = (0..=16)
                .map(|k| {
                    let f = k as f32 / 16.0;
                    c + Vec2::new((f - 0.5) * 2.0 * r * 0.9, -(f * std::f32::consts::TAU).sin() * r * 0.55)
                })
                .collect();
            p.add(Shape::line(pts, s));
        }
        Maintenance => {
            p.circle_stroke(c, r * 0.42, s);
            for k in 0..6 {
                let a = std::f32::consts::TAU * k as f32 / 6.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * r * 0.55, c + d * r * 0.88], Stroke::new(2.2_f32, line));
            }
        }
        Generic => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::splat(r * 1.3)), 0.0, s, egui::StrokeKind::Middle);
        }
    }
}
