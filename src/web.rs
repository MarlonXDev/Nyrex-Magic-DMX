use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

const INDEX: &str = include_str!("../assets/web/index.html");

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Cmd {
    Press { id: u32, down: bool },
    Slider { id: u32, v: f32 },
    Xy { id: u32, x: f32, y: f32 },
    XyRelease { id: u32 },
    Color { id: u32, c: Option<[u8; 3]> },
    CueGoto { id: u32, step: usize },
    CueGo { id: u32 },
    CueBack { id: u32 },
    CueStop { id: u32 },
    Global { action: String },
    Gm { v: f32 },
    Bpm { v: f32 },
    Show { action: String, id: Option<u32>, pos: Option<f64> },
    Desk { fixture: u32, ch: u16, v: Option<u8> },
    DeskFixture { fixture: u32, v: Option<u8>, kind: Option<String> },
    DeskRelease { fixture: Option<u32> },
    Palette { id: u32, on: bool },
}

#[derive(Default)]
pub struct Published {
    pub state: String,
    pub layout: String,
    pub layout_rev: u64,
    pub ping: String,
    pub desk: String,
}

pub struct Server {
    pub port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    pub published: Arc<Mutex<Published>>,
    pub rx: Receiver<Cmd>,
    pub clients: Arc<Mutex<HashMap<IpAddr, Instant>>>,
    pin: Arc<RwLock<String>>,
    desk_asked: Arc<Mutex<Option<Instant>>>,
}

struct Ctx {
    pin: Arc<RwLock<String>>,
    published: Arc<Mutex<Published>>,
    tx: Sender<Cmd>,
    fails: Mutex<HashMap<IpAddr, (u32, Instant)>>,
    desk_asked: Arc<Mutex<Option<Instant>>>,
    repaint: Arc<dyn Fn() + Send + Sync>,
}

const MAX_FAILS: u32 = 5;
const LOCK_SECS: u64 = 30;

fn header(name: &str, value: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("header")
}

fn respond(req: tiny_http::Request, code: u16, ctype: &str, body: Vec<u8>) {
    let resp = tiny_http::Response::from_data(body)
        .with_status_code(code)
        .with_header(header("Content-Type", ctype))
        .with_header(header("Cache-Control", "no-store"))
        .with_header(header("X-Content-Type-Options", "nosniff"))
        .with_header(header("Referrer-Policy", "no-referrer"));
    let _ = req.respond(resp);
}

fn json(req: tiny_http::Request, code: u16, body: &str) {
    respond(req, code, "application/json", body.as_bytes().to_vec());
}

impl Ctx {
    fn pin(&self) -> String {
        self.pin.read().map(|p| p.clone()).unwrap_or_default()
    }

    fn locked(&self, ip: Option<IpAddr>) -> Option<u64> {
        let ip = ip?;
        let f = self.fails.lock().ok()?;
        let (n, t) = f.get(&ip)?;
        let left = LOCK_SECS.saturating_sub(t.elapsed().as_secs());
        (*n >= MAX_FAILS && left > 0).then_some(left.max(1))
    }

    fn note(&self, ip: Option<IpAddr>, ok: bool) {
        let Some(ip) = ip else { return };
        if let Ok(mut f) = self.fails.lock() {
            if ok {
                f.remove(&ip);
            } else {
                let e = f.entry(ip).or_insert((0, Instant::now()));
                if e.1.elapsed().as_secs() >= LOCK_SECS {
                    *e = (0, Instant::now());
                }
                e.0 += 1;
                e.1 = Instant::now();
            }
        }
    }

    fn authorized(&self, req: &tiny_http::Request) -> bool {
        let pin = self.pin();
        if pin.is_empty() {
            return true;
        }
        let ip = req.remote_addr().map(|a| a.ip());
        if self.locked(ip).is_some() {
            return false;
        }
        req.headers().iter().any(|h| h.field.equiv("X-Pin") && h.value.as_str() == pin)
    }
}

