pub mod packets;

use crate::diag::{self, Category};
use crate::model::{InputCfg, OutputCfg, Protocol, Universe};
use socket2::{Domain, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct NetIf {
    pub name: String,
    pub ip: Ipv4Addr,
    pub broadcast: Ipv4Addr,
}

impl NetIf {
    pub fn is_broadcast_of(&self, target: &str) -> bool {
        target.trim() == self.broadcast.to_string()
    }
}

pub fn interfaces() -> Vec<NetIf> {
    let mut v = vec![NetIf { name: "loopback".into(), ip: Ipv4Addr::LOCALHOST, broadcast: Ipv4Addr::LOCALHOST }];
    match if_addrs::get_if_addrs() {
        Ok(list) => {
            for i in list {
                if let if_addrs::IfAddr::V4(a) = i.addr {
                    if a.ip.is_loopback() {
                        continue;
                    }
                    let ip = u32::from(a.ip);
                    let mask = u32::from(a.netmask);
                    let bc = a.broadcast.unwrap_or(Ipv4Addr::from(ip | !mask));
                    if !v.iter().any(|n| n.ip == a.ip) {
                        v.push(NetIf { name: i.name.clone(), ip: a.ip, broadcast: bc });
                    }
                }
            }
        }
        Err(e) => diag::warn(Category::Network, format!("network interfaces could not be listed: {e}")),
    }
    v
}

fn parse_ip(s: &str) -> Option<Ipv4Addr> {
    s.trim().parse().ok()
}

fn make_socket(bind_ip: Ipv4Addr, port: u16, reuse: bool) -> std::io::Result<UdpSocket> {
    make_socket_ext(bind_ip, port, reuse, false)
}

fn make_socket_ext(bind_ip: Ipv4Addr, port: u16, reuse: bool, multicast: bool) -> std::io::Result<UdpSocket> {
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(socket2::Protocol::UDP))?;
    if reuse {
        s.set_reuse_address(true)?;
    }
    s.set_broadcast(true)?;
    if multicast {
        s.set_multicast_ttl_v4(8)?;
        if !bind_ip.is_unspecified() {
            s.set_multicast_if_v4(&bind_ip)?;
        }
    }
    s.bind(&SocketAddr::V4(SocketAddrV4::new(bind_ip, port)).into())?;
    Ok(s.into())
}

struct Sink {
    universe: usize,
    cfg: OutputCfg,
    socket: Option<UdpSocket>,
    addr: Option<SocketAddr>,
    seq: u8,
    last: [u8; 512],
    last_full: Instant,
    failures: u32,
    midi: Option<midir::MidiOutputConnection>,
    midi_fresh: bool,
}

pub struct OutputManager {
    sinks: Vec<Sink>,
    signature: Vec<(usize, OutputCfg)>,
    cid: [u8; 16],
    pub sent_packets: u64,
    pub active: usize,
}

impl Default for OutputManager {
    fn default() -> Self {
        let mut cid = [0u8; 16];
        let seed = diag::now_secs() ^ (std::process::id() as u64).rotate_left(17);
        for (i, b) in cid.iter_mut().enumerate() {
            *b = (seed.rotate_left(i as u32 * 7) as u8) ^ (i as u8 * 31);
        }
        Self { sinks: Vec::new(), signature: Vec::new(), cid, sent_packets: 0, active: 0 }
    }
}

impl OutputManager {
    pub fn configure(&mut self, universes: &[Universe]) {
        let sig: Vec<(usize, OutputCfg)> =
            universes.iter().enumerate().flat_map(|(i, u)| u.outputs.iter().filter(|o| o.enabled).map(move |o| (i, o.clone()))).collect();
        if sig == self.signature {
            return;
        }
        self.signature = sig.clone();
        self.sinks.clear();
        for (u, cfg) in sig {
            self.sinks.push(open_sink(u, cfg));
        }
        self.active = self.sinks.iter().filter(|s| s.socket.is_some() || s.midi.is_some() || s.cfg.protocol == Protocol::Loopback).count();
    }

