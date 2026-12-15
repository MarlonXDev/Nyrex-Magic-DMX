use crate::model::{EffectKind, EffectParams};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub intensity: Option<f32>,
    pub rgb: Option<[f32; 3]>,
    pub pan: Option<f32>,
    pub tilt: Option<f32>,
}

pub fn hash(a: u64, b: u64) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    ((x >> 40) as f32) / ((1u64 << 24) as f32)
}

fn smooth_noise(seed: u64, x: f64) -> f32 {
    let i = x.floor();
    let f = (x - i) as f32;
    let a = hash(seed, i as i64 as u64);
    let b = hash(seed, (i as i64 + 1) as u64);
    let s = f * f * (3.0 - 2.0 * f);
    a + (b - a) * s
}

pub fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i as i32 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

fn col(c: [u8; 3]) -> [f32; 3] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn fract(x: f64) -> f64 {
    x - x.floor()
}

fn tri(x: f64) -> f64 {
    let f = fract(x);
    if f < 0.5 {
        f * 2.0
    } else {
        2.0 - f * 2.0
    }
}

pub fn sample(p: &EffectParams, phase: f64, index: usize, count: usize) -> Sample {
    let n = count.max(1);
    let i = if p.reverse { n - 1 - index.min(n - 1) } else { index.min(n - 1) };
    let off = i as f64 / n as f64 * p.spread as f64;
    let x = fract(phase - off);
    let w = (p.width as f64).clamp(0.01, 1.0);
    let size = p.size.clamp(0.0, 1.0) * 0.5;
    let (cx, cy) = (p.center_x, p.center_y);
    let seed = i as u64 + 1;
    let mut s = Sample::default();
    match p.kind {
        EffectKind::Pulse => s.intensity = Some((0.5 - 0.5 * (TAU * x).cos()) as f32),
        EffectKind::Saw => s.intensity = Some(x as f32),
        EffectKind::RampDown => s.intensity = Some((1.0 - x) as f32),
        EffectKind::Blink => s.intensity = Some(if x < w { 1.0 } else { 0.0 }),
        EffectKind::Strobe => s.intensity = Some(if x < (w * 0.5).clamp(0.02, 0.5) { 1.0 } else { 0.0 }),
        EffectKind::Chase => s.intensity = Some((1.0 - x / w).max(0.0) as f32),
        EffectKind::BounceChase => {
            let pos = tri(phase) * (n.saturating_sub(1)) as f64;
            let reach = (w * n as f64).max(0.6);
            s.intensity = Some((1.0 - (i as f64 - pos).abs() / reach).max(0.0) as f32);
        }
        EffectKind::Flicker => s.intensity = Some(0.25 + 0.75 * smooth_noise(seed * 13, phase * 4.0 + off * 7.0)),
        EffectKind::Sparkle => {
            let step = (phase * 4.0).floor() as i64;
            let local = fract(phase * 4.0) as f32;
            let lit = hash(seed * 31, step as u64) < p.width.clamp(0.02, 1.0);
            s.intensity = Some(if lit { (1.0 - local).powf(2.0) } else { 0.0 });
        }
        EffectKind::Fire => {
            let v = 0.35 + 0.65 * smooth_noise(seed * 7, phase * 5.0);
            let heat = smooth_noise(seed * 17, phase * 3.0);
            s.intensity = Some(v);
            s.rgb = Some([1.0 * v, (0.18 + 0.35 * heat) * v, 0.02 * v]);
        }
        EffectKind::Lightning => {
            let cyc = (phase + hash(seed, 99) as f64 * p.spread as f64).floor() as u64;
            let lx = fract(phase + hash(seed, 99) as f64 * p.spread as f64);
            let strike = hash(seed * 3, cyc) < 0.7;
            let on = strike && (lx < 0.025 || (lx > 0.05 && lx < 0.07 && hash(seed * 5, cyc) < 0.6));
            s.intensity = Some(if on { 1.0 } else { 0.0 });
        }
        EffectKind::Breathe => {
            let v = 0.5 - 0.5 * (TAU * x).cos();
            s.intensity = Some((v * v) as f32);
        }
        EffectKind::Rainbow => s.rgb = Some(hsv(x as f32, 1.0, 1.0)),
        EffectKind::ColorFade => {
            let t = (0.5 - 0.5 * (TAU * x).cos()) as f32;
            s.rgb = Some(mix(col(p.color_a), col(p.color_b), t));
        }
        EffectKind::ColorChase => s.rgb = Some(if x < w { col(p.color_a) } else { col(p.color_b) }),
        EffectKind::Police => {
            let half = fract(phase) < 0.5;
            let blink = fract(phase * 6.0) < 0.5;
            let even = i % 2 == 0;
            s.rgb = Some(if half == even && blink {
                if even {
                    [1.0, 0.0, 0.0]
                } else {
                    [0.0, 0.1, 1.0]
                }
            } else {
                [0.0, 0.0, 0.0]
            });
        }
        EffectKind::ColorStrobe => {
            s.rgb = Some(if x < (w * 0.5).clamp(0.02, 0.5) { col(p.color_a) } else { [0.0; 3] });
        }
        EffectKind::RandomColor => {
            let step = (phase - off).floor() as i64 as u64;
            s.rgb = Some(hsv(hash(77, step.wrapping_add(seed * (p.spread > 0.0) as u64)), 1.0, 1.0));
        }
        EffectKind::Circle => {
            let a = TAU * x;
            s.pan = Some(cx + size * a.cos() as f32);
            s.tilt = Some(cy + size * a.sin() as f32);
        }
        EffectKind::Eight => {
            let a = TAU * x;
            s.pan = Some(cx + size * a.sin() as f32);
            s.tilt = Some(cy + size * 0.6 * (2.0 * a).sin() as f32);
        }
        EffectKind::LineHorizontal => {
            s.pan = Some(cx + size * (TAU * x).sin() as f32);
            s.tilt = Some(cy);
        }
        EffectKind::LineVertical => {
            s.pan = Some(cx);
            s.tilt = Some(cy + size * (TAU * x).sin() as f32);
        }
        EffectKind::Square => {
            let q = x * 4.0;
            let f = fract(q) as f32 * 2.0 - 1.0;
            let (dx, dy) = match q as i32 {
                0 => (f, -1.0),
                1 => (1.0, f),
                2 => (-f, 1.0),
                _ => (-1.0, -f),
            };
            s.pan = Some(cx + size * dx);
            s.tilt = Some(cy + size * dy);
        }
        EffectKind::Diamond => {
            let q = x * 4.0;
            let f = fract(q) as f32;
            let pts = [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
            let k = (q as usize).min(3);
            let (a, b) = (pts[k], pts[k + 1]);
            s.pan = Some(cx + size * (a.0 + (b.0 - a.0) * f));
            s.tilt = Some(cy + size * (a.1 + (b.1 - a.1) * f));
        }
        EffectKind::Fan => {
            let spread = if n > 1 { index as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let open = (TAU * fract(phase)).sin() as f32;
            s.pan = Some(cx + size * spread * open);
            s.tilt = Some(cy);
        }
        EffectKind::Heartbeat => {
            let g = |c: f64, w: f64| (-((x - c) / w).powi(2)).exp();
            s.intensity = Some((g(0.08, 0.035) + 0.65 * g(0.26, 0.045)).min(1.0) as f32);
        }
        EffectKind::RandomStrobe => {
            let step = (phase * 8.0).floor() as i64 as u64;
            let lit = hash(seed * 41, step) < p.width.clamp(0.05, 1.0) && fract(phase * 8.0) < 0.35;
            s.intensity = Some(if lit { 1.0 } else { 0.0 });
        }
        EffectKind::Alternate => {
            let half = fract(phase) < 0.5;
            s.rgb = Some(if (i % 2 == 0) == half { col(p.color_a) } else { col(p.color_b) });
        }
        EffectKind::ColorSparkle => {
            let step = (phase * 4.0).floor() as i64;
            let local = fract(phase * 4.0) as f32;
            let lit = hash(seed * 53, step as u64) < p.width.clamp(0.02, 1.0);
            let k = if lit { (1.0 - local).powf(2.0) } else { 0.0 };
            s.rgb = Some(mix(col(p.color_b), col(p.color_a), k));
        }
        EffectKind::Scanner => {
            let pos = tri(phase) * (n.saturating_sub(1)) as f64;
            let d = (i as f64 - pos).abs();
            let tail = (w * n as f64 * 0.6).max(0.5);
            s.intensity = Some((1.0 - d / tail).max(0.0).powf(1.6) as f32);
        }
        EffectKind::StrobeBurst => {
            let on_part = fract(phase) < 0.4;
            let flash = fract(phase * 24.0) < 0.3;
            s.intensity = Some(if on_part && flash { 1.0 } else { 0.0 });
        }
        EffectKind::Riser => {
            let p0 = fract(phase);
            let rate = 2.0 + 30.0 * p0 * p0;
            let local = fract(phase * rate);
            let level = 0.3 + 0.7 * p0;
            s.intensity = Some(if local < 0.5 { level as f32 } else { 0.0 });
        }
        EffectKind::CenterOut => {
            let mid = (n as f64 - 1.0) / 2.0;
            let d = if n > 1 { (index as f64 - mid).abs() / mid.max(0.5) } else { 0.0 };
            let x2 = fract(phase - d * 0.5 * p.spread as f64);
            s.intensity = Some((1.0 - x2 / w.max(0.05)).max(0.0) as f32);
        }
        EffectKind::OddEven => {
            let half = fract(phase) < 0.5;
            s.intensity = Some(if (index % 2 == 0) == half { 1.0 } else { 0.0 });
        }
        EffectKind::GradientWave => {
            let tt = (0.5 - 0.5 * (TAU * x).cos()) as f32;
            s.rgb = Some(mix(col(p.color_a), col(p.color_b), tt));
        }
        EffectKind::RainbowStrobe => {
            let step = (phase * 8.0).floor();
            let on = fract(phase * 8.0) < 0.35;
            s.rgb = Some(if on { hsv((step * 0.13 + off) as f32, 1.0, 1.0) } else { [0.0; 3] });
        }
        EffectKind::ColorBounce => {
            let mid = (n as f64 - 1.0) / 2.0;
            let d = if n > 1 { (index as f64 - mid).abs() / mid.max(0.5) } else { 0.0 };
            let x2 = fract(phase - d * 0.5);
            s.rgb = Some(if x2 < w.max(0.05) { col(p.color_a) } else { col(p.color_b) });
        }
        EffectKind::Chaos => {
            s.pan = Some(cx + size * (smooth_noise(seed * 307, phase * 4.0) * 2.0 - 1.0));
            s.tilt = Some(cy + size * (smooth_noise(seed * 401, phase * 4.0 + 0.3) * 2.0 - 1.0));
        }
        EffectKind::CircleFan => {
            let a = TAU * fract(phase);
            let spread_x = if n > 1 { index as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            s.pan = Some(cx + size * 0.6 * spread_x + size * 0.4 * a.cos() as f32);
            s.tilt = Some(cy + size * 0.4 * a.sin() as f32);
        }
        EffectKind::Swing => {
            let a = TAU * x;
            s.pan = Some(cx + size * a.sin() as f32);
            s.tilt = Some(cy - size * 0.7 * (a.sin().abs() as f32) + size * 0.2);
        }
        EffectKind::Ballyhoo => {
            let a = TAU * x;
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            s.pan = Some(cx + size * dir * a.sin() as f32);
            s.tilt = Some(cy + size * 0.8 * (2.0 * a + 1.3).sin() as f32);
        }
        EffectKind::Wave => {
            s.pan = Some(cx);
            s.tilt = Some(cy + size * (TAU * x).sin() as f32);
        }
        EffectKind::PanSweep => {
            s.pan = Some(cx + size * -(std::f64::consts::PI * tri(x)).cos() as f32);
            s.tilt = Some(cy);
        }
        EffectKind::TiltSweep => {
            s.pan = Some(cx);
            s.tilt = Some(cy + size * -(std::f64::consts::PI * tri(x)).cos() as f32);
        }
        EffectKind::Spiral => {
            let a = TAU * fract(phase * 3.0 - off);
            let r = size * (0.15 + 0.85 * tri(x)) as f32;
            s.pan = Some(cx + r * a.cos() as f32);
            s.tilt = Some(cy + r * a.sin() as f32);
        }
        EffectKind::Cross => {
            let k = -(std::f64::consts::PI * tri(x)).cos() as f32;
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            s.pan = Some(cx + size * k);
            s.tilt = Some(cy + size * k * dir);
        }
        EffectKind::Pendulum => {
            let a = TAU * x;
            s.pan = Some(cx + size * a.sin() as f32);
            s.tilt = Some(cy - size * 0.4 * (2.0 * a).cos() as f32);
        }
        EffectKind::Flower => {
            let a = TAU * x;
            let r = size * (3.0 * a).cos() as f32;
            s.pan = Some(cx + r * a.cos() as f32);
            s.tilt = Some(cy + r * a.sin() as f32);
        }
        EffectKind::Triangle | EffectKind::Star => {
            let pts: Vec<(f32, f32)> = if p.kind == EffectKind::Triangle {
                (0..3)
                    .map(|k| {
                        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / 3.0;
                        (a.cos(), a.sin())
                    })
                    .collect()
            } else {
                (0..10)
                    .map(|k| {
                        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
                        let r = if k % 2 == 0 { 1.0 } else { 0.4 };
                        (r * a.cos(), r * a.sin())
                    })
                    .collect()
            };
            let m = pts.len();
            let q = x * m as f64;
            let k = (q as usize).min(m - 1);
            let f = fract(q) as f32;
            let (a, b) = (pts[k], pts[(k + 1) % m]);
            s.pan = Some(cx + size * (a.0 + (b.0 - a.0) * f));
            s.tilt = Some(cy + size * (a.1 + (b.1 - a.1) * f));
        }
        EffectKind::Lissajous => {
            let a = TAU * x;
            s.pan = Some(cx + size * (3.0 * a).sin() as f32);
            s.tilt = Some(cy + size * (2.0 * a).sin() as f32);
        }
        EffectKind::Scissor => {
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            s.pan = Some(cx + size * dir * (TAU * fract(phase)).sin() as f32);
            s.tilt = Some(cy);
        }
        EffectKind::TiltFan => {
            let spread = if n > 1 { index as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let open = (TAU * fract(phase)).sin() as f32;
            s.pan = Some(cx);
            s.tilt = Some(cy + size * spread * open);
        }
        EffectKind::Bounce => {
            let h = (std::f64::consts::PI * x).sin().abs() as f32;
            s.pan = Some(cx);
            s.tilt = Some(cy + size * (1.0 - 2.0 * h));
        }
        EffectKind::RandomMove => {
            s.pan = Some(cx + size * (smooth_noise(seed * 101, phase * 2.0) * 2.0 - 1.0));
            s.tilt = Some(cy + size * (smooth_noise(seed * 211, phase * 2.0 + 0.5) * 2.0 - 1.0));
        }
    }
    s.pan = s.pan.map(|v| v.clamp(0.0, 1.0));
    s.tilt = s.tilt.map(|v| v.clamp(0.0, 1.0));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_effects_stay_in_range() {
        for kind in EffectKind::ALL {
            let mut p = EffectParams::new(kind);
            p.size = 1.0;
            for step in 0..400 {
                for i in 0..6 {
                    let s = sample(&p, step as f64 * 0.037, i, 6);
                    for v in [s.intensity, s.pan, s.tilt].into_iter().flatten() {
                        assert!((0.0..=1.0).contains(&v), "{kind:?} gave {v}");
                    }
                    if let Some(c) = s.rgb {
                        for v in c {
                            assert!((0.0..=1.0001).contains(&v), "{kind:?} gave color {v}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn chase_moves_across_fixtures() {
        let mut p = EffectParams::new(EffectKind::Chase);
        p.width = 0.25;
        let a = sample(&p, 0.0, 0, 4).intensity.unwrap();
        let b = sample(&p, 0.0, 2, 4).intensity.unwrap();
        assert!(a > 0.9);
        assert!(b < 0.1);
        let c = sample(&p, 0.5, 2, 4).intensity.unwrap();
        assert!(c > 0.9);
    }
}