const ICON: &[u8] = include_bytes!("../assets/icon-256.png");
const MANIFEST: &str = r##"{"name":"Nyrex Magic DMX","short_name":"Nyrex DMX","start_url":"/","display":"standalone","background_color":"#101011","theme_color":"#101011","icons":[{"src":"/icon.png","sizes":"256x256","type":"image/png"}]}"##;

fn handle(mut req: tiny_http::Request, c: &Ctx) {
    let url = req.url().split('?').next().unwrap_or("/").to_string();
    let method = req.method().clone();
    let ip = req.remote_addr().map(|a| a.ip());
    use tiny_http::Method::{Get, Post};
    match (method, url.as_str()) {
        (Get, "/") | (Get, "/index.html") => respond(req, 200, "text/html; charset=utf-8", INDEX.as_bytes().to_vec()),
        (Get, "/icon.png") | (Get, "/favicon.ico") | (Get, "/apple-touch-icon.png") => respond(req, 200, "image/png", ICON.to_vec()),
        (Get, "/manifest.webmanifest") => respond(req, 200, "application/manifest+json", MANIFEST.as_bytes().to_vec()),
        (Get, "/api/ping") => {
            let pin = c.pin();
            let ok = c.authorized(&req);
            let extra = c.published.lock().map(|p| p.ping.clone()).unwrap_or_default();
            let extra = if extra.is_empty() { "{}".to_string() } else { extra };
            let lock = c.locked(ip).unwrap_or(0);
            json(
                req,
                200,
                &format!(
                    "{{\"pin\":{},\"ok\":{},\"len\":{},\"lock\":{},\"ui\":{}}}",
                    !pin.is_empty(),
                    ok,
                    pin.chars().count(),
                    lock,
                    extra
                ),
            );
        }
        (Post, "/api/login") => {
            if let Some(left) = c.locked(ip) {
                return json(req, 429, &format!("{{\"ok\":false,\"lock\":{left}}}"));
            }
            let mut body = String::new();
            let _ = req.as_reader().take(256).read_to_string(&mut body);
            let sent = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("pin").and_then(|p| p.as_str()).map(String::from))
                .unwrap_or_default();
            let pin = c.pin();
            let ok = pin.is_empty() || sent == pin;
            c.note(ip, ok);
            if ok {
                json(req, 200, "{\"ok\":true}");
            } else {
                let lock = c.locked(ip).unwrap_or(0);
                json(req, 401, &format!("{{\"ok\":false,\"lock\":{lock}}}"));
            }
        }
        (Get, "/api/state") | (Get, "/api/layout") | (Get, "/api/desk") => {
            if !c.authorized(&req) {
                return json(req, 401, "{\"error\":\"pin\"}");
            }
            if url == "/api/desk" {
                if let Ok(mut d) = c.desk_asked.lock() {
                    *d = Some(Instant::now());
                }
                (c.repaint)();
            }
            let body = c
                .published
                .lock()
                .map(|p| match url.as_str() {
                    "/api/state" => p.state.clone(),
                    "/api/layout" => p.layout.clone(),
                    _ => p.desk.clone(),
                })
                .unwrap_or_default();
            json(req, 200, &body);
        }
        (Post, "/api/cmd") => {
            if !c.authorized(&req) {
                return json(req, 401, "{\"error\":\"pin\"}");
            }
            let mut body = String::new();
            if req.as_reader().take(16 * 1024).read_to_string(&mut body).is_err() {
                return json(req, 400, "{\"error\":\"body\"}");
            }
            match serde_json::from_str::<Cmd>(&body) {
                Ok(cmd) => {
                    let _ = c.tx.send(cmd);
                    (c.repaint)();
                    json(req, 200, "{\"ok\":true}");
                }
                Err(_) => json(req, 400, "{\"error\":\"cmd\"}"),
            }
        }
        _ => respond(req, 404, "text/plain; charset=utf-8", b"Not found".to_vec()),
    }
}