    pub fn send(&mut self, frames: &[[u8; 512]], loopback: &mut Vec<[u8; 512]>) {
        let now = Instant::now();
        for s in self.sinks.iter_mut() {
            let Some(data) = frames.get(s.universe) else { continue };
            match s.cfg.protocol {
                Protocol::Midi => {
                    let ch = s.cfg.universe.min(15) as u8;
                    let fresh = s.midi_fresh;
                    if let Some(conn) = s.midi.as_mut() {
                        let mut sent = false;
                        for c in 0..crate::midi::DMX_CHANNELS {
                            if fresh || data[c] / 2 != s.last[c] / 2 {
                                if let Some(msg) = crate::midi::from_dmx(c, data[c], ch) {
                                    let _ = conn.send(&msg);
                                    sent = true;
                                }
                            }
                        }
                        if sent {
                            self.sent_packets += 1;
                        }
                        s.midi_fresh = false;
                        s.last = *data;
                    }
                }
                Protocol::Loopback => {
                    let line = s.cfg.universe as usize;
                    if loopback.len() <= line {
                        loopback.resize(line + 1, [0; 512]);
                    }
                    loopback[line] = *data;
                }
                Protocol::ArtNet => {
                    s.seq = if s.seq == 255 { 1 } else { s.seq + 1 };
                    let p = packets::artnet_dmx(s.cfg.universe, s.seq, data);
                    send_to(s, &p, &mut self.sent_packets);
                }
                Protocol::Sacn => {
                    s.seq = s.seq.wrapping_add(1);
                    let p = packets::sacn_dmx(s.cfg.universe, s.seq, s.cfg.priority, &self.cid, "Nyrex Magic DMX", data);
                    send_to(s, &p, &mut self.sent_packets);
                }
                Protocol::Osc => {
                    let full = now.duration_since(s.last_full) > Duration::from_secs(5);
                    if full {
                        s.last_full = now;
                    }
                    for c in 0..512 {
                        if full || data[c] != s.last[c] {
                            let path = s
                                .cfg
                                .osc_path
                                .replace("{u}", &s.universe.to_string())
                                .replace("{U}", &(s.universe + 1).to_string())
                                .replace("{c}", &c.to_string())
                                .replace("{C}", &(c + 1).to_string());
                            let p = packets::osc_float(&path, data[c] as f32 / 255.0);
                            send_to(s, &p, &mut self.sent_packets);
                        }
                    }
                }
            }
            s.last = *data;
        }
    }
}

fn send_to(s: &mut Sink, p: &[u8], counter: &mut u64) {
    let (Some(sock), Some(addr)) = (&s.socket, s.addr) else { return };
    match sock.send_to(p, addr) {
        Ok(_) => {
            *counter += 1;
            s.failures = 0;
        }
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        Err(e) => {
            s.failures += 1;
            if s.failures == 1 || s.failures % 500 == 0 {
                diag::error(Category::Output, format!("Universe {}: sending {} failed: {e}", s.universe + 1, s.cfg.summary()));
            }
        }
    }
}

fn open_sink(universe: usize, cfg: OutputCfg) -> Sink {
    let mut sink = Sink {
        universe,
        cfg: cfg.clone(),
        socket: None,
        addr: None,
        seq: 0,
        last: [0; 512],
        last_full: Instant::now() - Duration::from_secs(60),
        failures: 0,
        midi: None,
        midi_fresh: true,
    };
    if cfg.protocol == Protocol::Loopback {
        return sink;
    }
    if cfg.protocol == Protocol::Midi {
        if cfg.midi_device.trim().is_empty() {
            return sink;
        }
        match crate::midi::open_output(&cfg.midi_device) {
            Ok(c) => {
                diag::info(Category::Output, format!("Universe {}: output {}", universe + 1, cfg.summary()));
                sink.midi = Some(c);
            }
            Err(e) => diag::error(
                Category::Output,
                format!(
                    "Universe {}: could not open MIDI output '{}' ({e}). Is it plugged in and not used by another program?",
                    universe + 1,
                    cfg.midi_device
                ),
            ),
        }
        return sink;
    }
    let bind_ip = if cfg.interface.trim().is_empty() {
        Ipv4Addr::UNSPECIFIED
    } else {
        match parse_ip(&cfg.interface) {
            Some(ip) => ip,
            None => {
                diag::error(Category::Output, format!("Universe {}: invalid interface address '{}'", universe + 1, cfg.interface));
                return sink;
            }
        }
    };
    let target =
        if cfg.protocol == Protocol::Sacn && cfg.multicast { Some(packets::sacn_multicast(cfg.universe)) } else { parse_ip(&cfg.target) };
    let Some(target) = target else {
        diag::error(Category::Output, format!("Universe {}: invalid target address '{}'", universe + 1, cfg.target));
        return sink;
    };
    match make_socket_ext(bind_ip, 0, false, cfg.protocol == Protocol::Sacn && cfg.multicast) {
        Ok(sock) => {
            let _ = sock.set_nonblocking(true);
            sink.addr = Some(SocketAddr::V4(SocketAddrV4::new(target, cfg.port)));
            sink.socket = Some(sock);
            diag::info(Category::Output, format!("Universe {}: output {}", universe + 1, cfg.summary()));
        }
        Err(e) => diag::error(
            Category::Output,
            format!(
                "Universe {}: could not open {} on {} ({e}). Is this network adapter connected?",
                universe + 1,
                cfg.protocol.label(),
                bind_ip
            ),
        ),
    }
    sink
}

