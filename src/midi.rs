use crate::diag::{self, Category};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MidiMsg {
    Note { channel: u8, note: u8, velocity: u8 },
    Cc { channel: u8, cc: u8, value: u8 },
}

impl MidiMsg {
    pub fn parse(bytes: &[u8]) -> Option<MidiMsg> {
        let status = *bytes.first()?;
        let channel = status & 0x0f;
        match status & 0xf0 {
            0x90 => Some(MidiMsg::Note { channel, note: *bytes.get(1)?, velocity: *bytes.get(2)? }),
            0x80 => Some(MidiMsg::Note { channel, note: *bytes.get(1)?, velocity: 0 }),
            0xb0 => Some(MidiMsg::Cc { channel, cc: *bytes.get(1)?, value: *bytes.get(2)? }),
            _ => None,
        }
    }

    pub fn label(&self) -> String {
        match self {
            MidiMsg::Note { channel, note, velocity } => format!("Ch {}  Note {note}  Velocity {velocity}", channel + 1),
            MidiMsg::Cc { channel, cc, value } => format!("Ch {}  CC {cc}  Value {value}", channel + 1),
        }
    }
}

pub struct Midi {
    inputs: Vec<(String, midir::MidiInputConnection<()>)>,
    outputs: Vec<(String, midir::MidiOutputConnection)>,
    tx: Sender<MidiMsg>,
    pub rx: Receiver<MidiMsg>,
    pub last: Arc<Mutex<Option<(String, MidiMsg, Instant)>>>,
    pub errors: Vec<(String, String)>,
}

pub fn list_inputs() -> Result<Vec<String>, String> {
    let m = midir::MidiInput::new("Nyrex Magic DMX").map_err(|e| e.to_string())?;
    Ok(m.ports().iter().filter_map(|p| m.port_name(p).ok()).collect())
}

pub fn list_outputs() -> Result<Vec<String>, String> {
    let m = midir::MidiOutput::new("Nyrex Magic DMX").map_err(|e| e.to_string())?;
    Ok(m.ports().iter().filter_map(|p| m.port_name(p).ok()).collect())
}

pub const DMX_CHANNELS: usize = 256;

pub fn to_dmx(bytes: &[u8], midi_channel: u8) -> Option<(usize, u8)> {
    let m = MidiMsg::parse(bytes)?;
    let scale = |v: u8| if v >= 127 { 255 } else { v.saturating_mul(2) };
    match m {
        MidiMsg::Cc { channel, cc, value } if channel == midi_channel => Some((cc as usize, scale(value))),
        MidiMsg::Note { channel, note, velocity } if channel == midi_channel => Some((128 + note as usize, scale(velocity))),
        _ => None,
    }
}

pub fn from_dmx(index: usize, value: u8, midi_channel: u8) -> Option<[u8; 3]> {
    let v = value / 2;
    let ch = midi_channel & 0x0f;
    match index {
        0..=127 => Some([0xb0 | ch, index as u8, v]),
        128..=255 => Some([if v == 0 { 0x80 | ch } else { 0x90 | ch }, (index - 128) as u8, v]),
        _ => None,
    }
}

pub fn open_output(name: &str) -> Result<midir::MidiOutputConnection, String> {
    let out = midir::MidiOutput::new("Nyrex Magic DMX").map_err(|e| e.to_string())?;
    let port =
        out.ports().into_iter().find(|p| out.port_name(p).ok().as_deref() == Some(name)).ok_or_else(|| "not connected".to_string())?;
    out.connect(&port, "nmdx-dmx-out").map_err(|e| e.to_string())
}

pub fn open_input(name: &str, mut f: impl FnMut(&[u8]) + Send + 'static) -> Result<midir::MidiInputConnection<()>, String> {
    let input = midir::MidiInput::new("Nyrex Magic DMX").map_err(|e| e.to_string())?;
    let port =
        input.ports().into_iter().find(|p| input.port_name(p).ok().as_deref() == Some(name)).ok_or_else(|| "not connected".to_string())?;
    input.connect(&port, "nmdx-dmx-in", move |_, bytes, _| f(bytes), ()).map_err(|e| e.to_string())
}

