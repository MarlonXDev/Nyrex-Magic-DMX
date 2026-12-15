use crate::fixtures::ChannelKind;
use crate::model::*;

pub struct EffectTemplate {
    pub key: &'static str,
    pub kind: EffectKind,
    pub speed: f32,
    pub beats: Option<f32>,
    pub size: f32,
    pub spread: f32,
    pub center_y: f32,
    pub width: f32,
    pub colors: Option<([u8; 3], [u8; 3])>,
}

const fn tpl(key: &'static str, kind: EffectKind, speed: f32, size: f32, spread: f32) -> EffectTemplate {
    EffectTemplate { key, kind, speed, beats: None, size, spread, center_y: 0.5, width: 0.3, colors: None }
}

const fn beat(mut t: EffectTemplate, beats: f32) -> EffectTemplate {
    t.beats = Some(beats);
    t
}

const fn colors(mut t: EffectTemplate, a: [u8; 3], b: [u8; 3]) -> EffectTemplate {
    t.colors = Some((a, b));
    t
}

const fn width(mut t: EffectTemplate, w: f32) -> EffectTemplate {
    t.width = w;
    t
}

const fn high(mut t: EffectTemplate, y: f32) -> EffectTemplate {
    t.center_y = y;
    t
}

use EffectKind as K;

pub const TEMPLATES: &[EffectTemplate] = &[
    tpl("tpl.ballyhoo", K::Ballyhoo, 0.45, 0.9, 0.5),
    tpl("tpl.slow_circle", K::Circle, 0.12, 0.45, 0.0),
    tpl("tpl.circle_wave", K::Circle, 0.25, 0.5, 1.0),
    beat(tpl("tpl.figure_eight", K::Eight, 0.25, 0.7, 0.0), 8.0),
    high(tpl("tpl.audience_sweep", K::PanSweep, 0.25, 0.8, 0.25), 0.35),
    tpl("tpl.tilt_wave", K::Wave, 0.4, 0.6, 1.0),
    tpl("tpl.crossing", K::Cross, 0.3, 0.8, 0.0),
    tpl("tpl.fan", K::Fan, 0.25, 0.9, 0.0),
    tpl("tpl.tilt_fan", K::TiltFan, 0.25, 0.8, 0.0),
    tpl("tpl.spiral", K::Spiral, 0.08, 0.8, 0.0),
    tpl("tpl.flower", K::Flower, 0.1, 0.8, 0.0),
    tpl("tpl.star", K::Star, 0.1, 0.8, 0.0),
    tpl("tpl.pendulum", K::Pendulum, 0.3, 0.8, 0.3),
    beat(tpl("tpl.bounce", K::Bounce, 0.5, 0.6, 0.0), 2.0),
    tpl("tpl.lissajous", K::Lissajous, 0.1, 0.8, 0.25),
    tpl("tpl.scissors", K::Scissor, 0.35, 0.8, 0.0),
    tpl("tpl.search", K::RandomMove, 0.3, 0.7, 1.0),
    tpl("tpl.chaos", K::Chaos, 1.2, 0.9, 1.0),
    tpl("tpl.circle_fan", K::CircleFan, 0.25, 0.8, 0.0),
    tpl("tpl.swing", K::Swing, 0.35, 0.8, 0.3),
    beat(tpl("tpl.ballyhoo_beat", K::Ballyhoo, 1.0, 1.0, 0.5), 4.0),
    beat(high(tpl("tpl.crowd_wave", K::Wave, 1.0, 0.5, 1.0), 0.35), 2.0),
    tpl("tpl.rainbow_wave", K::Rainbow, 0.2, 0.5, 1.0),
    tpl("tpl.rainbow_all", K::Rainbow, 0.08, 0.5, 0.0),
    tpl("tpl.police", K::Police, 1.0, 0.5, 1.0),
    beat(colors(tpl("tpl.red_blue", K::Alternate, 1.0, 0.5, 1.0), [255, 0, 0], [0, 40, 255]), 2.0),
    colors(tpl("tpl.warm_fade", K::ColorFade, 0.2, 0.5, 0.5), [255, 120, 0], [255, 0, 30]),
    colors(tpl("tpl.ocean", K::ColorFade, 0.12, 0.5, 0.6), [0, 220, 255], [0, 30, 255]),
    width(colors(tpl("tpl.color_sparkle", K::ColorSparkle, 4.0, 0.5, 1.0), [255, 255, 255], [80, 0, 255]), 0.2),
    beat(tpl("tpl.chase", K::Chase, 1.0, 0.5, 1.0), 1.0),
    beat(tpl("tpl.bounce_chase", K::BounceChase, 1.0, 0.5, 1.0), 2.0),
    tpl("tpl.strobe", K::Strobe, 10.0, 0.5, 0.0),
    width(tpl("tpl.random_strobe", K::RandomStrobe, 1.5, 0.5, 1.0), 0.25),
    width(tpl("tpl.sparkle", K::Sparkle, 6.0, 0.5, 1.0), 0.15),
    tpl("tpl.breathe", K::Breathe, 0.2, 0.5, 0.0),
    beat(tpl("tpl.heartbeat", K::Heartbeat, 1.0, 0.5, 0.0), 2.0),
    beat(tpl("tpl.pulse_wave", K::Pulse, 1.0, 0.5, 1.0), 2.0),
    tpl("tpl.lightning", K::Lightning, 0.5, 0.5, 1.0),
    tpl("tpl.fire", K::Fire, 6.0, 0.5, 1.0),
    width(tpl("tpl.scanner", K::Scanner, 0.5, 0.5, 1.0), 0.3),
    tpl("tpl.strobe_burst", K::StrobeBurst, 0.5, 0.5, 0.0),
    beat(tpl("tpl.riser", K::Riser, 0.125, 0.5, 0.0), 16.0),
    beat(width(tpl("tpl.center_out", K::CenterOut, 1.0, 0.5, 1.0), 0.35), 1.0),
    beat(tpl("tpl.odd_even", K::OddEven, 1.0, 0.5, 0.0), 1.0),
    colors(tpl("tpl.gradient_wave", K::GradientWave, 0.25, 0.5, 1.0), [255, 0, 160], [0, 160, 255]),
    beat(tpl("tpl.rainbow_strobe", K::RainbowStrobe, 1.0, 0.5, 1.0), 2.0),
    beat(width(colors(tpl("tpl.color_bounce", K::ColorBounce, 1.0, 0.5, 1.0), [255, 255, 255], [120, 0, 255]), 0.3), 1.0),
];

