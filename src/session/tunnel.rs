use crate::diag::{self, Category};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const API: &str = "https://api.github.com/repos/cloudflare/cloudflared/releases/latest";
const AGENT: &str = concat!("NyrexMagicDMX/", env!("CARGO_PKG_VERSION"));
#[cfg(windows)]
const ASSET: &str = "cloudflared-windows-amd64.exe";
#[cfg(not(windows))]
const ASSET: &str = "cloudflared-linux-amd64";

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Downloading(f32),
    Starting,
    Ready(String),
    Failed(String),
}

pub struct Tunnel {
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

fn dir() -> PathBuf {
    crate::settings::data_dir().join("tools")
}

pub fn program() -> PathBuf {
    if let Some(p) = std::env::var_os("NMDX_CLOUDFLARED") {
        return PathBuf::from(p);
    }
    dir().join(if cfg!(windows) { "cloudflared.exe" } else { "cloudflared" })
}

pub fn installed() -> bool {
    program().is_file()
}

pub fn find_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let url: String = line[start..].chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '/' | '.' | '-')).collect();
    let host = url.trim_start_matches("https://").trim_end_matches('/');
    (host.ends_with(".trycloudflare.com") && host != "api.trycloudflare.com" && !host.contains('/')).then(|| format!("https://{host}"))
}

fn set(state: &Mutex<State>, s: State) {
    *state.lock().unwrap_or_else(|e| e.into_inner()) = s;
    crate::perf::wake_soon(30);
}

fn download(state: &Mutex<State>, stop: &AtomicBool) -> Result<(), String> {
    let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).timeout_read(Duration::from_secs(30)).build();
    let v: serde_json::Value = agent
        .get(API)
        .set("User-Agent", AGENT)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let asset = v
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|a| a.iter().find(|x| x.get("name").and_then(|n| n.as_str()) == Some(ASSET)))
        .ok_or_else(|| format!("{ASSET} not found"))?;
    let text = |k: &str| asset.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string();
    let url = text("browser_download_url");
    if !url.starts_with("https://github.com/cloudflare/cloudflared/") {
        return Err("unexpected download address".into());
    }
    let want = text("digest").strip_prefix("sha256:").map(|s| s.to_ascii_lowercase()).ok_or("the release has no checksum")?;
    let total = asset.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
    let mut reader = agent.get(&url).set("User-Agent", AGENT).call().map_err(|e| e.to_string())?.into_reader();
    std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    let tmp = dir().join("cloudflared.part");
    let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 128 * 1024];
    let mut done = 0u64;
    loop {
        if stop.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(&tmp);
            return Err("stopped".into());
        }
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        done += n as u64;
        if done > 300 << 20 {
            return Err("download too large".into());
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        set(state, State::Downloading(if total > 0 { done as f32 / total as f32 } else { 0.0 }));
    }
    drop(file);
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != want {
        let _ = std::fs::remove_file(&tmp);
        return Err("checksum does not match".into());
    }
    let target = dir().join(if cfg!(windows) { "cloudflared.exe" } else { "cloudflared" });
    let _ = std::fs::remove_file(&target);
    std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
    }
    diag::info(Category::Network, "cloudflared downloaded and checked");
    Ok(())
}

fn spawn(program: &Path, port: u16) -> Result<Child, String> {
    std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    let config = dir().join("tunnel.yml");
    std::fs::write(&config, "# Nyrex Magic DMX\n").map_err(|e| e.to_string())?;
    let mut c = Command::new(program);
    c.arg("tunnel")
        .arg("--no-autoupdate")
        .arg("--config")
        .arg(&config)
        .arg("--url")
        .arg(format!("http://127.0.0.1:{port}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let child = c.spawn().map_err(|e| e.to_string())?;
    #[cfg(windows)]
    job::adopt(&child);
    Ok(child)
}

#[cfg(windows)]
mod job {
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    static JOB: OnceLock<usize> = OnceLock::new();

    pub fn adopt(child: &std::process::Child) {
        unsafe {
            let job = *JOB.get_or_init(|| {
                let j = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(
                    j,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                j as usize
            });
            AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
        }
    }
}

impl Tunnel {
    pub fn start(port: u16) -> Tunnel {
        let state = Arc::new(Mutex::new(State::Starting));
        let stop = Arc::new(AtomicBool::new(false));
        let child: Arc<Mutex<Option<Child>>> = Default::default();
        let (st, sp, ch) = (state.clone(), stop.clone(), child.clone());
        let _ = std::thread::Builder::new().name("tunnel".into()).spawn(move || {
            if !installed() {
                set(&st, State::Downloading(0.0));
                if let Err(e) = download(&st, &sp) {
                    diag::error(Category::Network, format!("cloudflared: {e}"));
                    set(&st, State::Failed(e));
                    return;
                }
            }
            let mut tries = 0;
            while !sp.load(Ordering::Relaxed) {
                set(&st, State::Starting);
                let mut last = String::new();
                match spawn(&program(), port) {
                    Ok(mut c) => {
                        let err = c.stderr.take();
                        *ch.lock().unwrap_or_else(|e| e.into_inner()) = Some(c);
                        if let Some(err) = err {
                            for line in BufReader::new(err).lines().map_while(Result::ok) {
                                if let Some(u) = find_url(&line) {
                                    tries = 0;
                                    diag::info(Category::Network, "tunnel is open");
                                    set(&st, State::Ready(u));
                                } else if line.contains(" ERR ") {
                                    last = line.split_once(" ERR ").map(|x| x.1.trim().chars().take(200).collect()).unwrap_or_default();
                                }
                            }
                        }
                        if let Some(mut c) = ch.lock().unwrap_or_else(|e| e.into_inner()).take() {
                            let _ = c.kill();
                            let _ = c.wait();
                        }
                    }
                    Err(e) => last = e,
                }
                if sp.load(Ordering::Relaxed) {
                    return;
                }
                tries += 1;
                let text = if last.is_empty() { "cloudflared stopped".to_string() } else { last };
                diag::warn(Category::Network, format!("cloudflared: {text}"));
                if tries >= 4 {
                    set(&st, State::Failed(text));
                    return;
                }
                set(&st, State::Starting);
                for _ in 0..tries * 20 {
                    if sp.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        });
        Tunnel { state, stop, child }
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(c) = self.child.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let _ = c.kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_is_found_in_the_output() {
        let line = "2026-12-23T08:32:58Z INF |  https://seasonal-deck-organisms-sf.trycloudflare.com                 |";
        assert_eq!(find_url(line).as_deref(), Some("https://seasonal-deck-organisms-sf.trycloudflare.com"));
        assert_eq!(find_url("ERR failed to request quick Tunnel: Post \"https://api.trycloudflare.com/tunnel\": timeout"), None);
        assert_eq!(find_url("INF Thank you for trying Cloudflare Tunnel. https://developers.cloudflare.com/x"), None);
    }
}