fn same_device(a: &str, b: &str) -> bool {
    let clean = |s: &str| {
        s.to_lowercase()
            .replace("midiin", "")
            .replace("midiout", "")
            .replace("in", "")
            .replace("out", "")
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
    };
    a == b || clean(a) == clean(b)
}

impl Midi {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self { inputs: Vec::new(), outputs: Vec::new(), tx, rx, last: Arc::new(Mutex::new(None)), errors: Vec::new() }
    }

    pub fn connected(&self) -> Vec<String> {
        self.inputs.iter().map(|(n, _)| n.clone()).collect()
    }

    pub fn connect(&mut self, names: &[String], feedback: bool) {
        self.inputs.clear();
        self.outputs.clear();
        self.errors.clear();
        for name in names {
            let input = match midir::MidiInput::new("Nyrex Magic DMX") {
                Ok(i) => i,
                Err(e) => {
                    self.errors.push((name.clone(), e.to_string()));
                    continue;
                }
            };
            let Some(port) = input.ports().into_iter().find(|p| input.port_name(p).ok().as_deref() == Some(name.as_str())) else {
                self.errors.push((name.clone(), "not connected".into()));
                continue;
            };
            let tx = self.tx.clone();
            let last = self.last.clone();
            let label = name.clone();
            match input.connect(
                &port,
                "nmdx-in",
                move |_, bytes, _| {
                    if let Some(m) = MidiMsg::parse(bytes) {
                        if let Ok(mut l) = last.lock() {
                            *l = Some((label.clone(), m, Instant::now()));
                        }
                        let _ = tx.send(m);
                        crate::perf::wake();
                    }
                },
                (),
            ) {
                Ok(c) => {
                    diag::info(Category::Input, format!("MIDI input {name} connected"));
                    self.inputs.push((name.clone(), c));
                }
                Err(e) => {
                    diag::warn(Category::Input, format!("MIDI input {name}: {e}"));
                    self.errors.push((name.clone(), e.to_string()));
                }
            }
            if feedback {
                if let Ok(out) = midir::MidiOutput::new("Nyrex Magic DMX") {
                    let port = out.ports().into_iter().find(|p| out.port_name(p).map(|n| same_device(&n, name)).unwrap_or(false));
                    if let Some(port) = port {
                        let oname = out.port_name(&port).unwrap_or_default();
                        match out.connect(&port, "nmdx-out") {
                            Ok(c) => self.outputs.push((oname, c)),
                            Err(e) => diag::info(Category::Input, format!("MIDI feedback {oname}: {e}")),
                        }
                    }
                }
            }
        }
    }

    pub fn has_feedback(&self) -> bool {
        !self.outputs.is_empty()
    }

    pub fn send(&mut self, bytes: &[u8]) {
        for (_, c) in self.outputs.iter_mut() {
            let _ = c.send(bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_messages() {
        assert_eq!(MidiMsg::parse(&[0x91, 36, 100]), Some(MidiMsg::Note { channel: 1, note: 36, velocity: 100 }));
        assert_eq!(MidiMsg::parse(&[0x80, 36, 64]), Some(MidiMsg::Note { channel: 0, note: 36, velocity: 0 }));
        assert_eq!(MidiMsg::parse(&[0xb0, 7, 127]), Some(MidiMsg::Cc { channel: 0, cc: 7, value: 127 }));
        assert_eq!(MidiMsg::parse(&[0xf8]), None);
        assert!(same_device("APC MINI", "APC MINI"));
        assert!(same_device("MIDIIN2 (LPMiniMK3 MIDI)", "MIDIOUT2 (LPMiniMK3 MIDI)"));
        assert_eq!(to_dmx(&[0xb0, 7, 127], 0), Some((7, 255)));
        assert_eq!(to_dmx(&[0xb1, 7, 64], 0), None);
        assert_eq!(to_dmx(&[0x92, 10, 50], 2), Some((138, 100)));
        assert_eq!(from_dmx(7, 255, 0), Some([0xb0, 7, 127]));
        assert_eq!(from_dmx(138, 0, 2), Some([0x82, 10, 0]));
        assert_eq!(from_dmx(300, 10, 0), None);
    }
}