#[derive(Clone, Debug)]
pub enum ControlEvent {
    Osc { path: String, value: f32 },
}

#[derive(Default)]
pub struct InputState {
    pub data: Vec<[u8; 512]>,
    pub seen: Vec<Option<Instant>>,
    pub packets: u64,
}

pub type SharedInput = Arc<Mutex<InputState>>;

struct Listener {
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

pub struct InputManager {
    pub state: SharedInput,
    listeners: Vec<Listener>,
    midi: Vec<midir::MidiInputConnection<()>>,
    signature: (Vec<Option<InputCfg>>, Option<u16>),
    events: Sender<ControlEvent>,
}

impl InputManager {
    pub fn new(events: Sender<ControlEvent>) -> Self {
        Self {
            state: Arc::new(Mutex::new(InputState::default())),
            listeners: Vec::new(),
            midi: Vec::new(),
            signature: (Vec::new(), None),
            events,
        }
    }

    pub fn configure(&mut self, universes: &[Universe], osc_control_port: Option<u16>) {
        let sig: Vec<Option<InputCfg>> = universes.iter().map(|u| u.input.clone().filter(|i| i.enabled)).collect();
        let full = (sig.clone(), osc_control_port);
        if full == self.signature {
            return;
        }
        self.signature = full;
        self.listeners.clear();
        self.midi.clear();
        if let Ok(mut st) = self.state.lock() {
            st.data = vec![[0; 512]; universes.len()];
            st.seen = vec![None; universes.len()];
        }
        let mut groups: Vec<((Protocol, String, u16), Vec<(usize, u16)>)> = Vec::new();
        for (i, cfg) in sig.iter().enumerate() {
            let Some(cfg) = cfg else { continue };
            if cfg.protocol == Protocol::Loopback {
                continue;
            }
            if cfg.protocol == Protocol::Midi {
                if cfg.midi_device.trim().is_empty() {
                    continue;
                }
                let state = self.state.clone();
                let ch = cfg.universe.min(15) as u8;
                let idx = i;
                match crate::midi::open_input(&cfg.midi_device, move |bytes| {
                    if let Some((c, v)) = crate::midi::to_dmx(bytes, ch) {
                        if let Ok(mut st) = state.lock() {
                            st.packets += 1;
                            if let Some(d) = st.data.get_mut(idx) {
                                if d[c] != v {
                                    crate::perf::input_changed();
                                }
                                d[c] = v;
                            }
                            if let Some(s) = st.seen.get_mut(idx) {
                                *s = Some(Instant::now());
                            }
                        }
                    }
                }) {
                    Ok(c) => {
                        diag::info(Category::Input, format!("Universe {}: MIDI input {} connected", i + 1, cfg.midi_device));
                        self.midi.push(c);
                    }
                    Err(e) => diag::error(
                        Category::Input,
                        format!(
                            "Universe {}: could not open MIDI input '{}' ({e}). If it is also switched on under Settings > Controllers, use it in one place only.",
                            i + 1,
                            cfg.midi_device
                        ),
                    ),
                }
                continue;
            }
            let key = (cfg.protocol, cfg.interface.trim().to_string(), cfg.port);
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.1.push((i, cfg.universe)),
                None => groups.push((key, vec![(i, cfg.universe)])),
            }
        }
        for ((proto, iface, port), map) in groups {
            if let Some(l) = spawn_listener(proto, &iface, port, map, self.state.clone(), None) {
                self.listeners.push(l);
            }
        }
        if let Some(port) = osc_control_port {
            if let Some(l) = spawn_listener(Protocol::Osc, "0.0.0.0", port, Vec::new(), self.state.clone(), Some(self.events.clone())) {
                self.listeners.push(l);
            }
        }
    }
}

