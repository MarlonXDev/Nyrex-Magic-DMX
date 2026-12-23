use super::crypto::{Handshake, Open, Seal};
use super::{Msg, PROTOCOL};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{Error, Message, WebSocket};

const POLL: Duration = Duration::from_millis(4);
const POLL_IDLE: Duration = Duration::from_millis(15);
const BEAT: Duration = Duration::from_millis(1000);
const SILENCE: Duration = Duration::from_secs(9);
const MAX_CONNS: usize = 40;
const TRIES: u32 = 5;
const LOCK: Duration = Duration::from_secs(60);
const LANDING: &str = include_str!("../../assets/web/join.html");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Tls(String, u16),
    Plain(String, u16),
}

impl Target {
    pub fn parse(text: &str) -> Option<Target> {
        let t = text.trim();
        let (scheme, rest) = match t.split_once("://") {
            Some((s, r)) => (s.to_ascii_lowercase(), r),
            None => (String::new(), t),
        };
        let rest = rest.split(['/', '?', '#']).next()?.trim();
        if rest.is_empty() || rest.contains(char::is_whitespace) || rest.contains('@') {
            return None;
        }
        let (host, port) = match rest.rsplit_once(':') {
            Some((h, p)) => (h, Some(p.parse::<u16>().ok()?)),
            None => (rest, None),
        };
        if !host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) || !(host.contains('.') || host == "localhost")
        {
            return None;
        }
        let tls = match scheme.as_str() {
            "https" | "wss" => true,
            "http" | "ws" => false,
            "" => port.is_none() && !host.chars().all(|c| c.is_ascii_digit() || c == '.') && host != "localhost",
            _ => return None,
        };
        let host = host.to_ascii_lowercase();
        Some(if tls { Target::Tls(host, port.unwrap_or(443)) } else { Target::Plain(host, port.unwrap_or(super::DEFAULT_PORT)) })
    }
}

#[derive(Serialize, Deserialize)]
struct Hello {
    v: u32,
    k: String,
    #[serde(default)]
    id: Option<u32>,
    #[serde(default)]
    e: Option<String>,
}

pub enum HostEvent {
    Knock { conn: u32, name: String, client: String, version: String, ip: String, tunnel: bool, backup: bool },
    Back { conn: u32, peer: u32 },
    Msg { conn: u32, msg: Box<Msg> },
    Left { conn: u32 },
    BadPassword,
}

enum Out {
    Data(Arc<Vec<u8>>),
    Close,
}

struct Conn {
    tx: Sender<Out>,
    queued: Arc<AtomicUsize>,
}

#[derive(Default)]
struct Fails {
    count: u32,
    until: Option<Instant>,
    last: Option<Instant>,
}

#[derive(Default)]
struct Gate {
    password: String,
    tokens: HashMap<u32, String>,
    banned: HashSet<String>,
    fails: HashMap<String, Fails>,
}

