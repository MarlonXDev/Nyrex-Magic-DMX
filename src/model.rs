use crate::fixtures::{ChannelDef, ChannelKind};
use serde::{Deserialize, Serialize};

pub const FORMAT_ID: &str = "nyrex-magic-dmx";
pub const FORMAT_VERSION: u32 = 1;
pub const FILE_EXT: &str = "nmdx";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Protocol {
    #[default]
    ArtNet,
    Sacn,
    Osc,
    Loopback,
    Midi,
}

impl Protocol {
    pub const ALL: [Protocol; 5] = [Protocol::ArtNet, Protocol::Sacn, Protocol::Osc, Protocol::Midi, Protocol::Loopback];
    pub fn label(self) -> &'static str {
        match self {
            Protocol::ArtNet => "Art-Net",
            Protocol::Sacn => "E1.31 (sACN)",
            Protocol::Osc => "OSC",
            Protocol::Loopback => "Loopback",
            Protocol::Midi => "MIDI",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutputCfg {
    pub enabled: bool,
    pub protocol: Protocol,
    pub interface: String,
    pub target: String,
    pub port: u16,
    pub universe: u16,
    #[serde(default = "default_priority")]
    pub priority: u8,
    #[serde(default)]
    pub multicast: bool,
    #[serde(default = "default_osc_path")]
    pub osc_path: String,
    #[serde(default)]
    pub midi_device: String,
}

fn default_priority() -> u8 {
    100
}

fn default_osc_path() -> String {
    "/{u}/dmx/{c}".into()
}

impl OutputCfg {
    pub fn artnet_local(universe: u16) -> Self {
        Self {
            enabled: true,
            protocol: Protocol::ArtNet,
            interface: "127.0.0.1".into(),
            target: "127.0.0.1".into(),
            port: 6454,
            universe,
            priority: 100,
            multicast: false,
            osc_path: default_osc_path(),
            midi_device: String::new(),
        }
    }

    pub fn default_for(protocol: Protocol, universe: u16) -> Self {
        let mut o = Self::artnet_local(universe);
        o.protocol = protocol;
        match protocol {
            Protocol::ArtNet => {}
            Protocol::Sacn => {
                o.port = 5568;
                o.universe = universe + 1;
            }
            Protocol::Osc => {
                o.port = 9000 + universe;
            }
            Protocol::Loopback | Protocol::Midi => {
                o.port = 0;
                o.interface.clear();
                o.target.clear();
                if protocol == Protocol::Midi {
                    o.universe = 0;
                }
            }
        }
        o
    }

    pub fn summary(&self) -> String {
        match self.protocol {
            Protocol::ArtNet => format!("Art-Net {} > {}:{}  U{}", self.interface, self.target, self.port, self.universe),
            Protocol::Sacn => {
                if self.multicast {
                    format!("E1.31 {} > multicast  U{}  P{}", self.interface, self.universe, self.priority)
                } else {
                    format!("E1.31 {} > {}  U{}  P{}", self.interface, self.target, self.universe, self.priority)
                }
            }
            Protocol::Osc => format!("OSC > {}:{}  {}", self.target, self.port, self.osc_path),
            Protocol::Loopback => format!("Loopback line {}", self.universe),
            Protocol::Midi => format!("MIDI > {} channel {}", self.midi_device, self.universe + 1),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputCfg {
    pub enabled: bool,
    pub protocol: Protocol,
    pub interface: String,
    pub port: u16,
    pub universe: u16,
    #[serde(default)]
    pub passthrough: bool,
    #[serde(default)]
    pub midi_device: String,
}

impl InputCfg {
    pub fn default_for(protocol: Protocol, universe: u16) -> Self {
        Self {
            enabled: false,
            protocol,
            interface: "0.0.0.0".into(),
            port: match protocol {
                Protocol::ArtNet => 6454,
                Protocol::Sacn => 5568,
                Protocol::Osc => 7700 + universe,
                Protocol::Loopback | Protocol::Midi => 0,
            },
            universe: if protocol == Protocol::Midi { 0 } else { universe },
            passthrough: false,
            midi_device: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Universe {
    pub name: String,
    pub outputs: Vec<OutputCfg>,
    #[serde(default)]
    pub input: Option<InputCfg>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fixture {
    pub id: u32,
    pub name: String,
    pub manufacturer: String,
    pub model: String,
    pub mode: String,
    pub universe: usize,
    pub address: u16,
    pub channels: Vec<ChannelDef>,
}

impl Fixture {
    pub fn end_address(&self) -> u16 {
        self.address + self.channels.len() as u16 - 1
    }

    pub fn find(&self, kind: ChannelKind) -> Option<usize> {
        self.channels.iter().position(|c| c.kind == kind)
    }

    pub fn has(&self, kind: ChannelKind) -> bool {
        self.find(kind).is_some()
    }

    pub fn category(&self) -> FixtureCategory {
        let name = format!("{} {}", self.manufacturer, self.model).to_lowercase();
        if self.has(ChannelKind::Pan) || self.has(ChannelKind::Tilt) {
            FixtureCategory::Moving
        } else if self.has(ChannelKind::Red) && self.has(ChannelKind::Green) && self.has(ChannelKind::Blue) {
            FixtureCategory::Color
        } else if name.contains("laser") || name.contains("fog") || name.contains("haze") || name.contains("smoke") {
            FixtureCategory::Effect
        } else if self.has(ChannelKind::Shutter) || name.contains("strob") {
            FixtureCategory::Strobe
        } else if self.has(ChannelKind::Dimmer) && self.channels.len() <= 2 {
            FixtureCategory::Dimmer
        } else {
            FixtureCategory::Other
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FixtureCategory {
    Moving,
    Color,
    Dimmer,
    Strobe,
    Effect,
    Other,
}

impl FixtureCategory {
    pub const ALL: [FixtureCategory; 6] = [
        FixtureCategory::Moving,
        FixtureCategory::Color,
        FixtureCategory::Dimmer,
        FixtureCategory::Strobe,
        FixtureCategory::Effect,
        FixtureCategory::Other,
    ];
    pub fn key(self) -> &'static str {
        match self {
            FixtureCategory::Moving => "cat.moving",
            FixtureCategory::Color => "cat.color",
            FixtureCategory::Dimmer => "cat.dimmer",
            FixtureCategory::Strobe => "cat.strobe",
            FixtureCategory::Effect => "cat.effect",
            FixtureCategory::Other => "cat.other",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            FixtureCategory::Moving => [80, 150, 230],
            FixtureCategory::Color => [200, 90, 220],
            FixtureCategory::Dimmer => [220, 220, 220],
            FixtureCategory::Strobe => [230, 200, 70],
            FixtureCategory::Effect => [90, 200, 150],
            FixtureCategory::Other => [140, 140, 148],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneValue {
    pub fixture: u32,
    pub channel: u16,
    pub value: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RunOrder {
    #[default]
    Loop,
    PingPong,
    SingleShot,
    Random,
}

impl RunOrder {
    pub const ALL: [RunOrder; 4] = [RunOrder::Loop, RunOrder::PingPong, RunOrder::SingleShot, RunOrder::Random];
    pub fn key(self) -> &'static str {
        match self {
            RunOrder::Loop => "order.loop",
            RunOrder::PingPong => "order.pingpong",
            RunOrder::SingleShot => "order.single",
            RunOrder::Random => "order.random",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChaserStep {
    pub function: u32,
    pub fade: f32,
    pub hold: f32,
    #[serde(default)]
    pub note: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub go: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EffectKind {
    #[default]
    Pulse,
    Saw,
    RampDown,
    Blink,
    Strobe,
    Chase,
    BounceChase,
    Flicker,
    Sparkle,
    Fire,
    Lightning,
    Breathe,
    Rainbow,
    ColorFade,
    ColorChase,
    Police,
    ColorStrobe,
    RandomColor,
    Circle,
    Eight,
    LineHorizontal,
    LineVertical,
    Square,
    Diamond,
    Fan,
    RandomMove,
    Ballyhoo,
    Wave,
    PanSweep,
    TiltSweep,
    Spiral,
    Cross,
    Pendulum,
    Flower,
    Triangle,
    Star,
    Lissajous,
    Scissor,
    TiltFan,
    Bounce,
    Heartbeat,
    RandomStrobe,
    Alternate,
    ColorSparkle,
    Scanner,
    StrobeBurst,
    Riser,
    CenterOut,
    OddEven,
    GradientWave,
    RainbowStrobe,
    ColorBounce,
    Chaos,
    CircleFan,
    Swing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectGroup {
    Intensity,
    Color,
    Movement,
}

impl EffectKind {
    pub const ALL: [EffectKind; 55] = [
        EffectKind::Pulse,
        EffectKind::Saw,
        EffectKind::RampDown,
        EffectKind::Blink,
        EffectKind::Strobe,
        EffectKind::Chase,
        EffectKind::BounceChase,
        EffectKind::Flicker,
        EffectKind::Sparkle,
        EffectKind::Fire,
        EffectKind::Lightning,
        EffectKind::Breathe,
        EffectKind::Heartbeat,
        EffectKind::RandomStrobe,
        EffectKind::Scanner,
        EffectKind::StrobeBurst,
        EffectKind::Riser,
        EffectKind::CenterOut,
        EffectKind::OddEven,
        EffectKind::Rainbow,
        EffectKind::ColorFade,
        EffectKind::ColorChase,
        EffectKind::Police,
        EffectKind::ColorStrobe,
        EffectKind::RandomColor,
        EffectKind::Alternate,
        EffectKind::ColorSparkle,
        EffectKind::GradientWave,
        EffectKind::RainbowStrobe,
        EffectKind::ColorBounce,
        EffectKind::Circle,
        EffectKind::Eight,
        EffectKind::LineHorizontal,
        EffectKind::LineVertical,
        EffectKind::Square,
        EffectKind::Diamond,
        EffectKind::Fan,
        EffectKind::RandomMove,
        EffectKind::Ballyhoo,
        EffectKind::Wave,
        EffectKind::PanSweep,
        EffectKind::TiltSweep,
        EffectKind::Spiral,
        EffectKind::Cross,
        EffectKind::Pendulum,
        EffectKind::Flower,
        EffectKind::Triangle,
        EffectKind::Star,
        EffectKind::Lissajous,
        EffectKind::Scissor,
        EffectKind::TiltFan,
        EffectKind::Bounce,
        EffectKind::Chaos,
        EffectKind::CircleFan,
        EffectKind::Swing,
    ];

    pub fn group(self) -> EffectGroup {
        use EffectKind::*;
        match self {
            Pulse | Saw | RampDown | Blink | Strobe | Chase | BounceChase | Flicker | Sparkle | Fire | Lightning | Breathe | Heartbeat
            | RandomStrobe | Scanner | StrobeBurst | Riser | CenterOut | OddEven => EffectGroup::Intensity,
            Rainbow | ColorFade | ColorChase | Police | ColorStrobe | RandomColor | Alternate | ColorSparkle | GradientWave
            | RainbowStrobe | ColorBounce => EffectGroup::Color,
            _ => EffectGroup::Movement,
        }
    }

    pub fn key(self) -> &'static str {
        use EffectKind::*;
        match self {
            Pulse => "fx.pulse",
            Saw => "fx.saw",
            RampDown => "fx.ramp_down",
            Blink => "fx.blink",
            Strobe => "fx.strobe",
            Chase => "fx.chase",
            BounceChase => "fx.bounce_chase",
            Flicker => "fx.flicker",
            Sparkle => "fx.sparkle",
            Fire => "fx.fire",
            Lightning => "fx.lightning",
            Breathe => "fx.breathe",
            Rainbow => "fx.rainbow",
            ColorFade => "fx.color_fade",
            ColorChase => "fx.color_chase",
            Police => "fx.police",
            ColorStrobe => "fx.color_strobe",
            RandomColor => "fx.random_color",
            Circle => "fx.circle",
            Eight => "fx.eight",
            LineHorizontal => "fx.line_h",
            LineVertical => "fx.line_v",
            Square => "fx.square",
            Diamond => "fx.diamond",
            Fan => "fx.fan",
            RandomMove => "fx.random_move",
            Ballyhoo => "fx.ballyhoo",
            Wave => "fx.wave",
            PanSweep => "fx.pan_sweep",
            TiltSweep => "fx.tilt_sweep",
            Spiral => "fx.spiral",
            Cross => "fx.cross",
            Pendulum => "fx.pendulum",
            Flower => "fx.flower",
            Triangle => "fx.triangle",
            Star => "fx.star",
            Lissajous => "fx.lissajous",
            Scissor => "fx.scissor",
            TiltFan => "fx.tilt_fan",
            Bounce => "fx.bounce",
            Heartbeat => "fx.heartbeat",
            RandomStrobe => "fx.random_strobe",
            Alternate => "fx.alternate",
            ColorSparkle => "fx.color_sparkle",
            Scanner => "fx.scanner",
            StrobeBurst => "fx.strobe_burst",
            Riser => "fx.riser",
            CenterOut => "fx.center_out",
            OddEven => "fx.odd_even",
            GradientWave => "fx.gradient_wave",
            RainbowStrobe => "fx.rainbow_strobe",
            ColorBounce => "fx.color_bounce",
            Chaos => "fx.chaos",
            CircleFan => "fx.circle_fan",
            Swing => "fx.swing",
        }
    }

    pub fn default_speed(self) -> f32 {
        use EffectKind::*;
        match self {
            Strobe | ColorStrobe => 8.0,
            RandomStrobe => 1.5,
            Scanner => 0.5,
            StrobeBurst => 0.5,
            Riser => 0.125,
            CenterOut | OddEven | ColorBounce => 1.0,
            GradientWave => 0.25,
            RainbowStrobe => 1.0,
            Chaos => 1.2,
            CircleFan => 0.25,
            Swing => 0.35,
            Heartbeat => 1.0,
            Alternate => 1.0,
            ColorSparkle => 4.0,
            Ballyhoo => 0.4,
            Bounce => 0.8,
            Wave | PanSweep | TiltSweep | Cross | Pendulum | Scissor | TiltFan => 0.3,
            Spiral | Flower | Triangle | Star | Lissajous => 0.15,
            Flicker | Sparkle | Fire => 6.0,
            Lightning => 0.5,
            Breathe => 0.25,
            Rainbow | ColorFade => 0.2,
            Circle | Eight | LineHorizontal | LineVertical | Square | Diamond | Fan | RandomMove => 0.25,
            _ => 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EffectParams {
    pub kind: EffectKind,
    pub fixtures: Vec<u32>,
    pub speed: f32,
    #[serde(default)]
    pub bpm_sync: bool,
    #[serde(default = "one")]
    pub beats: f32,
    pub spread: f32,
    #[serde(default)]
    pub reverse: bool,
    pub size: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub color_a: [u8; 3],
    pub color_b: [u8; 3],
    #[serde(default = "one")]
    pub width: f32,
    #[serde(default = "yes")]
    pub open_dimmer: bool,
    #[serde(default)]
    pub use_white: bool,
}

fn one() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

impl EffectParams {
    pub fn new(kind: EffectKind) -> Self {
        Self {
            kind,
            fixtures: Vec::new(),
            speed: kind.default_speed(),
            bpm_sync: false,
            beats: 4.0,
            spread: 1.0,
            reverse: false,
            size: 0.5,
            center_x: 0.5,
            center_y: 0.5,
            color_a: if kind.group() == EffectGroup::Intensity { [255, 255, 255] } else { [255, 40, 160] },
            color_b: [30, 120, 255],
            width: 0.3,
            open_dimmer: true,
            use_white: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum FunctionBody {
    Scene {
        values: Vec<SceneValue>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        palettes: Vec<u32>,
    },
    Chaser {
        steps: Vec<ChaserStep>,
        order: RunOrder,
        #[serde(default)]
        bpm_mode: bool,
    },
    Effect(EffectParams),
    Collection {
        members: Vec<u32>,
    },
    PixelMap(PixelMapParams),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PixelPattern {
    #[default]
    Rainbow,
    Gradient,
    Wave,
    Rings,
    Plasma,
    Bar,
    Sparkle,
    Rain,
    Fire,
    Image,
}

impl PixelPattern {
    pub const ALL: [PixelPattern; 10] = [
        PixelPattern::Rainbow,
        PixelPattern::Gradient,
        PixelPattern::Wave,
        PixelPattern::Rings,
        PixelPattern::Plasma,
        PixelPattern::Bar,
        PixelPattern::Sparkle,
        PixelPattern::Rain,
        PixelPattern::Fire,
        PixelPattern::Image,
    ];
    pub fn key(self) -> &'static str {
        match self {
            PixelPattern::Rainbow => "px.rainbow",
            PixelPattern::Gradient => "px.gradient",
            PixelPattern::Wave => "px.wave",
            PixelPattern::Rings => "px.rings",
            PixelPattern::Plasma => "px.plasma",
            PixelPattern::Bar => "px.bar",
            PixelPattern::Sparkle => "px.sparkle",
            PixelPattern::Rain => "px.rain",
            PixelPattern::Fire => "px.fire",
            PixelPattern::Image => "px.image",
        }
    }
    pub fn uses_colors(self) -> bool {
        !matches!(self, PixelPattern::Rainbow | PixelPattern::Plasma | PixelPattern::Fire | PixelPattern::Image)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PixelMapParams {
    pub cols: u16,
    pub rows: u16,
    pub cells: Vec<Option<u32>>,
    pub pattern: PixelPattern,
    pub speed: f32,
    #[serde(default)]
    pub bpm_sync: bool,
    #[serde(default = "four_f")]
    pub beats: f32,
    pub color_a: [u8; 3],
    pub color_b: [u8; 3],
    #[serde(default)]
    pub angle: f32,
    #[serde(default = "one_f")]
    pub scale: f32,
    #[serde(default)]
    pub reverse: bool,
    #[serde(default)]
    pub image: String,
    #[serde(default = "yes")]
    pub open_dimmer: bool,
    #[serde(default)]
    pub use_white: bool,
}

fn four_f() -> f32 {
    4.0
}

impl Default for PixelMapParams {
    fn default() -> Self {
        Self {
            cols: 8,
            rows: 1,
            cells: vec![None; 8],
            pattern: PixelPattern::Rainbow,
            speed: 0.25,
            bpm_sync: false,
            beats: 4.0,
            color_a: [255, 40, 0],
            color_b: [0, 0, 60],
            angle: 0.0,
            scale: 1.0,
            reverse: false,
            image: String::new(),
            open_dimmer: true,
            use_white: false,
        }
    }
}

impl PixelMapParams {
    pub fn cell(&self, col: usize, row: usize) -> Option<u32> {
        self.cells.get(row * self.cols as usize + col).copied().flatten()
    }
    pub fn resize(&mut self, cols: u16, rows: u16) {
        let (oc, or) = (self.cols as usize, self.rows as usize);
        let mut cells = vec![None; cols as usize * rows as usize];
        for r in 0..(rows as usize).min(or) {
            for c in 0..(cols as usize).min(oc) {
                cells[r * cols as usize + c] = self.cells.get(r * oc + c).copied().flatten();
            }
        }
        self.cols = cols;
        self.rows = rows;
        self.cells = cells;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionType {
    Scene,
    Chaser,
    Effect,
    Collection,
    PixelMap,
}

impl FunctionType {
    pub const ALL: [FunctionType; 5] =
        [FunctionType::Scene, FunctionType::Chaser, FunctionType::Effect, FunctionType::PixelMap, FunctionType::Collection];
    pub fn key(self) -> &'static str {
        match self {
            FunctionType::Scene => "ftype.scene",
            FunctionType::Chaser => "ftype.chaser",
            FunctionType::Effect => "ftype.effect",
            FunctionType::Collection => "ftype.collection",
            FunctionType::PixelMap => "ftype.pixelmap",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            FunctionType::Scene => "SC",
            FunctionType::Chaser => "CH",
            FunctionType::Effect => "FX",
            FunctionType::Collection => "CO",
            FunctionType::PixelMap => "PX",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Function {
    pub id: u32,
    pub name: String,
    pub fade_in: f32,
    pub fade_out: f32,
    pub body: FunctionBody,
}

impl Function {
    pub fn ftype(&self) -> FunctionType {
        match self.body {
            FunctionBody::Scene { .. } => FunctionType::Scene,
            FunctionBody::Chaser { .. } => FunctionType::Chaser,
            FunctionBody::Effect(_) => FunctionType::Effect,
            FunctionBody::Collection { .. } => FunctionType::Collection,
            FunctionBody::PixelMap(_) => FunctionType::PixelMap,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Hotkey {
    pub key: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
}

impl Hotkey {
    pub fn label(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str("Ctrl+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        if self.shift {
            s.push_str("Shift+");
        }
        s.push_str(&self.key);
        s
    }

    pub fn parse(text: &str) -> Option<Hotkey> {
        let mut h = Hotkey::default();
        for part in text.split('+').map(|p| p.trim()).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "meta" => h.ctrl = true,
                "shift" => h.shift = true,
                "alt" => h.alt = true,
                _ => {
                    let k = egui::Key::from_name(part).or_else(|| egui::Key::from_name(&part.to_ascii_uppercase()))?;
                    h.key = k.name().to_string();
                }
            }
        }
        if h.key.is_empty() {
            None
        } else {
            Some(h)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ExtInput {
    Osc(String),
    Dmx { universe: usize, channel: u16 },
    Midi { channel: u8, kind: MidiKind, number: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MidiKind {
    Note,
    Cc,
}

impl ExtInput {
    pub fn label(&self) -> String {
        match self {
            ExtInput::Osc(p) => format!("OSC {p}"),
            ExtInput::Dmx { universe, channel } => format!("DMX U{} Ch{}", universe + 1, channel),
            ExtInput::Midi { channel, kind: MidiKind::Note, number } => format!("MIDI Ch{} Note {number}", channel + 1),
            ExtInput::Midi { channel, kind: MidiKind::Cc, number } => format!("MIDI Ch{} CC {number}", channel + 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ButtonAction {
    #[default]
    Toggle,
    Flash,
    Blackout,
    StopAll,
    TapTempo,
    NextStep,
    PrevStep,
}

impl ButtonAction {
    pub const ALL: [ButtonAction; 7] = [
        ButtonAction::Toggle,
        ButtonAction::Flash,
        ButtonAction::Blackout,
        ButtonAction::StopAll,
        ButtonAction::TapTempo,
        ButtonAction::NextStep,
        ButtonAction::PrevStep,
    ];
    pub fn key(self) -> &'static str {
        match self {
            ButtonAction::Toggle => "action.toggle",
            ButtonAction::Flash => "action.flash",
            ButtonAction::Blackout => "action.blackout",
            ButtonAction::StopAll => "action.stop_all",
            ButtonAction::TapTempo => "action.tap",
            ButtonAction::NextStep => "action.next",
            ButtonAction::PrevStep => "action.prev",
        }
    }
    pub fn needs_function(self) -> bool {
        matches!(self, ButtonAction::Toggle | ButtonAction::Flash | ButtonAction::NextStep | ButtonAction::PrevStep)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SliderMode {
    Level { channels: Vec<(u32, u16)> },
    Playback { function: Option<u32> },
    GrandMaster,
    Bpm,
    EffectSpeed { function: Option<u32> },
}

impl SliderMode {
    pub fn key(&self) -> &'static str {
        match self {
            SliderMode::Level { .. } => "slider.level",
            SliderMode::Playback { .. } => "slider.playback",
            SliderMode::GrandMaster => "slider.gm",
            SliderMode::Bpm => "slider.bpm",
            SliderMode::EffectSpeed { .. } => "slider.speed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WidgetKind {
    Button {
        action: ButtonAction,
        function: Option<u32>,
    },
    Slider {
        mode: SliderMode,
        value: u8,
    },
    XyPad {
        fixtures: Vec<u32>,
        x: f32,
        y: f32,
        #[serde(default)]
        spread: f32,
        #[serde(default)]
        spots: Vec<[f32; 2]>,
    },
    ColorPicker {
        fixtures: Vec<u32>,
        color: [u8; 3],
    },
    CueList {
        chaser: Option<u32>,
    },
    Label,
    Preset {
        fixtures: Vec<u32>,
        preset: PresetKind,
    },
    SpeedDial,
    Clock {
        mode: ClockMode,
        #[serde(default)]
        seconds: u32,
    },
    Frame {
        #[serde(default)]
        solo: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ClockMode {
    #[default]
    Time,
    Stopwatch,
    Countdown,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum PresetKind {
    Level(u8),
    Color([u8; 3]),
    Position(f32, f32),
    Palette { id: u32, group: u8 },
}

impl PresetKind {
    pub fn group(&self) -> u8 {
        match self {
            PresetKind::Level(_) => 0,
            PresetKind::Color(_) => 1,
            PresetKind::Position(..) => 2,
            PresetKind::Palette { group, .. } => *group,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PaletteKind {
    Intensity,
    #[default]
    Color,
    Position,
    Beam,
}

impl PaletteKind {
    pub const ALL: [PaletteKind; 4] = [PaletteKind::Color, PaletteKind::Position, PaletteKind::Beam, PaletteKind::Intensity];
    pub fn key(self) -> &'static str {
        match self {
            PaletteKind::Intensity => "pal.intensity",
            PaletteKind::Color => "pal.color",
            PaletteKind::Position => "pal.position",
            PaletteKind::Beam => "pal.beam",
        }
    }
    pub fn group(self) -> u8 {
        match self {
            PaletteKind::Intensity => 0,
            PaletteKind::Color => 1,
            PaletteKind::Position => 2,
            PaletteKind::Beam => 3,
        }
    }
    pub fn includes(self, k: ChannelKind) -> bool {
        use ChannelKind as C;
        match self {
            PaletteKind::Intensity => k == C::Dimmer,
            PaletteKind::Color => {
                matches!(
                    k,
                    C::Red | C::Green | C::Blue | C::White | C::Amber | C::Uv | C::Lime | C::Cyan | C::Magenta | C::Yellow | C::ColorWheel
                )
            }
            PaletteKind::Position => matches!(k, C::Pan | C::PanFine | C::Tilt | C::TiltFine),
            PaletteKind::Beam => matches!(k, C::Shutter | C::Gobo | C::Prism | C::Beam | C::Effect),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub id: u32,
    pub name: String,
    pub kind: PaletteKind,
    pub values: Vec<SceneValue>,
}

impl WidgetKind {
    pub fn key(&self) -> &'static str {
        match self {
            WidgetKind::Button { .. } => "widget.button",
            WidgetKind::Slider { .. } => "widget.slider",
            WidgetKind::XyPad { .. } => "widget.xypad",
            WidgetKind::ColorPicker { .. } => "widget.color",
            WidgetKind::CueList { .. } => "widget.cuelist",
            WidgetKind::Label => "widget.label",
            WidgetKind::Preset { .. } => "widget.preset",
            WidgetKind::SpeedDial => "widget.speed",
            WidgetKind::Clock { .. } => "widget.clock",
            WidgetKind::Frame { .. } => "widget.frame",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Widget {
    pub id: u32,
    pub caption: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub hotkey: Option<Hotkey>,
    #[serde(default)]
    pub input: Option<ExtInput>,
    pub kind: WidgetKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConsolePage {
    pub name: String,
    pub widgets: Vec<Widget>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VirtualConsole {
    pub pages: Vec<ConsolePage>,
    #[serde(default = "grid")]
    pub grid: f32,
}

fn grid() -> f32 {
    10.0
}

impl Default for VirtualConsole {
    fn default() -> Self {
        Self { pages: vec![ConsolePage { name: "Page 1".into(), widgets: Vec::new() }], grid: 10.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GlobalAction {
    #[default]
    Blackout,
    StopAll,
    TapTempo,
    NextPage,
    PrevPage,
    GrandMasterUp,
    GrandMasterDown,
    GrandMasterFull,
    GrandMasterOff,
    BpmUp,
    BpmDown,
    StopLast,
    ReleaseDesk,
    ToggleEdit,
    Page1,
    Page2,
    Page3,
    Page4,
    Page5,
    TabFixtures,
    TabFunctions,
    TabConsole,
    TabDesk,
    TabIo,
    TabMonitor,
    Fullscreen,
    TabShow,
    TabStage,
    StageWindow,
    CueGo,
    CueBack,
}

impl GlobalAction {
    pub const ALL: [GlobalAction; 31] = [
        GlobalAction::CueGo,
        GlobalAction::CueBack,
        GlobalAction::Blackout,
        GlobalAction::StopAll,
        GlobalAction::StopLast,
        GlobalAction::TapTempo,
        GlobalAction::BpmUp,
        GlobalAction::BpmDown,
        GlobalAction::GrandMasterUp,
        GlobalAction::GrandMasterDown,
        GlobalAction::GrandMasterFull,
        GlobalAction::GrandMasterOff,
        GlobalAction::ReleaseDesk,
        GlobalAction::NextPage,
        GlobalAction::PrevPage,
        GlobalAction::Page1,
        GlobalAction::Page2,
        GlobalAction::Page3,
        GlobalAction::Page4,
        GlobalAction::Page5,
        GlobalAction::ToggleEdit,
        GlobalAction::TabFixtures,
        GlobalAction::TabFunctions,
        GlobalAction::TabConsole,
        GlobalAction::TabDesk,
        GlobalAction::TabIo,
        GlobalAction::TabMonitor,
        GlobalAction::TabShow,
        GlobalAction::TabStage,
        GlobalAction::StageWindow,
        GlobalAction::Fullscreen,
    ];
    pub fn key(self) -> &'static str {
        use GlobalAction::*;
        match self {
            Blackout => "action.blackout",
            StopAll => "action.stop_all",
            TapTempo => "action.tap",
            NextPage => "action.next_page",
            PrevPage => "action.prev_page",
            GrandMasterUp => "action.gm_up",
            GrandMasterDown => "action.gm_down",
            GrandMasterFull => "action.gm_full",
            GrandMasterOff => "action.gm_off",
            BpmUp => "action.bpm_up",
            BpmDown => "action.bpm_down",
            StopLast => "action.stop_last",
            ReleaseDesk => "action.release_desk",
            ToggleEdit => "action.toggle_edit",
            Page1 => "action.page1",
            Page2 => "action.page2",
            Page3 => "action.page3",
            Page4 => "action.page4",
            Page5 => "action.page5",
            TabFixtures => "action.tab_fixtures",
            TabFunctions => "action.tab_functions",
            TabConsole => "action.tab_console",
            TabDesk => "action.tab_desk",
            TabIo => "action.tab_io",
            TabMonitor => "action.tab_monitor",
            Fullscreen => "action.fullscreen",
            TabShow => "action.tab_show",
            TabStage => "action.tab_stage",
            StageWindow => "action.stage_window",
            CueGo => "action.cue_go",
            CueBack => "action.cue_back",
        }
    }
}

pub fn default_hotkeys() -> Vec<GlobalHotkey> {
    let k = |action: GlobalAction, key: egui::Key, ctrl: bool, shift: bool, alt: bool| GlobalHotkey {
        action,
        hotkey: Hotkey { key: key.name().into(), ctrl, shift, alt },
    };
    use egui::Key as K;
    use GlobalAction::*;
    vec![
        k(CueGo, K::G, true, false, false),
        k(CueBack, K::G, true, true, false),
        k(Blackout, K::B, true, false, false),
        k(StopAll, K::Escape, false, true, false),
        k(StopLast, K::Backspace, true, false, false),
        k(TapTempo, K::T, true, false, false),
        k(BpmUp, K::ArrowUp, false, false, true),
        k(BpmDown, K::ArrowDown, false, false, true),
        k(GrandMasterUp, K::ArrowUp, true, false, false),
        k(GrandMasterDown, K::ArrowDown, true, false, false),
        k(GrandMasterFull, K::Home, true, false, false),
        k(GrandMasterOff, K::End, true, false, false),
        k(ReleaseDesk, K::R, true, false, false),
        k(NextPage, K::PageDown, false, false, false),
        k(PrevPage, K::PageUp, false, false, false),
        k(Page1, K::Num1, true, false, false),
        k(Page2, K::Num2, true, false, false),
        k(Page3, K::Num3, true, false, false),
        k(Page4, K::Num4, true, false, false),
        k(Page5, K::Num5, true, false, false),
        k(ToggleEdit, K::E, true, false, false),
        k(TabFixtures, K::F2, false, false, false),
        k(TabFunctions, K::F3, false, false, false),
        k(TabConsole, K::F4, false, false, false),
        k(TabDesk, K::F5, false, false, false),
        k(TabIo, K::F6, false, false, false),
        k(TabMonitor, K::F7, false, false, false),
        k(TabShow, K::F8, false, false, false),
        k(TabStage, K::F9, false, false, false),
        k(StageWindow, K::F9, false, true, false),
        k(Fullscreen, K::F11, false, false, false),
    ]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlobalHotkey {
    pub action: GlobalAction,
    pub hotkey: Hotkey,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorClip {
    pub color: [u8; 3],
    pub fixtures: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub id: u32,
    pub function: u32,
    pub start: f64,
    pub duration: f64,
    #[serde(default)]
    pub fade_in: f64,
    #[serde(default)]
    pub fade_out: f64,
    #[serde(default)]
    pub color: Option<ColorClip>,
}

impl Clip {
    pub fn end(&self) -> f64 {
        self.start + self.duration
    }

    pub fn level_at(&self, pos: f64) -> f32 {
        if pos < self.start || pos >= self.end() {
            return 0.0;
        }
        let mut l = 1.0f64;
        if self.fade_in > 0.0 {
            l = l.min((pos - self.start) / self.fade_in);
        }
        if self.fade_out > 0.0 {
            l = l.min((self.end() - pos) / self.fade_out);
        }
        l.clamp(0.0, 1.0) as f32
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Track {
    pub name: String,
    #[serde(default)]
    pub mute: bool,
    #[serde(default)]
    pub lock: bool,
    #[serde(default)]
    pub clips: Vec<Clip>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Show {
    pub id: u32,
    pub name: String,
    pub length: f64,
    pub tracks: Vec<Track>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioTrack>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioTrack {
    pub path: String,
    #[serde(default)]
    pub offset: f64,
    #[serde(default = "one_f")]
    pub volume: f32,
    #[serde(default)]
    pub mute: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format: String,
    pub format_version: u32,
    pub name: String,
    pub universes: Vec<Universe>,
    pub fixtures: Vec<Fixture>,
    pub functions: Vec<Function>,
    pub console: VirtualConsole,
    #[serde(default)]
    pub hotkeys: Vec<GlobalHotkey>,
    #[serde(default = "bpm")]
    pub bpm: f32,
    #[serde(default)]
    pub next_id: u32,
    #[serde(default)]
    pub shows: Vec<Show>,
    #[serde(default)]
    pub stage: Stage,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palettes: Vec<Palette>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageModel {
    pub path: String,
    #[serde(default = "one_f")]
    pub scale: f32,
    #[serde(default)]
    pub offset: [f32; 3],
    #[serde(default)]
    pub rotation: f32,
    #[serde(default = "one_f")]
    pub brightness: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageFixture {
    pub fixture: u32,
    pub pos: [f32; 3],
    #[serde(default)]
    pub rot: [f32; 3],
    #[serde(default = "pan_range")]
    pub pan_range: f32,
    #[serde(default = "tilt_range")]
    pub tilt_range: f32,
    #[serde(default = "beam_angle")]
    pub beam: f32,
    #[serde(default)]
    pub hanging: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub invert_pan: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub invert_tilt: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tilt_offset: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<StagePlace>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StagePlace {
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    pub hanging: bool,
    pub invert_pan: bool,
    pub invert_tilt: bool,
    pub tilt_offset: f32,
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

impl StageFixture {
    pub fn at(fixture: u32, pos: [f32; 3]) -> Self {
        Self {
            fixture,
            pos,
            rot: [0.0; 3],
            pan_range: pan_range(),
            tilt_range: tilt_range(),
            beam: beam_angle(),
            hanging: false,
            invert_pan: false,
            invert_tilt: false,
            tilt_offset: 0.0,
            copies: Vec::new(),
        }
    }

    pub fn turn(&self) -> glam::Mat4 {
        use glam::{EulerRot, Mat4};
        let r = Mat4::from_euler(EulerRot::YXZ, self.rot[0].to_radians(), self.rot[1].to_radians(), self.rot[2].to_radians());
        if self.hanging {
            r * Mat4::from_rotation_x(std::f32::consts::PI)
        } else {
            r
        }
    }

    pub fn beam_dir(&self, pan: f32, tilt: f32) -> glam::Vec3 {
        use glam::{Mat4, Vec3};
        let sign = |b: bool| if b { -1.0 } else { 1.0 };
        let pa = ((pan - 0.5) * self.pan_range * sign(self.invert_pan)).to_radians();
        let ta = ((tilt - 0.5) * self.tilt_range * sign(self.invert_tilt) + self.tilt_offset).to_radians();
        let local = Mat4::from_rotation_y(pa).transform_vector3(Mat4::from_rotation_x(ta).transform_vector3(Vec3::Y));
        self.turn().transform_vector3(local)
    }

    pub fn copy_at(&self, p: &StagePlace) -> StageFixture {
        StageFixture {
            pos: p.pos,
            rot: p.rot,
            hanging: p.hanging,
            invert_pan: p.invert_pan,
            invert_tilt: p.invert_tilt,
            tilt_offset: p.tilt_offset,
            copies: Vec::new(),
            ..self.clone()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageCamera {
    pub target: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    #[serde(default)]
    pub model: Option<StageModel>,
    #[serde(default)]
    pub fixtures: Vec<StageFixture>,
    #[serde(default = "haze")]
    pub haze: f32,
    #[serde(default = "yes_b")]
    pub beams: bool,
    #[serde(default = "yes_b")]
    pub floor: bool,
    #[serde(default)]
    pub names: bool,
    #[serde(default)]
    pub camera: Option<StageCamera>,
}

impl Default for Stage {
    fn default() -> Self {
        Self { model: None, fixtures: Vec::new(), haze: haze(), beams: true, floor: true, names: false, camera: None }
    }
}

fn one_f() -> f32 {
    1.0
}
fn yes_b() -> bool {
    true
}
fn haze() -> f32 {
    0.5
}
fn pan_range() -> f32 {
    540.0
}
fn tilt_range() -> f32 {
    270.0
}
fn beam_angle() -> f32 {
    14.0
}

fn bpm() -> f32 {
    128.0
}

impl Default for Project {
    fn default() -> Self {
        let mut universes = Vec::new();
        for i in 0..4u16 {
            let mut out = OutputCfg::artnet_local(i);
            out.enabled = i == 0;
            universes.push(Universe { name: format!("Universe {}", i + 1), outputs: vec![out], input: None });
        }
        Self {
            format: FORMAT_ID.into(),
            format_version: FORMAT_VERSION,
            name: "Untitled".into(),
            universes,
            fixtures: Vec::new(),
            functions: Vec::new(),
            console: VirtualConsole::default(),
            hotkeys: default_hotkeys(),
            bpm: 128.0,
            next_id: 1,
            shows: Vec::new(),
            stage: Stage::default(),
            palettes: Vec::new(),
        }
    }
}

pub const ID_SLOTS: u32 = 64;
const NO_SLOT: u32 = u32::MAX;
static ID_SLOT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(NO_SLOT);

pub fn set_id_slot(slot: Option<u32>) {
    ID_SLOT.store(slot.map(|s| s % ID_SLOTS).unwrap_or(NO_SLOT), std::sync::atomic::Ordering::Relaxed);
}

impl Project {
    pub fn alloc_id(&mut self) -> u32 {
        let max = self
            .fixtures
            .iter()
            .map(|f| f.id)
            .chain(self.functions.iter().map(|f| f.id))
            .chain(self.console.pages.iter().flat_map(|p| p.widgets.iter().map(|w| w.id)))
            .chain(self.shows.iter().map(|s| s.id))
            .chain(self.palettes.iter().map(|p| p.id))
            .chain(self.shows.iter().flat_map(|s| s.tracks.iter().flat_map(|t| t.clips.iter().map(|c| c.id))))
            .max()
            .unwrap_or(0);
        let mut next = self.next_id.max(max + 1);
        let slot = ID_SLOT.load(std::sync::atomic::Ordering::Relaxed);
        if slot != NO_SLOT {
            next += (slot + ID_SLOTS - next % ID_SLOTS) % ID_SLOTS;
        }
        self.next_id = next;
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn fixture(&self, id: u32) -> Option<&Fixture> {
        self.fixtures.iter().find(|f| f.id == id)
    }

    pub fn palette(&self, id: u32) -> Option<&Palette> {
        self.palettes.iter().find(|p| p.id == id)
    }

    pub fn resolve_scene<'a>(&self, values: &'a [SceneValue], palettes: &[u32]) -> std::borrow::Cow<'a, [SceneValue]> {
        if palettes.is_empty() {
            return std::borrow::Cow::Borrowed(values);
        }
        let mut out: Vec<SceneValue> = Vec::new();
        for pid in palettes {
            if let Some(p) = self.palette(*pid) {
                for v in &p.values {
                    out.retain(|o| !(o.fixture == v.fixture && o.channel == v.channel));
                    out.push(v.clone());
                }
            }
        }
        for v in values {
            out.retain(|o| !(o.fixture == v.fixture && o.channel == v.channel));
            out.push(v.clone());
        }
        std::borrow::Cow::Owned(out)
    }

    pub fn palette_swatch(&self, id: u32) -> Option<[u8; 3]> {
        let p = self.palette(id)?;
        if p.kind != PaletteKind::Color {
            return None;
        }
        let fid = p.values.first()?.fixture;
        let f = self.fixture(fid)?;
        let mut rgb = [0u8; 3];
        let mut white = 0u8;
        let mut any = false;
        for v in p.values.iter().filter(|v| v.fixture == fid) {
            let Some(c) = f.channels.get(v.channel as usize) else { continue };
            match c.kind {
                ChannelKind::Red => rgb[0] = v.value,
                ChannelKind::Green => rgb[1] = v.value,
                ChannelKind::Blue => rgb[2] = v.value,
                ChannelKind::White => white = v.value,
                _ => continue,
            }
            any = true;
        }
        if !any {
            return None;
        }
        Some(rgb.map(|c| c.max(white)))
    }

    pub fn function(&self, id: u32) -> Option<&Function> {
        self.functions.iter().find(|f| f.id == id)
    }

    pub fn function_mut(&mut self, id: u32) -> Option<&mut Function> {
        self.functions.iter_mut().find(|f| f.id == id)
    }

    pub fn next_free_address(&self, universe: usize, count: u16) -> Option<u16> {
        let mut used = [false; 513];
        for f in self.fixtures.iter().filter(|f| f.universe == universe) {
            for a in f.address..=f.end_address().min(512) {
                used[a as usize] = true;
            }
        }
        let mut start = 1u16;
        while start as u32 + count as u32 - 1 <= 512 {
            let end = start + count - 1;
            match (start..=end).find(|a| used[*a as usize]) {
                Some(hit) => start = hit + 1,
                None => return Some(start),
            }
        }
        None
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn from_json(text: &str) -> Result<Project, String> {
        let p: Project = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if p.format != FORMAT_ID {
            return Err(format!("not a Nyrex Magic DMX file (format '{}')", p.format));
        }
        if p.format_version > FORMAT_VERSION {
            return Err(format!("file was saved by a newer version (format {}), please update the program", p.format_version));
        }
        Ok(p)
    }
}

#[cfg(test)]
mod palette_tests {
    use super::*;

    #[test]
    fn scene_uses_palette_and_own_values_win() {
        let mut p = Project::default();
        p.palettes.push(Palette {
            id: 7,
            name: "Red".into(),
            kind: PaletteKind::Color,
            values: vec![SceneValue { fixture: 1, channel: 0, value: 255 }, SceneValue { fixture: 1, channel: 1, value: 0 }],
        });
        let own = vec![SceneValue { fixture: 1, channel: 1, value: 40 }, SceneValue { fixture: 1, channel: 3, value: 200 }];
        let r = p.resolve_scene(&own, &[7]);
        let get = |c: u16| r.iter().find(|v| v.fixture == 1 && v.channel == c).map(|v| v.value);
        assert_eq!(get(0), Some(255));
        assert_eq!(get(1), Some(40));
        assert_eq!(get(3), Some(200));
        assert_eq!(r.len(), 3);
        p.palettes[0].values[0].value = 10;
        assert_eq!(p.resolve_scene(&own, &[7]).iter().find(|v| v.channel == 0).map(|v| v.value), Some(10));
        assert!(matches!(p.resolve_scene(&own, &[]), std::borrow::Cow::Borrowed(_)));
    }
}