pub fn fitting(project: &Project, group: EffectGroup) -> Vec<u32> {
    project
        .fixtures
        .iter()
        .filter(|f| match group {
            EffectGroup::Movement => f.has(ChannelKind::Pan) || f.has(ChannelKind::Tilt),
            EffectGroup::Color => f.has(ChannelKind::Red) && f.has(ChannelKind::Green) && f.has(ChannelKind::Blue),
            EffectGroup::Intensity => {
                f.has(ChannelKind::Dimmer) || f.has(ChannelKind::Red) || f.has(ChannelKind::White) || f.has(ChannelKind::Shutter)
            }
        })
        .map(|f| f.id)
        .collect()
}

pub fn params(t: &EffectTemplate, project: &Project) -> EffectParams {
    let mut e = EffectParams::new(t.kind);
    e.speed = t.speed;
    e.size = t.size;
    e.spread = t.spread;
    e.center_y = t.center_y;
    e.width = t.width;
    if let Some(b) = t.beats {
        e.bpm_sync = true;
        e.beats = b;
    }
    if let Some((a, b)) = t.colors {
        e.color_a = a;
        e.color_b = b;
    }
    e.fixtures = fitting(project, t.kind.group());
    e
}

pub fn add_effect(project: &mut Project, t: &EffectTemplate, name: String) -> u32 {
    let id = project.alloc_id();
    let e = params(t, project);
    project.functions.push(Function { id, name, fade_in: 0.0, fade_out: 0.0, body: FunctionBody::Effect(e) });
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_have_distinct_keys() {
        let mut keys: Vec<&str> = TEMPLATES.iter().map(|t| t.key).collect();
        keys.sort();
        let n = keys.len();
        keys.dedup();
        assert_eq!(n, keys.len());
    }
}