impl Server {
    pub fn start(port: u16, pin: String, repaint: impl Fn() + Send + Sync + 'static) -> Result<Server, String> {
        let server = tiny_http::Server::http(("0.0.0.0", port)).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let published = Arc::new(Mutex::new(Published::default()));
        let clients: Arc<Mutex<HashMap<IpAddr, Instant>>> = Arc::new(Mutex::new(HashMap::new()));
        let pin = Arc::new(RwLock::new(pin));
        let desk_asked = Arc::new(Mutex::new(None));
        let (tx, rx) = channel();
        let ctx = Ctx {
            pin: pin.clone(),
            published: published.clone(),
            tx,
            fails: Mutex::new(HashMap::new()),
            desk_asked: desk_asked.clone(),
            repaint: Arc::new(repaint),
        };
        let (stop2, cl2) = (stop.clone(), clients.clone());
        let thread = std::thread::Builder::new()
            .name("web-remote".into())
            .spawn(move || {
                while !stop2.load(Ordering::Relaxed) {
                    let req = match server.recv_timeout(Duration::from_millis(100)) {
                        Ok(Some(r)) => r,
                        Ok(None) => continue,
                        Err(_) => break,
                    };
                    if let Some(addr) = req.remote_addr() {
                        if let Ok(mut c) = cl2.lock() {
                            c.insert(addr.ip(), Instant::now());
                        }
                    }
                    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(req, &ctx)));
                    if res.is_err() {
                        crate::diag::error(crate::diag::Category::Network, "web remote request failed");
                    }
                }
                drop(server);
            })
            .map_err(|e| e.to_string())?;
        Ok(Server { port, stop, thread: Some(thread), published, rx, clients, pin, desk_asked })
    }

    pub fn set_pin(&self, pin: &str) {
        if let Ok(mut p) = self.pin.write() {
            if *p != pin {
                *p = pin.to_string();
            }
        }
    }

    pub fn desk_wanted(&self) -> bool {
        self.desk_asked.lock().ok().and_then(|d| *d).map(|t| t.elapsed() < Duration::from_secs(3)).unwrap_or(false)
    }

    pub fn active_clients(&self) -> usize {
        self.clients.lock().map(|c| c.values().filter(|t| t.elapsed() < Duration::from_secs(5)).count()).unwrap_or(0)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let wake = std::net::SocketAddr::from(([127, 0, 0, 1], self.port));
        for _ in 0..3 {
            if let Ok(s) = std::net::TcpStream::connect_timeout(&wake, Duration::from_millis(250)) {
                let _ = s.shutdown(std::net::Shutdown::Both);
            }
            std::thread::sleep(Duration::from_millis(30));
            if std::net::TcpListener::bind(("0.0.0.0", self.port)).is_ok() {
                break;
            }
        }
    }
}

pub fn lan_addresses() -> Vec<String> {
    let mut v: Vec<String> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !i.is_loopback())
        .filter_map(|i| match i.ip() {
            IpAddr::V4(a) if !a.is_link_local() => Some(a.to_string()),
            _ => None,
        })
        .collect();
    v.sort_by_key(|a| (!a.starts_with("192.168."), !a.starts_with("10."), a.clone()));
    v.dedup();
    v
}

