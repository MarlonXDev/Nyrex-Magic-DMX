use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ChannelKind {
    Dimmer,
    Red,
    Green,
    Blue,
    White,
    Amber,
    Uv,
    Lime,
    Cyan,
    Magenta,
    Yellow,
    Pan,
    PanFine,
    Tilt,
    TiltFine,
    Speed,
    Shutter,
    ColorWheel,
    Gobo,
    Prism,
    Beam,
    Effect,
    Maintenance,
    #[default]
    Generic,
}

impl ChannelKind {
    pub const ALL: [ChannelKind; 24] = [
        ChannelKind::Dimmer,
        ChannelKind::Red,
        ChannelKind::Green,
        ChannelKind::Blue,
        ChannelKind::White,
        ChannelKind::Amber,
        ChannelKind::Uv,
        ChannelKind::Lime,
        ChannelKind::Cyan,
        ChannelKind::Magenta,
        ChannelKind::Yellow,
        ChannelKind::Pan,
        ChannelKind::PanFine,
        ChannelKind::Tilt,
        ChannelKind::TiltFine,
        ChannelKind::Speed,
        ChannelKind::Shutter,
        ChannelKind::ColorWheel,
        ChannelKind::Gobo,
        ChannelKind::Prism,
        ChannelKind::Beam,
        ChannelKind::Effect,
        ChannelKind::Maintenance,
        ChannelKind::Generic,
    ];

    pub fn is_htp(self) -> bool {
        matches!(
            self,
            ChannelKind::Dimmer
                | ChannelKind::Red
                | ChannelKind::Green
                | ChannelKind::Blue
                | ChannelKind::White
                | ChannelKind::Amber
                | ChannelKind::Uv
                | ChannelKind::Lime
        )
    }