fn spawn_listener(
    proto: Protocol,
    iface: &str,
    port: u16,
    map: Vec<(usize, u16)>,
    state: SharedInput,
    events: Option<Sender<ControlEvent>>,
) -> Option<Listener> {
    let ip = if iface.is_empty() { Ipv4Addr::UNSPECIFIED } else { parse_ip(iface).unwrap_or(Ipv4Addr::UNSPECIFIED) };
    let sock = match make_socket(ip, port, proto == Protocol::Sacn) {
        Ok(s) => s,
        Err(e) => {
            let hint = if proto == Protocol::ArtNet {
                " Another program (for example HNode or QLC+) may already use this port on this PC."
            } else {
                ""
            };
            diag::error(Category::Input, format!("{} input could not listen on {ip}:{port}: {e}.{hint}", proto.label()));
            return None;
        }
    };
    if proto == Protocol::Sacn {
        for (_, u) in &map {
            let group = packets::sacn_multicast(*u);
            if let Err(e) = sock.join_multicast_v4(&group, &ip) {
                diag::warn(Category::Input, format!("E1.31 input could not join {group}: {e}"));
            }
        }
    }
    let _ = sock.set_read_timeout(Some(Duration::from_millis(200)));
    diag::info(Category::Input, format!("{} input listening on {ip}:{port}", proto.label()));
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let handle = std::thread::Builder::new()
        .name(format!("input-{}", proto.label()))
        .spawn(move || {
            let mut buf = [0u8; 2048];
            while !stop2.load(Ordering::Relaxed) {
                let n = match sock.recv_from(&mut buf) {
                    Ok((n, _)) => n,
                    Err(_) => continue,
                };
                let pkt = &buf[..n];
                match proto {
                    Protocol::ArtNet => {
                        if let Some((_, Some(dmx))) = packets::parse_artnet(pkt) {
                            apply(&state, &map, dmx.universe, &dmx.data);
                        }
                    }
                    Protocol::Sacn => {
                        if let Some((u, data)) = packets::parse_sacn(pkt) {
                            apply(&state, &map, u, &data);
                        }
                    }
                    Protocol::Osc => {
                        for m in packets::parse_osc(pkt) {
                            let v = m.value.unwrap_or(1.0);
                            if let Some(tx) = &events {
                                let _ = tx.send(ControlEvent::Osc { path: m.path.clone(), value: v });
                                crate::perf::wake();
                            }
                            let parts: Vec<&str> = m.path.trim_start_matches('/').split('/').collect();
                            if parts.len() == 3 && parts[1] == "dmx" {
                                if let (Ok(u), Ok(c)) = (parts[0].parse::<u16>(), parts[2].parse::<usize>()) {
                                    if c < 512 {
                                        if let Ok(mut st) = state.lock() {
                                            st.packets += 1;
                                            for (idx, line) in &map {
                                                if *line == u {
                                                    if let Some(d) = st.data.get_mut(*idx) {
                                                        d[c] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                                                        crate::perf::input_changed();
                                                    }
                                                    if let Some(s) = st.seen.get_mut(*idx) {
                                                        *s = Some(Instant::now());
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Protocol::Loopback | Protocol::Midi => {}
                }
            }
        })
        .ok()?;
    Some(Listener { stop, handle: Some(handle) })
}

fn apply(state: &SharedInput, map: &[(usize, u16)], universe: u16, data: &[u8]) {
    let Ok(mut st) = state.lock() else { return };
    st.packets += 1;
    for (idx, line) in map {
        if *line == universe {
            if let Some(d) = st.data.get_mut(*idx) {
                let n = data.len().min(512);
                if d[..n] != data[..n] {
                    crate::perf::input_changed();
                }
                d[..n].copy_from_slice(&data[..n]);
            }
            if let Some(s) = st.seen.get_mut(*idx) {
                *s = Some(Instant::now());
            }
        }
    }
}
