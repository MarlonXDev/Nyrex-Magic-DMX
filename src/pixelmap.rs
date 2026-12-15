use crate::model::{PixelMapParams, PixelPattern};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub struct Img {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 3]>,
}

enum Slot {
    Loading,
    Ready(Arc<Img>),
    Failed,
}

fn cache() -> &'static Mutex<HashMap<String, Slot>> {
    static C: OnceLock<Mutex<HashMap<String, Slot>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn load_image(path: &str) -> Option<Img> {
    let img = image::open(path).ok()?.to_rgb8();
    let (w0, h0) = (img.width().max(1), img.height().max(1));
    let scale = (256.0 / w0.max(h0) as f32).min(1.0);
    let (w, h) = (((w0 as f32 * scale).round() as u32).max(1), ((h0 as f32 * scale).round() as u32).max(1));
    let small = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
    let px = small.pixels().map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]).collect();
    Some(Img { w: w as usize, h: h as usize, px })
}

pub fn image(path: &str) -> Option<Arc<Img>> {
    if path.is_empty() {
        return None;
    }
    let mut c = cache().lock().ok()?;
    match c.get(path) {
        Some(Slot::Ready(i)) => return Some(i.clone()),
        Some(Slot::Loading) | Some(Slot::Failed) => return None,
        None => {}
    }
    c.insert(path.to_string(), Slot::Loading);
    let p = path.to_string();
    let _ = std::thread::Builder::new().name("pixmap-image".into()).spawn(move || {
        let r = std::panic::catch_unwind(|| load_image(&p)).ok().flatten();
        if let Ok(mut c) = cache().lock() {
            c.insert(p, r.map(|i| Slot::Ready(Arc::new(i))).unwrap_or(Slot::Failed));
        }
    });
    None
}

pub fn image_failed(path: &str) -> bool {
    cache().lock().map(|c| matches!(c.get(path), Some(Slot::Failed))).unwrap_or(false)
}

pub fn forget_image(path: &str) {
    if let Ok(mut c) = cache().lock() {
        c.remove(path);
    }
}

fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn c3(c: [u8; 3]) -> [f32; 3] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}

fn hash(a: u64, b: u64) -> f32 {
    crate::effects::hash(a, b)
}

pub fn phase(p: &PixelMapParams, t: f64, beat: f64) -> f64 {
    if p.bpm_sync {
        beat / p.beats.max(0.0625) as f64
    } else {
        t * p.speed as f64
    }
}

pub fn sample(p: &PixelMapParams, col: usize, row: usize, ph: f64, img: Option<&Img>) -> [f32; 3] {
    let cols = p.cols.max(1) as f32;
    let rows = p.rows.max(1) as f32;
    let x = (col as f32 + 0.5) / cols;
    let y = (row as f32 + 0.5) / rows;
    let ang = p.angle.to_radians();
    let (ca, sa) = (ang.cos(), ang.sin());
    let d = (x - 0.5) * ca + (y - 0.5) * sa + 0.5;
    let ph = (if p.reverse { -ph } else { ph }) as f32;
    let scale = p.scale.max(0.05);
    let a = c3(p.color_a);
    let b = c3(p.color_b);
    let cell = (row as u64) << 16 | col as u64;
    match p.pattern {
        PixelPattern::Rainbow => hsv(d * scale - ph, 1.0, 1.0),
        PixelPattern::Gradient => {
            let k = ((d * scale - ph).rem_euclid(1.0) * 2.0 - 1.0).abs();
            mix(a, b, k)
        }
        PixelPattern::Wave => {
            let s = 0.5 + 0.5 * ((d * scale - ph) * std::f32::consts::TAU).sin();
            mix(b, a, s)
        }
        PixelPattern::Rings => {
            let r = ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt() * 2.0;
            let s = 0.5 + 0.5 * ((r * scale * 2.0 - ph) * std::f32::consts::TAU).sin();
            mix(b, a, s)
        }
        PixelPattern::Plasma => {
            let (xs, ys) = (x * scale * 4.0, y * scale * 4.0);
            let v = (xs + ph * 3.0).sin()
                + (ys * 1.3 - ph * 2.0).sin()
                + ((xs + ys) * 0.7 + ph).sin()
                + ((xs * xs + ys * ys).sqrt() * 1.5 - ph * 2.5).sin();
            hsv(v / 8.0 + ph * 0.2, 1.0, 1.0)
        }
        PixelPattern::Bar => {
            let pos = ph.rem_euclid(1.0) * 1.4 - 0.2;
            let w = (0.12 / scale).max(0.01);
            let k = (1.0 - (d - pos).abs() / w).max(0.0);
            mix(b, a, k)
        }
        PixelPattern::Sparkle => {
            let tick = (ph * 12.0).floor() as u64;
            let r = hash(cell, tick);
            let density = (0.08 * scale).clamp(0.01, 0.9);
            if r < density {
                let k = 1.0 - (ph * 12.0).fract();
                mix(b, a, k)
            } else {
                b
            }
        }
        PixelPattern::Rain => {
            let speed_k = 0.7 + hash(col as u64, 77) * 0.6;
            let off = hash(col as u64, 991);
            let head = (ph * speed_k + off).rem_euclid(1.0) * 1.5 - 0.25;
            let tail = (0.35 / scale).max(0.05);
            let dist = head - y;
            let k = if (0.0..=tail).contains(&dist) { 1.0 - dist / tail } else { 0.0 };
            mix(b, a, k)
        }
        PixelPattern::Fire => {
            let n1 = hash(cell, (ph * 9.0).floor() as u64);
            let n2 = hash(cell, (ph * 9.0).floor() as u64 + 1);
            let n = n1 + (n2 - n1) * (ph * 9.0).fract();
            let heat = ((1.0 - y) * 1.15 - 0.25 + n * 0.55).clamp(0.0, 1.0);
            [heat.min(1.0), (heat * heat * 0.75).min(1.0), (heat.powi(4) * 0.25).min(1.0)]
        }
        PixelPattern::Image => match img {
            Some(im) => {
                let u = (x / scale.max(0.05) + ph * ca).rem_euclid(1.0);
                let v = (y / scale.max(0.05) + ph * sa).rem_euclid(1.0);
                let ix = ((u * im.w as f32) as usize).min(im.w - 1);
                let iy = ((v * im.h as f32) as usize).min(im.h - 1);
                im.px[iy * im.w + ix]
            }
            None => [0.0; 3],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_stay_in_range() {
        let mut p = PixelMapParams::default();
        p.cols = 8;
        p.rows = 4;
        for pat in PixelPattern::ALL {
            p.pattern = pat;
            for t in [0.0, 0.37, 1.9, 12.5] {
                for r in 0..4 {
                    for c in 0..8 {
                        let v = sample(&p, c, r, t, None);
                        assert!(v.iter().all(|x| (0.0..=1.0001).contains(x) && x.is_finite()), "{pat:?} {v:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn rainbow_differs_across_grid() {
        let mut p = PixelMapParams::default();
        p.cols = 6;
        p.rows = 1;
        p.pattern = PixelPattern::Rainbow;
        assert_ne!(sample(&p, 0, 0, 0.0, None), sample(&p, 3, 0, 0.0, None));
    }
}