pub fn qr_modules(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M).ok()?;
    let w = code.width();
    let m = code.to_colors().into_iter().map(|c| c == qrcode::Color::Dark).collect();
    Some((w, m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn get(port: u16, path: &str, pin: Option<&str>) -> (u16, String) {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let pin_h = pin.map(|p| format!("X-Pin: {p}\r\n")).unwrap_or_default();
        write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\n{pin_h}Connection: close\r\n\r\n").unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        let code = out.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0);
        (code, out.split("\r\n\r\n").nth(1).unwrap_or("").to_string())
    }

    fn post(port: u16, body: &str, pin: Option<&str>) -> u16 {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let pin_h = pin.map(|p| format!("X-Pin: {p}\r\n")).unwrap_or_default();
        write!(
            s,
            "POST /api/cmd HTTP/1.1\r\nHost: x\r\n{pin_h}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0)
    }

    #[test]
    fn serves_page_state_and_commands() {
        let port = 18787;
        let srv = Server::start(port, "1234".into(), || {}).unwrap();
        srv.published.lock().unwrap().state = "{\"bpm\":128}".into();
        let (c, body) = get(port, "/", None);
        assert_eq!(c, 200);
        assert!(body.contains("<html"));
        assert_eq!(get(port, "/api/state", None).0, 401);
        assert_eq!(get(port, "/api/state", Some("9999")).0, 401);
        let (c, body) = get(port, "/api/state", Some("1234"));
        assert_eq!(c, 200);
        assert_eq!(body, "{\"bpm\":128}");
        assert_eq!(post(port, "{\"t\":\"press\",\"id\":5,\"down\":true}", Some("1234")), 200);
        assert_eq!(post(port, "{\"t\":\"nonsense\"}", Some("1234")), 400);
        assert_eq!(post(port, "{\"t\":\"gm\",\"v\":0.5}", None), 401);
        let got: Vec<Cmd> = srv.rx.try_iter().collect();
        assert_eq!(got, vec![Cmd::Press { id: 5, down: true }]);
        assert_eq!(get(port, "/nope", None).0, 404);
    }

    fn login(port: u16, pin: &str) -> u16 {
        let body = format!("{{\"pin\":\"{pin}\"}}");
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "POST /api/login HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0)
    }

    #[test]
    fn pin_changes_live_and_locks_after_wrong_tries() {
        let port = 18788;
        let srv = Server::start(port, String::new(), || {}).unwrap();
        assert_eq!(get(port, "/api/state", None).0, 200);
        srv.set_pin("2468");
        assert_eq!(get(port, "/api/state", None).0, 401);
        assert_eq!(get(port, "/api/state", Some("2468")).0, 200);
        assert_eq!(login(port, "2468"), 200);
        for _ in 0..MAX_FAILS {
            assert_eq!(login(port, "0000"), 401);
        }
        assert_eq!(login(port, "2468"), 429);
        assert_eq!(get(port, "/api/state", Some("2468")).0, 401);
        let (c, body) = get(port, "/api/ping", None);
        assert_eq!(c, 200);
        assert!(body.contains("\"lock\":"));
        assert!(!body.contains("\"lock\":0"));
        let mut st = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(st, "GET /icon.png HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap();
        let mut raw = Vec::new();
        st.read_to_end(&mut raw).unwrap();
        assert!(raw.starts_with(b"HTTP/1.1 200"));
        assert!(raw.windows(4).any(|w| w == b"\x89PNG"));
    }

    #[test]
    fn restart_on_same_port() {
        let port = 18789;
        for _ in 0..3 {
            let srv = Server::start(port, "1".into(), || {});
            let srv = srv.expect("port must be free right after the previous server was dropped");
            assert_eq!(get(port, "/api/state", Some("1")).0, 200);
            drop(srv);
        }
    }

    #[test]
    fn effective_pin_rules() {
        use crate::ui::remote_pin;
        assert_eq!(remote_pin("", "1234"), "");
        assert_eq!(remote_pin("12", "1234"), "1234");
        assert_eq!(remote_pin("5678", "1234"), "5678");
        assert_eq!(remote_pin(" 9999 ", ""), "9999");
    }

    #[test]
    fn qr_is_square() {
        let (w, m) = qr_modules("http://192.168.0.10:8787").unwrap();
        assert_eq!(m.len(), w * w);
        assert!(w >= 21);
    }
}