pub struct HostServer {
    pub port: u16,
    pub rx: Receiver<HostEvent>,
    gate: Arc<Mutex<Gate>>,
    conns: Arc<Mutex<HashMap<u32, Conn>>>,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn limits(max: usize) -> WebSocketConfig {
    WebSocketConfig::default().max_message_size(Some(max)).max_frame_size(Some(max))
}

impl HostServer {
    pub fn start(port: u16, lan: bool, password: &str) -> Result<HostServer, String> {
        let ip: IpAddr = if lan { [0, 0, 0, 0].into() } else { [127, 0, 0, 1].into() };
        let listener = TcpListener::bind(SocketAddr::new(ip, port)).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
        let (tx, rx) = channel();
        let gate = Arc::new(Mutex::new(Gate { password: password.to_string(), ..Default::default() }));
        let conns: Arc<Mutex<HashMap<u32, Conn>>> = Default::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (g, c, s) = (gate.clone(), conns.clone(), stop.clone());
        let thread = std::thread::Builder::new()
            .name("session-host".into())
            .spawn(move || {
                let live = Arc::new(AtomicUsize::new(0));
                let mut next = 0u32;
                for sock in listener.incoming() {
                    if s.load(Ordering::Relaxed) {
                        return;
                    }
                    let Ok(sock) = sock else {
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    };
                    if live.load(Ordering::Relaxed) >= MAX_CONNS {
                        continue;
                    }
                    next += 1;
                    let (id, g, c, s, tx, n) = (next, g.clone(), c.clone(), s.clone(), tx.clone(), live.clone());
                    n.fetch_add(1, Ordering::Relaxed);
                    let r = std::thread::Builder::new().name("session-peer".into()).spawn(move || {
                        crate::crash::guard(|| serve(sock, id, &g, &c, &s, &tx));
                        lock(&c).remove(&id);
                        n.fetch_sub(1, Ordering::Relaxed);
                        let _ = tx.send(HostEvent::Left { conn: id });
                        crate::perf::wake();
                    });
                    if r.is_err() {
                        live.fetch_sub(1, Ordering::Relaxed);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(HostServer { port, rx, gate, conns, stop, thread: Some(thread) })
    }

    pub fn set_password(&self, p: &str) {
        lock(&self.gate).password = p.to_string();
    }

    pub fn allow(&self, peer: u32, token: &str) {
        lock(&self.gate).tokens.insert(peer, token.to_string());
    }

    pub fn forget(&self, peer: u32) {
        lock(&self.gate).tokens.remove(&peer);
    }

    pub fn ban(&self, client: &str) {
        lock(&self.gate).banned.insert(client.to_string());
    }

    pub fn encode(msg: &Msg) -> Arc<Vec<u8>> {
        Arc::new(serde_json::to_vec(msg).unwrap_or_default())
    }

    pub fn send_raw(&self, conn: u32, data: Arc<Vec<u8>>, optional: bool) {
        if let Some(c) = lock(&self.conns).get(&conn) {
            let q = c.queued.load(Ordering::Relaxed);
            if optional && q > 40 {
                return;
            }
            if q > 20_000 {
                let _ = c.tx.send(Out::Close);
                return;
            }
            c.queued.fetch_add(1, Ordering::Relaxed);
            let _ = c.tx.send(Out::Data(data));
        }
    }

    pub fn send(&self, conn: u32, msg: &Msg) {
        self.send_raw(conn, Self::encode(msg), false);
    }

    pub fn close(&self, conn: u32) {
        if let Some(c) = lock(&self.conns).get(&conn) {
            let _ = c.tx.send(Out::Close);
        }
    }
}

impl Drop for HostServer {
    fn drop(&mut self) {
        for c in lock(&self.conns).values() {
            let _ = c.tx.send(Out::Data(Self::encode(&Msg::Bye)));
            let _ = c.tx.send(Out::Close);
        }
        self.stop.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], self.port)), Duration::from_millis(500));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Request {
    path: String,
    upgrade: bool,
    ip: Option<String>,
}

fn peek_request(s: &TcpStream) -> Option<Request> {
    let _ = s.set_read_timeout(Some(Duration::from_millis(400)));
    let end = Instant::now() + Duration::from_secs(5);
    let mut buf = vec![0u8; 16 * 1024];
    loop {
        let n = match s.peek(&mut buf) {
            Ok(0) => return None,
            Ok(n) => n,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => 0,
            Err(_) => return None,
        };
        let text = String::from_utf8_lossy(&buf[..n]).to_string();
        if let Some(head) = text.find("\r\n\r\n").map(|i| &text[..i]) {
            let mut lines = head.lines();
            let path = lines.next()?.split(' ').nth(1)?.to_string();
            let get = |name: &str| {
                head.lines()
                    .skip(1)
                    .find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()))
            };
            return Some(Request {
                path,
                upgrade: get("upgrade").map(|u| u.eq_ignore_ascii_case("websocket")).unwrap_or(false),
                ip: get("cf-connecting-ip"),
            });
        }
        if Instant::now() > end || n == buf.len() {
            return None;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn page(mut s: TcpStream, path: &str) {
    let mut sink = [0u8; 16 * 1024];
    let _ = s.read(&mut sink);
    let (code, body) = if path == "/" { ("200 OK", LANDING) } else { ("404 Not Found", "") };
    let _ = s.write_all(
        format!(
            "HTTP/1.1 {code}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; img-src data:\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .as_bytes(),
    );
    let _ = s.flush();
}

fn would_block(e: &Error) -> bool {
    matches!(e, Error::Io(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut))
}

fn read_until<S: Read + Write>(ws: &mut WebSocket<S>, end: Instant, stop: &AtomicBool) -> Option<Vec<u8>> {
    loop {
        if stop.load(Ordering::Relaxed) || Instant::now() > end {
            return None;
        }
        match ws.read() {
            Ok(Message::Binary(b)) => return Some(b.to_vec()),
            Ok(Message::Close(_)) => return None,
            Ok(_) => {}
            Err(e) if would_block(&e) => {
                let _ = ws.flush();
                std::thread::sleep(POLL);
            }
            Err(_) => return None,
        }
    }
}

fn hello(k: &[u8], id: Option<u32>, e: Option<&str>) -> Message {
    Message::binary(serde_json::to_vec(&Hello { v: PROTOCOL, k: B64.encode(k), id, e: e.map(|s| s.to_string()) }).unwrap_or_default())
}

fn locked(gate: &Mutex<Gate>, ip: &str) -> bool {
    lock(gate).fails.get(ip).and_then(|f| f.until).map(|u| u > Instant::now()).unwrap_or(false)
}

fn failed(gate: &Mutex<Gate>, ip: &str) {
    let mut g = lock(gate);
    let now = Instant::now();
    g.fails.retain(|_, f| f.last.map(|l| now.duration_since(l) < Duration::from_secs(600)).unwrap_or(false));
    for (key, max) in [(ip, TRIES), ("*", TRIES * 6)] {
        let f = g.fails.entry(key.to_string()).or_default();
        f.count += 1;
        f.last = Some(now);
        if f.count >= max {
            f.count = 0;
            f.until = Some(now + LOCK);
        }
    }
}

fn serve(sock: TcpStream, conn: u32, gate: &Mutex<Gate>, conns: &Mutex<HashMap<u32, Conn>>, stop: &AtomicBool, tx: &Sender<HostEvent>) {
    let peer_ip = sock.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default();
    let Some(req) = peek_request(&sock) else { return };
    if !req.upgrade {
        page(sock, &req.path);
        return;
    }
    let local = peer_ip == "127.0.0.1";
    let tunnel = local && req.ip.is_some();
    let ip = if local { req.ip.unwrap_or(peer_ip) } else { peer_ip };
    let _ = sock.set_nodelay(true);
    let _ = sock.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = sock.set_write_timeout(Some(Duration::from_secs(10)));
    let Ok(mut ws) = tungstenite::accept_with_config(sock, Some(limits(64 * 1024))) else { return };
    if ws.get_ref().set_nonblocking(true).is_err() {
        return;
    }
    let end = Instant::now() + Duration::from_secs(10);
    let Some(h) = read_until(&mut ws, end, stop).and_then(|b| serde_json::from_slice::<Hello>(&b).ok()) else { return };
    let refuse = |ws: &mut WebSocket<TcpStream>, why: &str| {
        let _ = ws.send(hello(&[], None, Some(why)));
        let _ = ws.close(None);
        let _ = ws.flush();
        std::thread::sleep(Duration::from_millis(150));
    };
    if h.v != PROTOCOL {
        return refuse(&mut ws, "version");
    }
    if locked(gate, &ip) || locked(gate, "*") {
        return refuse(&mut ws, "locked");
    }
    let secret = {
        let g = lock(gate);
        match h.id {
            Some(id) => g.tokens.get(&id).cloned(),
            None => Some(g.password.clone()),
        }
    };
    let Some(secret) = secret.filter(|s| !s.is_empty()) else { return refuse(&mut ws, "expired") };
    let Ok(k) = B64.decode(&h.k) else { return };
    let hs = Handshake::new(&secret);
    if ws.send(hello(&hs.message, None, None)).is_err() {
        return;
    }
    let Some((mut seal, mut open)) = hs.finish(&k, true) else { return };
    let Some(first) = read_until(&mut ws, end, stop) else { return };
    let Some(join) = open.open(&first).and_then(|p| serde_json::from_slice::<Msg>(&p).ok()) else {
        failed(gate, &ip);
        let _ = tx.send(HostEvent::BadPassword);
        crate::perf::wake();
        return refuse(&mut ws, "password");
    };
    let Msg::Join { name, client, version, backup } = join else { return };
    let line = |v: &str| v.split('.').take(2).map(|x| x.to_string()).collect::<Vec<_>>();
    if line(&version) != line(env!("CARGO_PKG_VERSION")) {
        return refuse(&mut ws, "version");
    }
    lock(gate).fails.remove(&ip);
    if lock(gate).banned.contains(&client) {
        let _ = ws.send(Message::binary(seal.seal(&HostServer::encode(&Msg::Kicked))));
        std::thread::sleep(Duration::from_millis(150));
        return;
    }
    ws.set_config(|c| *c = limits(crate::session::crypto::MAX_PLAIN));
    let (otx, orx) = channel();
    let queued = Arc::new(AtomicUsize::new(0));
    lock(conns).insert(conn, Conn { tx: otx, queued: queued.clone() });
    let clean = |s: &str, n: usize| -> String { s.chars().filter(|c| !c.is_control()).take(n).collect::<String>().trim().to_string() };
    let _ = tx.send(match h.id {
        Some(peer) => HostEvent::Back { conn, peer },
        None => {
            HostEvent::Knock { conn, name: clean(&name, 24), client: clean(&client, 64), version: clean(&version, 16), ip, tunnel, backup }
        }
    });
    crate::perf::wake();
    pump(&mut ws, &mut seal, &mut open, &orx, &queued, stop, |m| {
        let urgent = matches!(m, Msg::Live(_));
        let ok = tx.send(HostEvent::Msg { conn, msg: Box::new(m) }).is_ok();
        crate::perf::wake_soon(if urgent { 8 } else { 30 });
        ok
    });
}

fn pump<S: Read + Write>(
    ws: &mut WebSocket<S>,
    seal: &mut Seal,
    open: &mut Open,
    out: &Receiver<Out>,
    queued: &AtomicUsize,
    stop: &AtomicBool,
    mut on: impl FnMut(Msg) -> bool,
) -> bool {
    let ping = serde_json::to_vec(&Msg::Ping).unwrap_or_default();
    let mut heard = Instant::now();
    let mut beat = Instant::now();
    let mut busy = Instant::now();
    let mut unsent = false;
    loop {
        let mut leave = None;
        while let Ok(o) = out.try_recv() {
            match o {
                Out::Data(d) => {
                    queued.fetch_sub(1, Ordering::Relaxed);
                    match ws.write(Message::binary(seal.seal(&d))) {
                        Err(e) if !would_block(&e) => return false,
                        _ => unsent = true,
                    }
                    busy = Instant::now();
                }
                Out::Close => {
                    leave = Some(true);
                    break;
                }
            }
        }
        if stop.load(Ordering::Relaxed) {
            leave.get_or_insert(false);
        }
        if let Some(polite) = leave {
            if polite {
                let _ = ws.close(None);
            }
            let end = Instant::now() + Duration::from_millis(1500);
            while matches!(ws.flush(), Err(e) if would_block(&e)) && Instant::now() < end {
                std::thread::sleep(POLL);
            }
            std::thread::sleep(Duration::from_millis(100));
            return true;
        }
        if beat.elapsed() > BEAT {
            beat = Instant::now();
            match ws.write(Message::binary(seal.seal(&ping))) {
                Err(e) if !would_block(&e) => return false,
                _ => unsent = true,
            }
        }
        if unsent {
            match ws.flush() {
                Ok(()) => unsent = false,
                Err(e) if would_block(&e) => {}
                Err(_) => return false,
            }
        }
        match ws.read() {
            Ok(Message::Binary(b)) => {
                heard = Instant::now();
                let Some(m) = open.open(&b) else { return false };
                match serde_json::from_slice::<Msg>(&m) {
                    Ok(Msg::Ping) => {}
                    Ok(m) => {
                        busy = heard;
                        if !on(m) {
                            return true;
                        }
                    }
                    Err(e) => crate::diag::warn(crate::diag::Category::Network, format!("session: unknown message ({e})")),
                }
            }
            Ok(Message::Close(_)) => return false,
            Ok(_) => heard = Instant::now(),
            Err(e) if would_block(&e) => {
                if heard.elapsed() > SILENCE {
                    return false;
                }
                std::thread::sleep(if unsent || busy.elapsed() < Duration::from_secs(2) { POLL } else { POLL_IDLE });
            }
            Err(_) => return false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    Link,
    Unreachable,
    Password,
    Locked,
    Expired,
    Version,
}

impl Fail {
    pub fn key(self) -> &'static str {
        match self {
            Fail::Link => "ses.e_link",
            Fail::Unreachable => "ses.e_unreachable",
            Fail::Password => "ses.e_password",
            Fail::Locked => "ses.e_locked",
            Fail::Expired => "ses.e_expired",
            Fail::Version => "ses.e_version",
        }
    }
}

pub enum ClientEvent {
    Connected { host_ip: Option<String> },
    Msg(Box<Msg>),
    Failed(Fail),
    Lost,
}

#[derive(Clone)]
pub struct Login {
    pub target: Target,
    pub secret: String,
    pub peer: Option<u32>,
    pub name: String,
    pub client: String,
    pub backup: bool,
}

pub struct Client {
    pub rx: Receiver<ClientEvent>,
    tx: Sender<Out>,
    queued: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
}

enum Stream {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Stream {
    fn nonblocking(&self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.set_nonblocking(true),
            Stream::Tls(s) => s.sock.set_nonblocking(true),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(b),
            Stream::Tls(s) => s.read(b),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(b),
            Stream::Tls(s) => s.write(b),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

fn dial(host: &str, port: u16, wait: Duration) -> Option<TcpStream> {
    let mut addrs: Vec<SocketAddr> = (host, port).to_socket_addrs().ok()?.collect();
    addrs.sort_by_key(|a| a.is_ipv6());
    addrs.into_iter().take(4).find_map(|a| TcpStream::connect_timeout(&a, wait).ok())
}

#[cfg(not(test))]
fn extra_roots() -> Vec<rustls::pki_types::CertificateDer<'static>> {
    Vec::new()
}

#[cfg(test)]
static TEST_ROOT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();

#[cfg(test)]
fn extra_roots() -> Vec<rustls::pki_types::CertificateDer<'static>> {
    TEST_ROOT.get().map(|c| rustls::pki_types::CertificateDer::from(c.clone())).into_iter().collect()
}

#[allow(deprecated)]
fn tls(host: &str, sock: TcpStream) -> Option<Stream> {
    let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    roots.add_parsable_certificates(extra_roots());
    let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .ok()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = rustls::pki_types::ServerName::try_from(host.to_string()).ok()?;
    let conn = rustls::ClientConnection::new(Arc::new(cfg), name).ok()?;
    Some(Stream::Tls(Box::new(rustls::StreamOwned::new(conn, sock))))
}

impl Client {
    pub fn connect(login: Login) -> Client {
        let (etx, rx) = channel();
        let (tx, orx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let queued = Arc::new(AtomicUsize::new(0));
        let (s, q) = (stop.clone(), queued.clone());
        let _ = std::thread::Builder::new().name("session-guest".into()).spawn(move || {
            let r = crate::crash::guard(|| talk(&login, &etx, &orx, &q, &s)).unwrap_or(Err(Fail::Unreachable));
            let _ = etx.send(match r {
                Ok(()) => ClientEvent::Lost,
                Err(f) => ClientEvent::Failed(f),
            });
            crate::perf::wake();
        });
        Client { rx, tx, queued, stop }
    }

    pub fn send(&self, m: &Msg, optional: bool) {
        if optional && self.queued.load(Ordering::Relaxed) > 40 {
            return;
        }
        self.queued.fetch_add(1, Ordering::Relaxed);
        let _ = self.tx.send(Out::Data(HostServer::encode(m)));
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.tx.send(Out::Close);
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn talk(login: &Login, tx: &Sender<ClientEvent>, out: &Receiver<Out>, queued: &AtomicUsize, stop: &AtomicBool) -> Result<(), Fail> {
    let (host, port, secure) = match &login.target {
        Target::Tls(h, p) => (h, *p, true),
        Target::Plain(h, p) => (h, *p, false),
    };
    let sock = dial(host, port, Duration::from_secs(if login.backup { 2 } else { 6 })).ok_or(Fail::Unreachable)?;
    let host_ip = sock.peer_addr().ok().map(|a| a.ip().to_string());
    let _ = sock.set_nodelay(true);
    let _ = sock.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = sock.set_write_timeout(Some(Duration::from_secs(10)));
    let stream = if secure { tls(host, sock).ok_or(Fail::Unreachable)? } else { Stream::Plain(sock) };
    let uri = format!("{}://{host}:{port}/session", if secure { "wss" } else { "ws" });
    let (mut ws, _) = tungstenite::client::client_with_config(uri, stream, Some(limits(crate::session::crypto::MAX_PLAIN)))
        .map_err(|_| Fail::Unreachable)?;
    ws.get_ref().nonblocking().map_err(|_| Fail::Unreachable)?;
    let hs = Handshake::new(&login.secret);
    ws.send(hello(&hs.message, login.peer, None)).map_err(|_| Fail::Unreachable)?;
    let end = Instant::now() + Duration::from_secs(15);
    let answer = |b: Vec<u8>| -> Result<Vec<u8>, Fail> {
        let h: Hello = serde_json::from_slice(&b).map_err(|_| Fail::Version)?;
        match h.e.as_deref() {
            None => B64.decode(&h.k).map_err(|_| Fail::Version),
            Some("password") => Err(Fail::Password),
            Some("locked") => Err(Fail::Locked),
            Some("expired") => Err(Fail::Expired),
            Some(_) => Err(Fail::Version),
        }
    };
    let k = answer(read_until(&mut ws, end, stop).ok_or(Fail::Unreachable)?)?;
    let (mut seal, mut open) = hs.finish(&k, false).ok_or(Fail::Password)?;
    let join = Msg::Join {
        name: login.name.clone(),
        client: login.client.clone(),
        version: env!("CARGO_PKG_VERSION").into(),
        backup: login.backup,
    };
    ws.send(Message::binary(seal.seal(&HostServer::encode(&join)))).map_err(|_| Fail::Unreachable)?;
    let first = read_until(&mut ws, end, stop).ok_or(Fail::Unreachable)?;
    let Some(msg) = open.open(&first).and_then(|p| serde_json::from_slice::<Msg>(&p).ok()) else {
        answer(first)?;
        return Err(Fail::Password);
    };
    let _ = tx.send(ClientEvent::Connected { host_ip });
    if msg != Msg::Ping {
        let _ = tx.send(ClientEvent::Msg(Box::new(msg)));
    }
    crate::perf::wake();
    pump(&mut ws, &mut seal, &mut open, out, queued, stop, |m| {
        let urgent = matches!(m, Msg::State(_) | Msg::Cursor(_));
        let ok = tx.send(ClientEvent::Msg(Box::new(m))).is_ok();
        crate::perf::wake_soon(if urgent { 8 } else { 20 });
        ok
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(port: u16, secret: &str, peer: Option<u32>) -> Login {
        Login {
            target: Target::Plain("127.0.0.1".into(), port),
            secret: secret.into(),
            peer,
            name: "Lena\u{7}".into(),
            client: "c1".into(),
            backup: false,
        }
    }

    fn until<T>(rx: &Receiver<T>, mut f: impl FnMut(&T) -> bool) -> T {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            let m = rx.recv_timeout(end.saturating_duration_since(Instant::now())).expect("event");
            if f(&m) {
                return m;
            }
        }
    }

    #[test]
    fn links() {
        assert_eq!(Target::parse("https://a-b.trycloudflare.com/"), Some(Target::Tls("a-b.trycloudflare.com".into(), 443)));
        assert_eq!(Target::parse("a-b.trycloudflare.com"), Some(Target::Tls("a-b.trycloudflare.com".into(), 443)));
        assert_eq!(Target::parse("192.168.1.5"), Some(Target::Plain("192.168.1.5".into(), 47826)));
        assert_eq!(Target::parse("http://192.168.1.5:9000/x"), Some(Target::Plain("192.168.1.5".into(), 9000)));
        for bad in ["", "ftp://a.b", "http://user@evil.com", "a b.com", "host", "1.2.3.4:99999"] {
            assert_eq!(Target::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn guest_needs_password_and_gets_messages() {
        let s = HostServer::start(0, false, "right-pass").unwrap();
        let c = Client::connect(login(s.port, "wrong-pass", None));
        assert!(matches!(until(&c.rx, |_| true), ClientEvent::Failed(Fail::Password)));
        until(&s.rx, |e| matches!(e, HostEvent::BadPassword));

        let c = Client::connect(login(s.port, "right-pass", None));
        let HostEvent::Knock { conn, name, tunnel, .. } = until(&s.rx, |e| matches!(e, HostEvent::Knock { .. })) else { panic!() };
        assert_eq!((name.as_str(), tunnel), ("Lena", false));
        s.send(conn, &Msg::Waiting);
        until(&c.rx, |e| matches!(e, ClientEvent::Msg(m) if **m == Msg::Waiting));
        c.send(&Msg::Release, false);
        until(&s.rx, |e| matches!(e, HostEvent::Msg { msg, .. } if **msg == Msg::Release));

        s.allow(3, "tok");
        let again = Client::connect(login(s.port, "tok", Some(3)));
        until(&s.rx, |e| matches!(e, HostEvent::Back { peer: 3, .. }));
        s.forget(3);
        drop(again);
        let gone = Client::connect(login(s.port, "tok", Some(3)));
        assert!(matches!(until(&gone.rx, |_| true), ClientEvent::Failed(Fail::Expired)));

        s.ban("c1");
        let kicked = Client::connect(login(s.port, "right-pass", None));
        until(&kicked.rx, |e| matches!(e, ClientEvent::Msg(m) if **m == Msg::Kicked));
        drop(s);
        until(&c.rx, |e| matches!(e, ClientEvent::Msg(m) if **m == Msg::Bye));
        until(&c.rx, |e| matches!(e, ClientEvent::Lost));
    }

    #[allow(deprecated)]
    fn fake_tunnel(target: u16) -> u16 {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        TEST_ROOT.set(cert.cert.der().to_vec()).unwrap();
        let key = rustls::pki_types::PrivateKeyDer::try_from(cert.key_pair.serialize_der()).unwrap();
        let cfg = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.cert.der().clone()], key)
            .unwrap();
        let cfg = Arc::new(cfg);
        let l = TcpListener::bind("0.0.0.0:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let cfg = cfg.clone();
                std::thread::spawn(move || {
                    let mut c = rustls::StreamOwned::new(rustls::ServerConnection::new(cfg).unwrap(), s);
                    let mut head = Vec::new();
                    let mut b = [0u8; 1];
                    while !head.ends_with(b"\r\n\r\n") {
                        c.read_exact(&mut b).unwrap();
                        head.push(b[0]);
                    }
                    head.truncate(head.len() - 2);
                    head.extend(b"Cf-Connecting-Ip: 203.0.113.9\r\n\r\n");
                    let mut up = TcpStream::connect(("127.0.0.1", target)).unwrap();
                    up.write_all(&head).unwrap();
                    c.sock.set_nonblocking(true).unwrap();
                    up.set_nonblocking(true).unwrap();
                    fn push(w: &mut impl Write, mut b: &[u8]) -> bool {
                        while !b.is_empty() {
                            match w.write(b) {
                                Ok(n) => b = &b[n..],
                                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(1)),
                                Err(_) => return false,
                            }
                        }
                        loop {
                            match w.flush() {
                                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(1)),
                                r => return r.is_ok(),
                            }
                        }
                    }
                    let mut buf = [0u8; 9000];
                    loop {
                        for dir in 0..2 {
                            let r = if dir == 0 { c.read(&mut buf) } else { up.read(&mut buf) };
                            match r {
                                Ok(0) => return,
                                Ok(n) => {
                                    let ok = if dir == 0 { push(&mut up, &buf[..n]) } else { push(&mut c, &buf[..n]) };
                                    if !ok {
                                        return;
                                    }
                                }
                                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(1)),
                                Err(_) => return,
                            }
                        }
                    }
                });
            }
        });
        port
    }

    #[test]
    fn works_through_an_encrypted_tunnel() {
        let s = HostServer::start(0, false, "right-pass").unwrap();
        let mut l = login(s.port, "right-pass", None);
        l.target = Target::Tls("localhost".into(), fake_tunnel(s.port));
        let c = Client::connect(l);
        let HostEvent::Knock { conn, tunnel, ip, .. } = until(&s.rx, |e| matches!(e, HostEvent::Knock { .. })) else { panic!() };
        assert_eq!((tunnel, ip.as_str()), (true, "203.0.113.9"));
        let noise: String = (0..400_000u32).map(|i| char::from(b'a' + (i.wrapping_mul(2654435761) >> 27) as u8 % 26)).collect();
        let big = Msg::Project { project: serde_json::Value::String(noise), denied: false, ack: 7 };
        for _ in 0..3 {
            s.send(conn, &big);
        }
        for _ in 0..3 {
            until(&c.rx, |e| matches!(e, ClientEvent::Msg(m) if **m == big));
        }
        for i in 0..200 {
            c.send(&Msg::Ops { seq: i, ack: 0, by: 0, ops: vec![] }, false);
        }
        until(&s.rx, |e| matches!(e, HostEvent::Msg { msg, .. } if matches!(**msg, Msg::Ops { seq: 199, .. })));
    }

    #[test]
    fn guessing_gets_locked() {
        let s = HostServer::start(0, false, "right-pass").unwrap();
        for _ in 0..TRIES {
            let c = Client::connect(login(s.port, "nope", None));
            assert!(matches!(until(&c.rx, |_| true), ClientEvent::Failed(Fail::Password)));
        }
        let c = Client::connect(login(s.port, "right-pass", None));
        assert!(matches!(until(&c.rx, |_| true), ClientEvent::Failed(Fail::Locked)));
    }

    #[test]
    fn a_browser_gets_the_landing_page() {
        let s = HostServer::start(0, false, "x").unwrap();
        let mut c = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
        c.write_all(b"GET / HTTP/1.1\r\nHost: a\r\n\r\n").unwrap();
        let mut t = String::new();
        c.read_to_string(&mut t).unwrap();
        assert!(t.starts_with("HTTP/1.1 200") && t.contains("Nyrex Magic DMX"));
    }

    #[test]
    fn port_is_free_again_after_stop() {
        let s = HostServer::start(0, true, "x").unwrap();
        let p = s.port;
        drop(s);
        assert!(HostServer::start(p, true, "x").is_ok());
    }
}