    pub fn key(self) -> &'static str {
        match self {
            ChannelKind::Dimmer => "kind.dimmer",
            ChannelKind::Red => "kind.red",
            ChannelKind::Green => "kind.green",
            ChannelKind::Blue => "kind.blue",
            ChannelKind::White => "kind.white",
            ChannelKind::Amber => "kind.amber",
            ChannelKind::Uv => "kind.uv",
            ChannelKind::Lime => "kind.lime",
            ChannelKind::Cyan => "kind.cyan",
            ChannelKind::Magenta => "kind.magenta",
            ChannelKind::Yellow => "kind.yellow",
            ChannelKind::Pan => "kind.pan",
            ChannelKind::PanFine => "kind.pan_fine",
            ChannelKind::Tilt => "kind.tilt",
            ChannelKind::TiltFine => "kind.tilt_fine",
            ChannelKind::Speed => "kind.speed",
            ChannelKind::Shutter => "kind.shutter",
            ChannelKind::ColorWheel => "kind.color_wheel",
            ChannelKind::Gobo => "kind.gobo",
            ChannelKind::Prism => "kind.prism",
            ChannelKind::Beam => "kind.beam",
            ChannelKind::Effect => "kind.effect",
            ChannelKind::Maintenance => "kind.maintenance",
            ChannelKind::Generic => "kind.generic",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            ChannelKind::Dimmer => "DIM",
            ChannelKind::Red => "R",
            ChannelKind::Green => "G",
            ChannelKind::Blue => "B",
            ChannelKind::White => "W",
            ChannelKind::Amber => "A",
            ChannelKind::Uv => "UV",
            ChannelKind::Lime => "L",
            ChannelKind::Cyan => "C",
            ChannelKind::Magenta => "M",
            ChannelKind::Yellow => "Y",
            ChannelKind::Pan => "PAN",
            ChannelKind::PanFine => "PAN F",
            ChannelKind::Tilt => "TILT",
            ChannelKind::TiltFine => "TILT F",
            ChannelKind::Speed => "SPD",
            ChannelKind::Shutter => "STRB",
            ChannelKind::ColorWheel => "CW",
            ChannelKind::Gobo => "GOBO",
            ChannelKind::Prism => "PRSM",
            ChannelKind::Beam => "BEAM",
            ChannelKind::Effect => "FX",
            ChannelKind::Maintenance => "CTRL",
            ChannelKind::Generic => "",
        }
    }

    pub fn color(self) -> [u8; 3] {
        match self {
            ChannelKind::Dimmer => [230, 230, 230],
            ChannelKind::Red => [235, 70, 70],
            ChannelKind::Green => [70, 205, 100],
            ChannelKind::Blue => [80, 130, 250],
            ChannelKind::White => [245, 245, 235],
            ChannelKind::Amber => [255, 170, 40],
            ChannelKind::Uv => [150, 80, 240],
            ChannelKind::Lime => [190, 240, 60],
            ChannelKind::Cyan => [60, 220, 230],
            ChannelKind::Magenta => [230, 70, 200],
            ChannelKind::Yellow => [240, 220, 60],
            ChannelKind::Pan | ChannelKind::PanFine => [120, 190, 255],
            ChannelKind::Tilt | ChannelKind::TiltFine => [120, 230, 200],
            _ => [150, 155, 165],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Capability {
    pub min: u8,
    pub max: u8,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ChannelDef {
    pub name: String,
    pub kind: ChannelKind,
    #[serde(default)]
    pub default: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<Capability>,
}

impl ChannelDef {
    pub fn new(name: &str, kind: ChannelKind) -> Self {
        Self { name: name.to_string(), kind, default: 0, capabilities: Vec::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FixtureMode {
    pub name: String,
    pub channels: Vec<ChannelDef>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FixtureDef {
    pub manufacturer: String,
    pub model: String,
    #[serde(default)]
    pub kind: String,
    pub modes: Vec<FixtureMode>,
    #[serde(default)]
    pub source: String,
}

#[cfg(test)]
mod file_tests {
    use super::*;

    #[test]
    fn fixture_file_round_trip() {
        let lib = builtin_library();
        let def = lib.iter().find(|d| d.model == "RGB").unwrap();
        let text = fixture_to_text(def).unwrap();
        assert!(text.contains(FIXTURE_FORMAT));
        let back = fixture_from_text(&text).unwrap();
        assert_eq!(back.model, def.model);
        assert_eq!(back.modes.len(), def.modes.len());
        let old = serde_json::to_string(def).unwrap();
        assert!(fixture_from_text(&old).is_ok());
        assert!(fixture_from_text("{\"format\":\"nyrex-magic-dmx\",\"manufacturer\":\"a\",\"model\":\"b\",\"modes\":[]}").is_err());
    }
}

pub const FIXTURE_EXT: &str = "nmdxf";
pub const FIXTURE_FORMAT: &str = "nyrex-magic-dmx-fixture";

#[derive(Serialize, Deserialize)]
struct FixtureFile {
    format: String,
    format_version: u32,
    #[serde(flatten)]
    def: FixtureDef,
}

pub fn fixture_to_text(def: &FixtureDef) -> Result<String, String> {
    let f = FixtureFile { format: FIXTURE_FORMAT.into(), format_version: 1, def: def.clone() };
    serde_json::to_string_pretty(&f).map_err(|e| e.to_string())
}

pub fn fixture_from_text(text: &str) -> Result<FixtureDef, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if let Some(f) = v.get("format").and_then(|f| f.as_str()) {
        if f != FIXTURE_FORMAT {
            return Err(format!("not a fixture file ({f})"));
        }
    }
    let def: FixtureDef = serde_json::from_value(v).map_err(|e| e.to_string())?;
    if def.modes.is_empty() {
        return Err("the fixture has no mode".into());
    }
    Ok(def)
}

impl FixtureDef {
    pub fn key(&self) -> String {
        format!("{} / {}", self.manufacturer, self.model)
    }
}

fn mode(name: &str, chans: &[(&str, ChannelKind)]) -> FixtureMode {
    FixtureMode { name: name.to_string(), channels: chans.iter().map(|(n, k)| ChannelDef::new(n, *k)).collect() }
}

fn def(model: &str, kind: &str, modes: Vec<FixtureMode>) -> FixtureDef {
    FixtureDef { manufacturer: "Generic".into(), model: model.into(), kind: kind.into(), modes, source: "builtin".into() }
}

pub fn builtin_library() -> Vec<FixtureDef> {
    use ChannelKind::*;
    let mut v = vec![
        def("Dimmer", "Dimmer", vec![mode("1 Channel", &[("Dimmer", Dimmer)])]),
        def(
            "RGB",
            "LED",
            vec![
                mode("3 Channel", &[("Red", Red), ("Green", Green), ("Blue", Blue)]),
                mode("4 Channel (Dimmer)", &[("Dimmer", Dimmer), ("Red", Red), ("Green", Green), ("Blue", Blue)]),
                mode(
                    "5 Channel (Dimmer, Strobe)",
                    &[("Dimmer", Dimmer), ("Red", Red), ("Green", Green), ("Blue", Blue), ("Strobe", Shutter)],
                ),
            ],
        ),
        def(
            "RGBW",
            "LED",
            vec![
                mode("4 Channel", &[("Red", Red), ("Green", Green), ("Blue", Blue), ("White", White)]),
                mode("5 Channel (Dimmer)", &[("Dimmer", Dimmer), ("Red", Red), ("Green", Green), ("Blue", Blue), ("White", White)]),
                mode(
                    "6 Channel (Dimmer, Strobe)",
                    &[("Dimmer", Dimmer), ("Red", Red), ("Green", Green), ("Blue", Blue), ("White", White), ("Strobe", Shutter)],
                ),
            ],
        ),
        def("RGBA", "LED", vec![mode("4 Channel", &[("Red", Red), ("Green", Green), ("Blue", Blue), ("Amber", Amber)])]),
        def(
            "RGBWAUV",
            "LED",
            vec![
                mode("6 Channel", &[("Red", Red), ("Green", Green), ("Blue", Blue), ("White", White), ("Amber", Amber), ("UV", Uv)]),
                mode(
                    "8 Channel (Dimmer, Strobe)",
                    &[
                        ("Dimmer", Dimmer),
                        ("Red", Red),
                        ("Green", Green),
                        ("Blue", Blue),
                        ("White", White),
                        ("Amber", Amber),
                        ("UV", Uv),
                        ("Strobe", Shutter),
                    ],
                ),
            ],
        ),
        def(
            "Moving Head Spot",
            "Moving Head",
            vec![
                mode(
                    "8 Channel",
                    &[
                        ("Pan", Pan),
                        ("Tilt", Tilt),
                        ("Speed", Speed),
                        ("Dimmer", Dimmer),
                        ("Strobe", Shutter),
                        ("Color", ColorWheel),
                        ("Gobo", Gobo),
                        ("Prism", Prism),
                    ],
                ),
                mode(
                    "12 Channel (16 bit)",
                    &[
                        ("Pan", Pan),
                        ("Pan fine", PanFine),
                        ("Tilt", Tilt),
                        ("Tilt fine", TiltFine),
                        ("Speed", Speed),
                        ("Dimmer", Dimmer),
                        ("Strobe", Shutter),
                        ("Color", ColorWheel),
                        ("Gobo", Gobo),
                        ("Prism", Prism),
                        ("Focus", Beam),
                        ("Function", Maintenance),
                    ],
                ),
            ],
        ),
        def(
            "Moving Head Wash RGBW",
            "Moving Head",
            vec![
                mode(
                    "10 Channel",
                    &[
                        ("Pan", Pan),
                        ("Tilt", Tilt),
                        ("Speed", Speed),
                        ("Dimmer", Dimmer),
                        ("Strobe", Shutter),
                        ("Red", Red),
                        ("Green", Green),
                        ("Blue", Blue),
                        ("White", White),
                        ("Zoom", Beam),
                    ],
                ),
                mode(
                    "14 Channel (16 bit)",
                    &[
                        ("Pan", Pan),
                        ("Pan fine", PanFine),
                        ("Tilt", Tilt),
                        ("Tilt fine", TiltFine),
                        ("Speed", Speed),
                        ("Dimmer", Dimmer),
                        ("Strobe", Shutter),
                        ("Red", Red),
                        ("Green", Green),
                        ("Blue", Blue),
                        ("White", White),
                        ("Zoom", Beam),
                        ("Effect", Effect),
                        ("Function", Maintenance),
                    ],
                ),
            ],
        ),
        def(
            "VRSL Moving Head",
            "VRChat",
            vec![mode(
                "13 Channel",
                &[
                    ("Pan", Pan),
                    ("Pan fine", PanFine),
                    ("Tilt", Tilt),
                    ("Tilt fine", TiltFine),
                    ("Zoom", Beam),
                    ("Dimmer", Dimmer),
                    ("Strobe", Shutter),
                    ("Red", Red),
                    ("Green", Green),
                    ("Blue", Blue),
                    ("Gobo spin", Speed),
                    ("Gobo", Gobo),
                    ("Movement speed", Speed),
                ],
            )],
        ),
        def(
            "VRSL Static Light",
            "VRChat",
            vec![mode(
                "13 Channel",
                &[
                    ("Pan", Pan),
                    ("Pan fine", PanFine),
                    ("Tilt", Tilt),
                    ("Tilt fine", TiltFine),
                    ("Zoom", Beam),
                    ("Dimmer", Dimmer),
                    ("Strobe", Shutter),
                    ("Red", Red),
                    ("Green", Green),
                    ("Blue", Blue),
                    ("Gobo spin", Speed),
                    ("Gobo", Gobo),
                    ("Unused", Generic),
                ],
            )],
        ),
        def("Strobe", "Effect", vec![mode("2 Channel", &[("Dimmer", Dimmer), ("Rate", Shutter)])]),
        def("Fog Machine", "Hazer", vec![mode("1 Channel", &[("Fog", Effect)]), mode("2 Channel", &[("Fog", Effect), ("Fan", Speed)])]),
        def("Laser", "Laser", vec![mode("1 Channel", &[("Mode", Effect)])]),
    ];
    for n in [2u16, 4, 8, 16, 32] {
        let chans: Vec<ChannelDef> = (1..=n).map(|i| ChannelDef::new(&format!("Channel {i}"), Generic)).collect();
        v.push(FixtureDef {
            manufacturer: "Generic".into(),
            model: format!("Generic {n} Channel"),
            kind: "Other".into(),
            modes: vec![FixtureMode { name: format!("{n} Channel"), channels: chans }],
            source: "builtin".into(),
        });
    }
    for d in v.iter_mut().filter(|d| d.kind == "VRChat") {
        d.manufacturer = "VRSL".into();
    }
    v
}

pub fn generic_channels(count: u16) -> Vec<ChannelDef> {
    (1..=count.max(1)).map(|i| ChannelDef::new(&format!("Channel {i}"), ChannelKind::Generic)).collect()
}
