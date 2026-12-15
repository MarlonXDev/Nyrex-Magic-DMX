use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink, Source};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PEAKS_PER_SEC: f64 = 100.0;

#[derive(Clone, Debug, Default)]
pub struct Waveform {
    pub peaks: Vec<u8>,
    pub duration: f64,
}

impl Waveform {
    pub fn peak(&self, from: f64, to: f64) -> f32 {
        if self.peaks.is_empty() {
            return 0.0;
        }
        let a = ((from * PEAKS_PER_SEC).floor().max(0.0) as usize).min(self.peaks.len() - 1);
        let b = ((to * PEAKS_PER_SEC).ceil().max(0.0) as usize).clamp(a + 1, self.peaks.len());
        self.peaks[a..b].iter().copied().max().unwrap_or(0) as f32 / 255.0
    }
}

#[derive(Clone, Debug)]
pub enum Load {
    Loading,
    Ready(Arc<Waveform>),
    Failed(String),
}

fn open(path: &str) -> Result<Decoder<BufReader<File>>, String> {
    let f = File::open(path).map_err(|e| e.to_string())?;
    Decoder::try_from(f).map_err(|e| e.to_string())
}

pub fn analyse(path: &str) -> Result<Waveform, String> {
    let dec = open(path)?;
    let ch = dec.channels().max(1) as usize;
    let rate = dec.sample_rate().max(1) as f64;
    let per = ((rate / PEAKS_PER_SEC).round() as usize).max(1) * ch;
    let mut peaks = Vec::new();
    let mut cur = 0f32;
    let mut n = 0usize;
    let mut total = 0usize;
    for s in dec {
        let a = s.abs();
        if a > cur {
            cur = a;
        }
        n += 1;
        total += 1;
        if n >= per {
            peaks.push((cur.min(1.0) * 255.0) as u8);
            cur = 0.0;
            n = 0;
        }
    }
    if n > 0 {
        peaks.push((cur.min(1.0) * 255.0) as u8);
    }
    if total == 0 {
        return Err("no audio".into());
    }
    let max = peaks.iter().copied().max().unwrap_or(1).max(1) as f32;
    if max < 255.0 {
        for p in peaks.iter_mut() {
            *p = ((*p as f32 / max) * 255.0) as u8;
        }
    }
    Ok(Waveform { peaks, duration: total as f64 / ch as f64 / rate })
}

#[derive(Default)]
pub struct Library {
    items: HashMap<String, Arc<Mutex<Load>>>,
}

impl Library {
    pub fn get(&mut self, path: &str) -> Load {
        if path.is_empty() {
            return Load::Failed(String::new());
        }
        let slot = self.items.entry(path.to_string()).or_insert_with(|| {
            let slot = Arc::new(Mutex::new(Load::Loading));
            let (s2, p) = (slot.clone(), path.to_string());
            let _ = std::thread::Builder::new().name("audio-scan".into()).spawn(move || {
                let r = std::panic::catch_unwind(|| analyse(&p)).unwrap_or_else(|_| Err("decoder error".into()));
                let v = match r {
                    Ok(w) => Load::Ready(Arc::new(w)),
                    Err(e) => Load::Failed(e),
                };
                if let Ok(mut g) = s2.lock() {
                    *g = v;
                }
            });
            slot
        });
        slot.lock().map(|g| g.clone()).unwrap_or(Load::Loading)
    }

    pub fn forget(&mut self, path: &str) {
        self.items.remove(path);
    }
}

pub struct Player {
    stream: Option<OutputStream>,
    sink: Option<Sink>,
    path: String,
    base: f64,
    failed: bool,
    pub error: Option<String>,
}

impl Default for Player {
    fn default() -> Self {
        Self { stream: None, sink: None, path: String::new(), base: 0.0, failed: false, error: None }
    }
}

impl Player {
    fn ensure_stream(&mut self) -> bool {
        if self.stream.is_some() {
            return true;
        }
        if self.failed {
            return false;
        }
        match OutputStreamBuilder::open_default_stream() {
            Ok(mut s) => {
                s.log_on_drop(false);
                self.stream = Some(s);
                self.error = None;
                true
            }
            Err(e) => {
                self.failed = true;
                self.error = Some(e.to_string());
                false
            }
        }
    }

    pub fn retry(&mut self) {
        self.failed = false;
    }

    pub fn playing(&self) -> Option<&str> {
        self.sink.as_ref().filter(|s| !s.empty()).map(|_| self.path.as_str())
    }

    pub fn play(&mut self, path: &str, at: f64, volume: f32) {
        self.stop();
        if !self.ensure_stream() {
            return;
        }
        let Some(stream) = self.stream.as_ref() else { return };
        let mut dec = match open(path) {
            Ok(d) => d,
            Err(e) => {
                self.error = Some(e);
                return;
            }
        };
        let at = at.max(0.0);
        let sink = Sink::connect_new(stream.mixer());
        sink.set_volume(volume);
        if at > 0.0 && dec.try_seek(Duration::from_secs_f64(at)).is_err() {
            sink.append(dec.skip_duration(Duration::from_secs_f64(at)));
        } else {
            sink.append(dec);
        }
        self.sink = Some(sink);
        self.path = path.to_string();
        self.base = at;
    }

    pub fn stop(&mut self) {
        if let Some(s) = self.sink.take() {
            s.stop();
        }
        self.path.clear();
    }

    pub fn position(&self) -> Option<f64> {
        let s = self.sink.as_ref().filter(|s| !s.empty())?;
        Some(self.base + s.get_pos().as_secs_f64())
    }

    pub fn set_volume(&self, v: f32) {
        if let Some(s) = &self.sink {
            s.set_volume(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &std::path::Path, secs: f32) {
        let rate = 8000u32;
        let n = (rate as f32 * secs) as u32;
        let mut d = Vec::new();
        d.extend_from_slice(b"RIFF");
        d.extend_from_slice(&(36 + n * 2).to_le_bytes());
        d.extend_from_slice(b"WAVEfmt ");
        d.extend_from_slice(&16u32.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&rate.to_le_bytes());
        d.extend_from_slice(&(rate * 2).to_le_bytes());
        d.extend_from_slice(&2u16.to_le_bytes());
        d.extend_from_slice(&16u16.to_le_bytes());
        d.extend_from_slice(b"data");
        d.extend_from_slice(&(n * 2).to_le_bytes());
        for i in 0..n {
            let t = i as f32 / rate as f32;
            let amp = if t < secs / 2.0 { 0.2 } else { 0.8 };
            let v = ((t * 440.0 * std::f32::consts::TAU).sin() * amp * 32767.0) as i16;
            d.extend_from_slice(&v.to_le_bytes());
        }
        std::fs::write(path, d).unwrap();
    }

    #[test]
    fn waveform_of_wav() {
        let p = std::env::temp_dir().join("nmdx_test_tone.wav");
        write_wav(&p, 2.0);
        let w = analyse(p.to_str().unwrap()).unwrap();
        assert!((w.duration - 2.0).abs() < 0.02, "{}", w.duration);
        assert!((w.peaks.len() as f64 - 200.0).abs() <= 2.0);
        assert!(w.peak(0.2, 0.8) < w.peak(1.2, 1.8));
        assert!(w.peak(1.2, 1.8) > 0.9);
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn bad_file_is_error() {
        let p = std::env::temp_dir().join("nmdx_not_audio.mp3");
        std::fs::write(&p, b"hello").unwrap();
        assert!(analyse(p.to_str().unwrap()).is_err());
        let _ = std::fs::remove_file(p);
    }
}
