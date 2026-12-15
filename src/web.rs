use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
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
}

#[derive(Default)]
pub struct Published {
    pub state: String,
    pub layout: String,
    pub layout_rev: u64,
    pub ping: String,
}

pub struct Server {
    pub port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    pub published: Arc<Mutex<Published>>,
    pub rx: Receiver<Cmd>,
    pub clients: Arc<Mutex<HashMap<IpAddr, Instant>>>,
}

fn header(name: &str, value: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("header")
}

fn pin_ok(req: &tiny_http::Request, pin: &str) -> bool {
    if pin.is_empty() {
        return true;
    }
    req.headers().iter().any(|h| h.field.equiv("X-Pin") && h.value.as_str() == pin)
}

fn respond(req: tiny_http::Request, code: u16, ctype: &str, body: Vec<u8>) {
    let resp = tiny_http::Response::from_data(body)
        .with_status_code(code)
        .with_header(header("Content-Type", ctype))
        .with_header(header("Cache-Control", "no-store"))
        .with_header(header("X-Content-Type-Options", "nosniff"));
    let _ = req.respond(resp);
}

fn handle(mut req: tiny_http::Request, pin: &str, published: &Mutex<Published>, tx: &Sender<Cmd>, repaint: &dyn Fn()) {
    let url = req.url().split('?').next().unwrap_or("/").to_string();
    let method = req.method().clone();
    match (method, url.as_str()) {
        (tiny_http::Method::Get, "/") | (tiny_http::Method::Get, "/index.html") => {
            respond(req, 200, "text/html; charset=utf-8", INDEX.as_bytes().to_vec());
        }
        (tiny_http::Method::Get, "/api/ping") => {
            let ok = pin_ok(&req, pin);
            let extra = published.lock().map(|p| p.ping.clone()).unwrap_or_default();
            let extra = if extra.is_empty() { "{}".to_string() } else { extra };
            let body = format!("{{\"pin\":{},\"ok\":{},\"ui\":{}}}", !pin.is_empty(), ok, extra);
            respond(req, 200, "application/json", body.into_bytes());
        }
        (tiny_http::Method::Get, "/api/state") => {
            if !pin_ok(&req, pin) {
                return respond(req, 401, "application/json", b"{\"error\":\"pin\"}".to_vec());
            }
            let body = published.lock().map(|p| p.state.clone()).unwrap_or_default();
            respond(req, 200, "application/json", body.into_bytes());
        }
        (tiny_http::Method::Get, "/api/layout") => {
            if !pin_ok(&req, pin) {
                return respond(req, 401, "application/json", b"{\"error\":\"pin\"}".to_vec());
            }
            let body = published.lock().map(|p| p.layout.clone()).unwrap_or_default();
            respond(req, 200, "application/json", body.into_bytes());
        }
        (tiny_http::Method::Post, "/api/cmd") => {
            if !pin_ok(&req, pin) {
                return respond(req, 401, "application/json", b"{\"error\":\"pin\"}".to_vec());
            }
            let mut body = String::new();
            if req.as_reader().take(16 * 1024).read_to_string(&mut body).is_err() {
                return respond(req, 400, "application/json", b"{\"error\":\"body\"}".to_vec());
            }
            match serde_json::from_str::<Cmd>(&body) {
                Ok(c) => {
                    let _ = tx.send(c);
                    repaint();
                    respond(req, 200, "application/json", b"{\"ok\":true}".to_vec());
                }
                Err(_) => respond(req, 400, "application/json", b"{\"error\":\"cmd\"}".to_vec()),
            }
        }
        _ => respond(req, 404, "text/plain; charset=utf-8", b"Not found".to_vec()),
    }
}

impl Server {
    pub fn start(port: u16, pin: String, repaint: impl Fn() + Send + Sync + 'static) -> Result<Server, String> {
        let server = tiny_http::Server::http(("0.0.0.0", port)).map_err(|e| e.to_string())?;
        let server = Arc::new(server);
        let stop = Arc::new(AtomicBool::new(false));
        let published = Arc::new(Mutex::new(Published::default()));
        let clients: Arc<Mutex<HashMap<IpAddr, Instant>>> = Arc::new(Mutex::new(HashMap::new()));
        let (tx, rx) = channel();
        let (s2, stop2, pub2, cl2, pin2) = (server.clone(), stop.clone(), published.clone(), clients.clone(), pin);
        let repaint = Arc::new(repaint);
        let thread = std::thread::Builder::new()
            .name("web-remote".into())
            .spawn(move || {
                while !stop2.load(Ordering::Relaxed) {
                    let req = match s2.recv_timeout(Duration::from_millis(200)) {
                        Ok(Some(r)) => r,
                        Ok(None) => continue,
                        Err(_) => break,
                    };
                    if let Some(addr) = req.remote_addr() {
                        if let Ok(mut c) = cl2.lock() {
                            c.insert(addr.ip(), Instant::now());
                        }
                    }
                    let tx = tx.clone();
                    let r = repaint.clone();
                    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(req, &pin2, &pub2, &tx, &|| r())));
                    if res.is_err() {
                        crate::diag::error(crate::diag::Category::Network, "web remote request failed");
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Server { port, stop, thread: Some(thread), published, rx, clients })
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

    #[test]
    fn qr_is_square() {
        let (w, m) = qr_modules("http://192.168.0.10:8787").unwrap();
        assert_eq!(m.len(), w * w);
        assert!(w >= 21);
    }
}
