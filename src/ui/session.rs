use super::{theme, App, Overlay, Tab};
use crate::diag::{self, Category};
use crate::engine::{Snapshot, Values};
use crate::history::Author;
use crate::i18n::{t, tf};
use crate::model::{self, Project};
use crate::patch::{self, Op};
use crate::session::net::{Client, ClientEvent, Fail, HostEvent, HostServer, Login, Target};
use crate::session::rights::{self, Rights};
use crate::session::tunnel::{self, Tunnel};
use crate::session::{crypto, Cursor, Live, Msg, Peer, State as Shared, GUEST_COLORS, HOST_COLOR};
use crate::settings::{BackupAuth, Settings};
use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Knock {
    pub conn: u32,
    pub name: String,
    client: String,
    pub version: String,
    pub ip: String,
    pub tunnel: bool,
    pub backup: bool,
    pub rights: Rights,
}

pub struct Member {
    pub peer: Peer,
    pub conn: Option<u32>,
    client: String,
    token: String,
    ack: u64,
    sent_ack: u64,
    ops_ack: u64,
    pub ip: String,
    pub tunnel: bool,
    gone: Option<Instant>,
    flashing: HashSet<u32>,
}

pub struct Host {
    server: HostServer,
    pub tunnel: Option<Tunnel>,
    pub password: String,
    pub waiting: Vec<Knock>,
    pub members: Vec<Member>,
    next: u32,
    sent: [Option<Arc<Project>>; 2],
    last: Snapshot,
    last_held: Vec<u32>,
    last_soft: HashMap<u32, [f32; 3]>,
    last_state: Instant,
    peers_dirty: bool,
    pub wrong: u32,
    pub handover: Option<Handover>,
    hold_until: Option<Instant>,
    resumed: bool,
    pub link: Option<String>,
}

pub struct Handover {
    pub peer: u32,
    pub name: String,
    project: Box<Project>,
    state: Shared,
    pub changed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Connecting,
    Waiting,
    Joined,
    Reconnecting,
    Failed(&'static str),
}

struct Stash {
    project: Project,
    path: Option<PathBuf>,
    dirty: bool,
    history: crate::history::History,
}

pub struct Guest {
    client: Option<Client>,
    login: Login,
    pub phase: Phase,
    me: u32,
    pub host: String,
    pub peers: Vec<Peer>,
    pub rights: Rights,
    live_seq: u64,
    shadow: Values,
    shadow_soft: HashMap<u32, [f32; 3]>,
    shadow_held: HashSet<u32>,
    missed: HashMap<u32, [f32; 3]>,
    last_live: Instant,
    ops_seq: u64,
    pending: Vec<(u64, Vec<Op>)>,
    stash: Option<Stash>,
    host_ip: Option<String>,
    lost: Option<Instant>,
    next_try: Instant,
    pub active: bool,
    outputs: Option<(Vec<model::Universe>, Vec<model::Universe>)>,
}

struct Pointer {
    cur: Cursor,
    shown: Option<Pos2>,
    seen: Instant,
}

pub struct State {
    pub host: Option<Host>,
    pub guest: Option<Guest>,
    pub error: Option<String>,
    pointers: HashMap<u32, Pointer>,
    panel: Rect,
    sent_cursor: Cursor,
    last_cursor: Instant,
    locks: Vec<(Rect, u32)>,
    animate: bool,
    pub form_link: String,
    pub form_password: String,
    pub form_backup: bool,
    pub form_init: bool,
    pub open_member: Option<u32>,
    pub kick: Option<(u32, bool)>,
    pub ask_tunnel: bool,
    pub copied: Option<(u8, Instant)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            host: None,
            guest: None,
            error: None,
            pointers: HashMap::new(),
            panel: Rect::NOTHING,
            sent_cursor: Cursor::default(),
            last_cursor: Instant::now(),
            locks: Vec::new(),
            animate: false,
            form_link: String::new(),
            form_password: String::new(),
            form_backup: false,
            form_init: false,
            open_member: None,
            kick: None,
            ask_tunnel: false,
            copied: None,
        }
    }
}

const STATE_EVERY: Duration = Duration::from_millis(66);
const LIVE_EVERY: Duration = Duration::from_millis(40);
const TAKEOVER: Duration = Duration::from_millis(3000);
const FORGET: Duration = Duration::from_secs(900);

pub fn my_name(s: &Settings) -> String {
    let n = s.session.name.trim();
    if n.is_empty() {
        t("ses.me")
    } else {
        n.to_string()
    }
}

impl State {
    pub fn is_guest(&self) -> bool {
        self.guest.as_ref().map(|g| g.stash.is_some()).unwrap_or(false)
    }

    pub fn me_id(&self) -> u32 {
        self.guest.as_ref().filter(|g| g.stash.is_some()).map(|g| g.me).unwrap_or(0)
    }

    pub fn me(&self, s: &Settings) -> (u32, String, [u8; 3]) {
        match self.guest.as_ref().filter(|g| g.stash.is_some()) {
            Some(g) => (g.me, my_name(s), g.peers.iter().find(|p| p.id == g.me).map(|p| p.color).unwrap_or(GUEST_COLORS[0])),
            None => (0, my_name(s), HOST_COLOR),
        }
    }

    pub fn own_dirty(&self) -> bool {
        self.guest.as_ref().and_then(|g| g.stash.as_ref()).map(|s| s.dirty).unwrap_or(false)
    }

    pub fn may_edit(&self) -> bool {
        match self.guest.as_ref().filter(|g| g.stash.is_some()) {
            Some(g) => g.active || g.rights.edits(),
            None => true,
        }
    }

    pub fn title(&self) -> String {
        self.guest.as_ref().map(|g| tf("ses.with", &[("name", g.host.clone())])).unwrap_or_default()
    }

    pub fn set_panel(&mut self, r: Rect) {
        self.panel = r;
    }

    pub fn delay(&self) -> Duration {
        if self.animate {
            return Duration::from_millis(33);
        }
        let busy = self.host.as_ref().map(|h| h.members.iter().any(|m| m.conn.is_some()) || h.hold_until.is_some()).unwrap_or(false);
        let waiting = self.guest.as_ref().map(|g| g.phase != Phase::Joined || g.login.backup).unwrap_or(false);
        if waiting || busy {
            Duration::from_millis(250)
        } else {
            Duration::from_secs(5)
        }
    }

    pub fn everyone(&self, s: &Settings) -> Vec<Peer> {
        if let Some(h) = &self.host {
            return host_peers(h, s);
        }
        self.guest.as_ref().map(|g| g.peers.clone()).unwrap_or_default()
    }

    fn color(&self, id: u32) -> [u8; 3] {
        if id == 0 {
            return HOST_COLOR;
        }
        let find = |v: &[Peer]| v.iter().find(|p| p.id == id).map(|p| p.color);
        match (&self.host, &self.guest) {
            (Some(h), _) => h.members.iter().find(|m| m.peer.id == id).map(|m| m.peer.color),
            (_, Some(g)) => find(&g.peers),
            _ => None,
        }
        .unwrap_or(GUEST_COLORS[0])
    }

    fn name(&self, id: u32) -> String {
        match (&self.host, &self.guest) {
            (Some(h), _) => h.members.iter().find(|m| m.peer.id == id).map(|m| m.peer.name.clone()),
            (_, Some(g)) => g.peers.iter().find(|p| p.id == id).map(|p| p.name.clone()),
            _ => None,
        }
        .unwrap_or_default()
    }

    pub fn tab_marks(&self, p: &egui::Painter, rect: Rect, tab: u8) {
        let mut ids: Vec<u32> = self.pointers.iter().filter(|(_, c)| c.cur.tab == tab && !c.cur.away).map(|(i, _)| *i).collect();
        ids.sort();
        let w = 9.0;
        let mut x = rect.center().x - (ids.len() as f32 * (w + 3.0) - 3.0) / 2.0;
        for id in ids {
            p.rect_filled(
                Rect::from_min_size(Pos2::new(x, rect.top() + 3.0), Vec2::new(w, 3.0)),
                egui::CornerRadius::ZERO,
                theme::rgb(self.color(id)),
            );
            x += w + 3.0;
        }
    }

    pub fn guard_input(&self, raw: &mut egui::RawInput) {
        if self.locks.is_empty() {
            return;
        }
        raw.events.retain(|e| match e {
            egui::Event::PointerButton { pos, pressed: true, .. } => !self.locks.iter().any(|l| l.0.contains(*pos)),
            _ => true,
        });
    }
}

fn host_peers(h: &Host, s: &Settings) -> Vec<Peer> {
    let mut v = vec![Peer { id: 0, name: my_name(s), color: HOST_COLOR, rights: Rights::all(), backup: false, online: true }];
    v.extend(h.members.iter().map(|m| Peer { online: m.conn.is_some(), ..m.peer.clone() }));
    v
}

fn soft_delta(old: &HashMap<u32, [f32; 3]>, new: &HashMap<u32, [f32; 3]>) -> Vec<(u32, [f32; 3])> {
    new.iter().filter(|(k, v)| old.get(k) != Some(v)).map(|(k, v)| (*k, *v)).collect()
}

fn held_list(app: &App) -> Vec<u32> {
    let mut v: Vec<u32> = app.held.iter().copied().collect();
    v.sort();
    v
}

pub fn filter_own(app: &App, ops: &[Op]) -> Option<Vec<Op>> {
    let g = app.ses.guest.as_ref().filter(|g| g.stash.is_some() && !g.active)?;
    let ok: Vec<Op> = ops.iter().filter(|o| g.rights.allows(o)).cloned().collect();
    (ok.len() != ops.len()).then_some(ok)
}

fn view_of(app: &App, outputs: bool) -> Project {
    rights::redact(&app.project, outputs)
}

fn broadcast(app: &mut App, by: u32, skip: Option<(u32, u64)>) {
    let project = &app.project;
    let Some(h) = app.ses.host.as_mut() else { return };
    let mut data: [Option<Vec<Op>>; 2] = [None, None];
    for (i, slot) in data.iter_mut().enumerate() {
        let used = h.members.iter().any(|m| m.conn.is_some() && (m.peer.rights.outputs || m.peer.backup) as usize == i);
        if !used {
            h.sent[i] = None;
            continue;
        }
        let new = Arc::new(rights::redact(project, i == 1));
        if let Some(old) = &h.sent[i] {
            let mut old = (**old).clone();
            patch::copy_soft(&new, &mut old);
            *slot = Some(patch::diff_project(&old, &new));
        }
        h.sent[i] = Some(new);
    }
    for m in &mut h.members {
        let Some(conn) = m.conn else { continue };
        let i = (m.peer.rights.outputs || m.peer.backup) as usize;
        if let Some((who, seq)) = skip.filter(|s| s.0 == m.peer.id) {
            debug_assert_eq!(who, m.peer.id);
            m.ops_ack = seq;
            h.server.send(conn, &Msg::Ops { seq: 0, ack: seq, by, ops: Vec::new() });
            continue;
        }
        if let Some(ops) = data[i].as_ref().filter(|o| !o.is_empty()) {
            h.server.send(conn, &Msg::Ops { seq: 0, ack: m.ops_ack, by, ops: ops.clone() });
        }
    }
}

pub fn share_ops(app: &mut App, by: u32, ops: Vec<Op>) {
    if app.blind.is_some() || ops.is_empty() {
        return;
    }
    if app.ses.host.is_some() {
        broadcast(app, by, None);
    } else if let Some(g) = app.ses.guest.as_mut().filter(|g| g.stash.is_some() && !g.active) {
        g.ops_seq += 1;
        g.pending.push((g.ops_seq, ops.clone()));
        if let Some(c) = &g.client {
            c.send(&Msg::Ops { seq: g.ops_seq, ack: 0, by: g.me, ops }, false);
        }
    }
}

pub fn project_replaced(app: &mut App) {
    if app.blind.is_some() || app.ses.host.is_none() {
        return;
    }
    let ids: Vec<u32> =
        app.ses.host.as_ref().map(|h| h.members.iter().filter(|m| m.conn.is_some()).map(|m| m.peer.id).collect()).unwrap_or_default();
    if let Some(h) = app.ses.host.as_mut() {
        h.sent = [None, None];
        h.last_soft.clear();
    }
    for id in ids {
        send_project(app, id, false);
    }
}

fn send_project(app: &mut App, id: u32, denied: bool) {
    let Some(full) =
        app.ses.host.as_ref().and_then(|h| h.members.iter().find(|m| m.peer.id == id)).map(|m| m.peer.rights.outputs || m.peer.backup)
    else {
        return;
    };
    let p = view_of(app, full);
    let value = serde_json::to_value(&p).unwrap_or_default();
    let Some(h) = app.ses.host.as_mut() else { return };
    h.sent[full as usize] = Some(Arc::new(p));
    if let Some(m) = h.members.iter().find(|m| m.peer.id == id) {
        if let Some(c) = m.conn {
            h.server.send(c, &Msg::Project { project: value, denied, ack: m.ops_ack });
        }
    }
}

fn shared_state(app: &App, ack: u64) -> Shared {
    Shared {
        ack,
        engine: app.engine.with(|s| s.snapshot()),
        held: held_list(app),
        soft: patch::soft_values(&app.project).into_iter().collect(),
    }
}

fn welcome(app: &mut App, id: u32) {
    app.commit_now();
    app.push_project();
    let host = my_name(&app.settings);
    let Some(full) =
        app.ses.host.as_ref().and_then(|h| h.members.iter().find(|m| m.peer.id == id)).map(|m| m.peer.rights.outputs || m.peer.backup)
    else {
        return;
    };
    let p = view_of(app, full);
    let project = serde_json::to_value(&p).unwrap_or_default();
    let state = shared_state(app, 0);
    let peers = app.ses.everyone(&app.settings);
    let Some(h) = app.ses.host.as_mut() else { return };
    h.sent[full as usize] = Some(Arc::new(p));
    h.peers_dirty = true;
    let Some(m) = h.members.iter_mut().find(|m| m.peer.id == id) else { return };
    m.ack = 0;
    m.sent_ack = 0;
    m.gone = None;
    if let Some(c) = m.conn {
        h.server.send(c, &Msg::Welcome { you: id, token: m.token.clone(), host, project, state, peers, ack: m.ops_ack });
    }
}

pub fn accept(app: &mut App, conn: u32) {
    let port = app.settings.session.port;
    let Some(h) = app.ses.host.as_mut() else { return };
    let Some(i) = h.waiting.iter().position(|w| w.conn == conn) else { return };
    let w = h.waiting.remove(i);
    let used: Vec<u32> = h.members.iter().map(|m| m.peer.id % model::ID_SLOTS).collect();
    while h.next % model::ID_SLOTS == 0 || used.contains(&(h.next % model::ID_SLOTS)) {
        h.next += 1;
    }
    let id = h.next;
    h.next += 1;
    let token = crypto::token();
    let taken: Vec<[u8; 3]> = h.members.iter().map(|m| m.peer.color).collect();
    let color = GUEST_COLORS.into_iter().find(|c| !taken.contains(c)).unwrap_or(GUEST_COLORS[id as usize % GUEST_COLORS.len()]);
    h.server.allow(id, &token);
    let rights = if w.backup { Rights::default() } else { w.rights };
    let peer = Peer { id, name: w.name.clone(), color, rights, backup: w.backup, online: true };
    diag::info(Category::Network, format!("session: guest {id} joined"));
    h.members.push(Member {
        peer,
        conn: Some(w.conn),
        client: w.client,
        token: token.clone(),
        ack: 0,
        sent_ack: 0,
        ops_ack: 0,
        ip: w.ip,
        tunnel: w.tunnel,
        gone: None,
        flashing: HashSet::new(),
    });
    if w.backup {
        app.settings.session.backup = Some(BackupAuth { peer: id, token, name: w.name });
        app.settings.session.resume = true;
        app.settings.session.port = port;
        app.settings.save();
    }
    welcome(app, id);
}

pub fn refuse(app: &mut App, conn: u32) {
    let Some(h) = app.ses.host.as_mut() else { return };
    h.waiting.retain(|w| w.conn != conn);
    h.server.send(conn, &Msg::Denied);
    h.server.close(conn);
}

pub fn kick(app: &mut App, id: u32, new_password: bool) {
    let Some(h) = app.ses.host.as_mut() else { return };
    let Some(i) = h.members.iter().position(|m| m.peer.id == id) else { return };
    let m = h.members.remove(i);
    h.server.forget(id);
    h.server.ban(&m.client);
    if let Some(c) = m.conn {
        h.server.send(c, &Msg::Kicked);
        h.server.close(c);
    }
    h.peers_dirty = true;
    app.ses.pointers.remove(&id);
    end_flashes(app, m.flashing);
    diag::info(Category::Network, format!("session: guest {id} was removed"));
    if m.peer.backup {
        app.settings.session.backup = None;
        app.settings.session.resume = false;
        app.settings.save();
    }
    if new_password {
        set_password(app, crypto::password());
    }
}

pub fn set_password(app: &mut App, p: String) {
    if let Some(h) = app.ses.host.as_mut() {
        h.server.set_password(&p);
        h.password = p.clone();
    }
    app.settings.session.password = p;
    app.settings.save();
}

pub fn set_rights(app: &mut App, id: u32, r: Rights) {
    let Some(h) = app.ses.host.as_mut() else { return };
    let Some(m) = h.members.iter_mut().find(|m| m.peer.id == id) else { return };
    let outputs = m.peer.rights.outputs != r.outputs;
    m.peer.rights = r;
    h.peers_dirty = true;
    if outputs {
        send_project(app, id, false);
    }
}

pub fn host(app: &mut App) -> bool {
    if app.ses.host.is_some() || app.ses.guest.is_some() {
        return false;
    }
    let s = &mut app.settings.session;
    if s.password.trim().chars().count() < 6 {
        s.password = crypto::password();
    }
    if !s.internet && !s.lan {
        s.lan = true;
    }
    let (port, password, internet, lan) = (s.port, s.password.trim().to_string(), s.internet, s.lan);
    let server = match HostServer::start(port, lan, &password) {
        Ok(s) => s,
        Err(e) => {
            app.ses.error = Some(tf("ses.e_port", &[("p", port.to_string()), ("e", e)]));
            return false;
        }
    };
    app.ses.error = None;
    let tunnel = internet.then(|| Tunnel::start(server.port));
    model::set_id_slot(Some(0));
    diag::info(Category::Network, format!("session: open on port {}", server.port));
    let mut next = 1;
    let mut members = Vec::new();
    if let Some(b) = app.settings.session.backup.clone() {
        server.allow(b.peer, &b.token);
        next = b.peer + 1;
        members.push(Member {
            peer: Peer { id: b.peer, name: b.name, color: GUEST_COLORS[5], rights: Rights::default(), backup: true, online: false },
            conn: None,
            client: String::new(),
            token: b.token,
            ack: 0,
            sent_ack: 0,
            ops_ack: 0,
            ip: String::new(),
            tunnel: false,
            gone: None,
            flashing: HashSet::new(),
        });
    }
    app.ses.host = Some(Host {
        server,
        tunnel,
        password,
        waiting: Vec::new(),
        members,
        next,
        sent: [None, None],
        last: Snapshot::default(),
        last_held: Vec::new(),
        last_soft: HashMap::new(),
        last_state: Instant::now(),
        peers_dirty: true,
        wrong: 0,
        handover: None,
        hold_until: None,
        resumed: false,
        link: None,
    });
    app.settings.save();
    true
}

pub fn stop(app: &mut App) {
    if app.ses.host.take().is_some() {
        app.engine.with(|s| s.muted = false);
        model::set_id_slot(None);
        diag::info(Category::Network, "session: closed");
    }
    app.settings.session.resume = false;
    app.settings.session.backup = None;
    app.settings.save();
    app.ses.pointers.clear();
    app.ses.locks.clear();
    app.ses.kick = None;
}

pub fn resume(app: &mut App) {
    if app.settings.session.client.is_empty() {
        app.settings.session.client = crypto::token();
        app.settings.save();
    }
    if app.settings.session.resume && app.settings.session.backup.is_some() && host(app) {
        app.engine.with(|s| s.muted = true);
        if let Some(h) = app.ses.host.as_mut() {
            h.hold_until = Some(Instant::now() + Duration::from_secs(6));
            h.resumed = true;
        }
    }
}

pub fn shutdown(app: &mut App) {
    if app.ses.guest.is_some() {
        leave(app, None);
    }
    if app.ses.host.is_some() {
        stop(app);
    }
}

pub fn try_join(app: &mut App) {
    if Target::parse(&app.ses.form_link).is_none() {
        app.ses.error = Some(t(Fail::Link.key()));
        return;
    }
    if app.ses.form_password.trim().is_empty() {
        app.ses.error = Some(t("ses.e_need_password"));
        return;
    }
    app.ses.error = None;
    if app.with_live(|a| a.dirty) {
        app.with_live(|a| a.write_version(crate::versions::Kind::Auto));
    }
    join(app);
}

fn join(app: &mut App) {
    super::blind::discard(app);
    let Some(target) = Target::parse(&app.ses.form_link) else { return };
    app.settings.session.last_link = app.ses.form_link.trim().to_string();
    app.settings.save();
    let login = Login {
        target,
        secret: app.ses.form_password.trim().to_string(),
        peer: None,
        name: my_name(&app.settings),
        client: app.settings.session.client.clone(),
        backup: app.ses.form_backup,
    };
    app.ses.guest = Some(Guest {
        client: Some(Client::connect(login.clone())),
        login,
        phase: Phase::Connecting,
        me: 0,
        host: String::new(),
        peers: Vec::new(),
        rights: Rights::default(),
        live_seq: 0,
        shadow: Values::default(),
        shadow_soft: HashMap::new(),
        shadow_held: HashSet::new(),
        missed: HashMap::new(),
        last_live: Instant::now(),
        ops_seq: 0,
        pending: Vec::new(),
        stash: None,
        host_ip: None,
        lost: None,
        next_try: Instant::now(),
        active: false,
        outputs: None,
    });
}

pub fn leave(app: &mut App, why: Option<String>) {
    if app.behind {
        app.drop_blind = true;
    } else {
        super::blind::discard(app);
    }
    let Some(mut g) = app.ses.guest.take() else { return };
    if let Some(c) = g.client.take() {
        c.send(&Msg::Bye, false);
    }
    app.ses.pointers.clear();
    app.ses.locks.clear();
    if let Some(st) = g.stash.take() {
        app.engine.with(|s| {
            s.set_log(false);
            s.stop_all();
            s.muted = true;
        });
        app.set_project(st.project, st.path);
        app.dirty = st.dirty;
        app.history = st.history;
        app.held.clear();
        app.engine.with(|s| {
            s.muted = false;
            s.no_inputs = false;
            s.blackout = false;
            s.grand_master = 1.0;
        });
        model::set_id_slot(None);
    }
    if let Some(w) = why {
        app.message = Some((t("ses.title"), w));
    }
}

fn check_tunnel(app: &mut App) {
    let Some(h) = app.ses.host.as_mut() else { return };
    let link = match h.tunnel.as_ref().map(|t| t.state()) {
        Some(tunnel::State::Ready(u)) => Some(u),
        _ => None,
    };
    if link != h.link {
        let moved = h.link.is_some() && link.is_some();
        h.link = link;
        if moved {
            app.notice(t("ses.new_link"));
        }
    }
}

pub fn tick(app: &mut App, ctx: &egui::Context) {
    crate::perf::set_fps(app.settings.ui_fps);
    if app.ses.host.is_some() {
        host_tick(app, ctx);
    } else if app.ses.guest.is_some() {
        guest_tick(app);
    }
}

fn host_tick(app: &mut App, ctx: &egui::Context) {
    check_tunnel(app);
    let events: Vec<HostEvent> = app.ses.host.as_ref().map(|h| h.server.rx.try_iter().take(2000).collect()).unwrap_or_default();
    for e in events {
        match e {
            HostEvent::Knock { conn, name, client, version, ip, tunnel, backup } => {
                let default = app.settings.session.rights;
                let max = app.settings.session.max_guests as usize;
                let Some(h) = app.ses.host.as_mut() else { return };
                let online = h.members.iter().filter(|m| m.conn.is_some()).count();
                let same = h.waiting.iter().filter(|w| w.ip == ip).count();
                if online >= max || h.waiting.len() >= 20 || same >= 3 || (backup && tunnel) {
                    h.server.send(conn, &Msg::Busy);
                    h.server.close(conn);
                    continue;
                }
                let name = if name.is_empty() { t("ses.guest") } else { name };
                h.server.send(conn, &Msg::Waiting);
                h.waiting.push(Knock { conn, name, client, version, ip, tunnel, backup, rights: default });
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
            }
            HostEvent::Back { conn, peer } => {
                let Some(h) = app.ses.host.as_mut() else { return };
                match h.members.iter_mut().find(|m| m.peer.id == peer) {
                    Some(m) => {
                        if let Some(old) = m.conn.replace(conn) {
                            h.server.close(old);
                        }
                        welcome(app, peer);
                    }
                    None => h.server.close(conn),
                }
            }
            HostEvent::Left { conn } => {
                let Some(h) = app.ses.host.as_mut() else { return };
                h.waiting.retain(|w| w.conn != conn);
                if let Some(m) = h.members.iter_mut().find(|m| m.conn == Some(conn)) {
                    m.conn = None;
                    m.gone = Some(Instant::now());
                    let id = m.peer.id;
                    let flashing = std::mem::take(&mut m.flashing);
                    h.peers_dirty = true;
                    app.ses.pointers.remove(&id);
                    end_flashes(app, flashing);
                }
            }
            HostEvent::BadPassword => {
                if let Some(h) = app.ses.host.as_mut() {
                    h.wrong += 1;
                }
            }
            HostEvent::Msg { conn, msg } => {
                let id = app.ses.host.as_ref().and_then(|h| h.members.iter().find(|m| m.conn == Some(conn))).map(|m| m.peer.id);
                if let Some(id) = id {
                    host_msg(app, id, *msg);
                }
            }
        }
    }
    let Some(h) = app.ses.host.as_mut() else { return };
    let before = h.members.len();
    let gone: Vec<u32> = h
        .members
        .iter()
        .filter(|m| !m.peer.backup && m.conn.is_none() && m.gone.map(|g| g.elapsed() > FORGET).unwrap_or(false))
        .map(|m| m.peer.id)
        .collect();
    for id in &gone {
        h.server.forget(*id);
    }
    h.members.retain(|m| !gone.contains(&m.peer.id));
    h.peers_dirty |= h.members.len() != before;
    if let Some(u) = h.hold_until {
        if h.handover.is_some() {
            h.hold_until = None;
        } else if Instant::now() > u {
            h.hold_until = None;
            app.engine.with(|s| s.muted = false);
        }
    }
    publish(app);
}

fn end_flashes(app: &mut App, ids: HashSet<u32>) {
    if !ids.is_empty() {
        app.engine.with(|s| ids.iter().for_each(|f| s.flash(*f, false)));
    }
}

fn publish(app: &mut App) {
    let due =
        app.ses.host.as_ref().map(|h| h.last_state.elapsed() >= STATE_EVERY && h.members.iter().any(|m| m.conn.is_some())).unwrap_or(false);
    let peers = app.ses.host.as_ref().map(|h| h.peers_dirty).unwrap_or(false).then(|| app.ses.everyone(&app.settings));
    if let Some(p) = peers {
        let Some(h) = app.ses.host.as_mut() else { return };
        h.peers_dirty = false;
        let msg = HostServer::encode(&Msg::Peers(p));
        for m in h.members.iter().filter_map(|m| m.conn) {
            h.server.send_raw(m, msg.clone(), false);
        }
    }
    if !due {
        return;
    }
    let snap = app.engine.with(|s| s.snapshot());
    let held = held_list(app);
    let soft = patch::soft_values(&app.project);
    let Some(h) = app.ses.host.as_mut() else { return };
    let moved = soft_delta(&h.last_soft, &soft);
    let changed = !snap.same_state(&h.last) || held != h.last_held || !moved.is_empty() || h.last_state.elapsed() > Duration::from_secs(2);
    for m in &mut h.members {
        if let Some(c) = m.conn.filter(|_| changed || m.sent_ack != m.ack) {
            m.sent_ack = m.ack;
            h.server.send(c, &Msg::State(Shared { ack: m.ack, engine: snap.clone(), held: held.clone(), soft: moved.clone() }));
        }
    }
    if changed {
        h.last = snap;
        h.last_held = held;
        h.last_soft = soft;
        h.last_state = Instant::now();
    }
}

fn host_msg(app: &mut App, id: u32, msg: Msg) {
    let Some(rights) = app.ses.host.as_ref().and_then(|h| h.members.iter().find(|m| m.peer.id == id)).map(|m| m.peer.rights) else {
        return;
    };
    match msg {
        Msg::Ops { seq, ops, .. } => {
            app.commit_now();
            if ops.iter().any(|o| !rights.allows(o)) {
                if let Some(m) = app.ses.host.as_mut().and_then(|h| h.members.iter_mut().find(|m| m.peer.id == id)) {
                    m.ops_ack = seq;
                }
                return send_project(app, id, true);
            }
            let before = app.project.clone();
            patch::apply_project(&mut app.project, &ops);
            let wanted = app.project.clone();
            rights::protect(&before, &mut app.project, &rights);
            let fwd = patch::diff_project(&before, &app.project);
            let back = patch::diff_project(&app.project, &before);
            let author = Author { id, name: app.ses.name(id), color: app.ses.color(id) };
            app.history.record_remote(author, &before, &app.project, fwd, back);
            app.base = Arc::new(app.project.clone());
            app.dirty = true;
            app.rev += 1;
            app.committed_rev = app.rev;
            app.fix_selection();
            broadcast(app, id, Some((id, seq)));
            if rights::redact(&wanted, rights.outputs) != rights::redact(&app.project, rights.outputs) {
                send_project(app, id, false);
            }
        }
        Msg::Live(mut l) => {
            l.cmds.retain(|c| if c.is_master() { rights.master } else { rights.operate });
            if !rights.master {
                l.values.gm = None;
                l.values.blackout = None;
            }
            if !rights.operate {
                l.values = crate::engine::ValuesDelta { gm: l.values.gm, blackout: l.values.blackout, ..Default::default() };
                l.soft.clear();
                l.held.clear();
            }
            let flashes: Vec<(u32, bool)> =
                l.cmds.iter().filter_map(|c| if let crate::engine::LiveCmd::Flash(f, on) = c { Some((*f, *on)) } else { None }).collect();
            app.push_project();
            app.engine.with(|s| {
                for c in l.cmds {
                    s.run_cmd(c);
                }
                s.apply_delta(&l.values);
            });
            patch::apply_soft(&mut app.project, &l.soft);
            for (k, on) in l.held {
                if on {
                    app.held.insert(k);
                } else {
                    app.held.remove(&k);
                }
            }
            if let Some(h) = app.ses.host.as_mut() {
                if let Some(m) = h.members.iter_mut().find(|m| m.peer.id == id) {
                    m.ack = l.seq;
                    for (f, on) in flashes {
                        if on {
                            m.flashing.insert(f);
                        } else {
                            m.flashing.remove(&f);
                        }
                    }
                }
            }
        }
        Msg::Cursor(mut c) => {
            c.by = id;
            point(app, c.clone());
            relay(app, &c, Some(id));
        }
        Msg::Bye => {
            let Some(h) = app.ses.host.as_mut() else { return };
            if let Some(i) = h.members.iter().position(|m| m.peer.id == id) {
                if h.members[i].peer.backup {
                    app.settings.session.backup = None;
                    app.settings.session.resume = false;
                    app.settings.save();
                }
                h.server.forget(id);
                let m = h.members.remove(i);
                h.peers_dirty = true;
                end_flashes(app, m.flashing);
            }
            app.ses.pointers.remove(&id);
        }
        Msg::Taken { project, state } => {
            if !app.ses.host.as_ref().map(|h| h.resumed).unwrap_or(false) {
                return release(app, id);
            }
            let Ok(mut p) = serde_json::from_value::<Project>(project) else { return };
            app.commit_now();
            let mut mine = rights::redact(&app.project, true);
            patch::copy_soft(&p, &mut mine);
            let changed = !patch::diff_project(&mine, &p).is_empty();
            p.next_id = p.next_id.max(app.project.next_id);
            app.engine.with(|s| s.muted = true);
            let name = app.ses.name(id);
            if let Some(h) = app.ses.host.as_mut() {
                h.handover = Some(Handover { peer: id, name, project: Box::new(p), state, changed });
            }
        }
        _ => {}
    }
}

pub fn take_back(app: &mut App, with_changes: bool) {
    let Some(o) = app.ses.host.as_mut().and_then(|h| h.handover.take()) else { return };
    if with_changes {
        app.commit_now();
        let before = app.project.clone();
        let mine = rights::redact(&before, true);
        let ops = patch::diff_project(&mine, &o.project);
        patch::apply_project(&mut app.project, &ops);
        rights::protect(&before, &mut app.project, &Rights::all());
        app.adopt();
    }
    app.push_project();
    patch::apply_soft(&mut app.project, &o.state.soft);
    app.held = o.state.held.iter().copied().collect();
    app.engine.with(|s| {
        s.apply_snapshot(&o.state.engine);
        s.muted = false;
    });
    if let Some(h) = app.ses.host.as_mut() {
        h.resumed = false;
    }
    release(app, o.peer);
    diag::info(Category::Network, "session: control is back on this PC");
}

fn release(app: &mut App, id: u32) {
    if let Some(h) = app.ses.host.as_ref() {
        if let Some(c) = h.members.iter().find(|m| m.peer.id == id).and_then(|m| m.conn) {
            h.server.send(c, &Msg::Release);
        }
    }
    welcome(app, id);
}

fn relay(app: &mut App, c: &Cursor, from: Option<u32>) {
    let Some(h) = app.ses.host.as_mut() else { return };
    let data = HostServer::encode(&Msg::Cursor(c.clone()));
    for m in &h.members {
        if let Some(conn) = m.conn.filter(|_| Some(m.peer.id) != from && !m.peer.backup) {
            h.server.send_raw(conn, data.clone(), true);
        }
    }
}

fn point(app: &mut App, c: Cursor) {
    let e = app.ses.pointers.entry(c.by).or_insert_with(|| Pointer { cur: c.clone(), shown: None, seen: Instant::now() });
    if e.cur.tab != c.tab || e.cur.page != c.page || c.away {
        e.shown = None;
    }
    e.cur = c;
    e.seen = Instant::now();
}

fn enter(app: &mut App, project: Project) {
    let first = app.ses.guest.as_ref().map(|g| g.stash.is_none()).unwrap_or(false);
    if first {
        let st =
            Stash { project: app.project.clone(), path: app.path.clone(), dirty: app.dirty, history: std::mem::take(&mut app.history) };
        app.engine.with(|s| {
            s.muted = true;
            s.no_inputs = true;
        });
        if let Some(g) = app.ses.guest.as_mut() {
            g.stash = Some(st);
        }
        app.set_project(project, None);
        app.overlay = None;
        app.held.clear();
    } else {
        replace(app, project);
    }
    app.engine.with(|s| s.set_log(true));
}

fn replace(app: &mut App, project: Project) {
    app.project = project;
    app.base = Arc::new(app.project.clone());
    app.rev += 1;
    app.committed_rev = app.rev;
    app.push_project();
    app.fix_selection();
}

fn follow(app: &mut App, s: Shared, full: bool) {
    let Some(g) = app.ses.guest.as_mut() else { return };
    if g.active {
        return;
    }
    if !full && s.ack < g.live_seq {
        g.missed.extend(s.soft);
        return;
    }
    let mut soft = std::mem::take(&mut g.missed);
    soft.extend(s.soft);
    let soft: Vec<(u32, [f32; 3])> = soft.into_iter().collect();
    let held: HashSet<u32> = s.held.iter().copied().collect();
    g.shadow_held = held.clone();
    g.shadow = s.engine.values.clone();
    for (k, v) in &soft {
        g.shadow_soft.insert(*k, *v);
    }
    app.held = held;
    patch::apply_soft(&mut app.project, &soft);
    app.push_project();
    app.engine.with(|e| e.apply_snapshot(&s.engine));
}

fn guest_msg(app: &mut App, msg: Msg) {
    match msg {
        Msg::Waiting => set_phase(app, Phase::Waiting),
        Msg::Denied => leave(app, Some(t("ses.denied"))),
        Msg::Busy => leave(app, Some(t("ses.busy"))),
        Msg::Kicked => leave(app, Some(t("ses.kicked"))),
        Msg::Bye => {
            if app.ses.guest.as_ref().map(|g| !g.active).unwrap_or(false) {
                leave(app, Some(t("ses.ended")));
            }
        }
        Msg::Welcome { you, token, host, project, state, peers, ack } => {
            let Ok(p) = serde_json::from_value::<Project>(project) else {
                return leave(app, Some(t(Fail::Version.key())));
            };
            let Some(g) = app.ses.guest.as_mut() else { return };
            g.me = you;
            g.host = host;
            g.login.secret = token;
            g.login.peer = Some(you);
            g.phase = Phase::Joined;
            g.lost = None;
            g.live_seq = 0;
            g.rights = peers.iter().find(|p| p.id == you).map(|p| p.rights).unwrap_or_default();
            g.peers = peers;
            g.pending.retain(|x| x.0 > ack);
            if g.active {
                let mut mine = app.project.clone();
                if let Some((original, mapped)) = g.outputs.as_ref().filter(|o| o.1 == mine.universes) {
                    debug_assert_eq!(original.len(), mapped.len());
                    mine.universes = original.clone();
                }
                let value = serde_json::to_value(&mine).unwrap_or_default();
                let state = shared_state(app, 0);
                if let Some(c) = app.ses.guest.as_ref().and_then(|g| g.client.as_ref()) {
                    c.send(&Msg::Taken { project: value, state }, false);
                }
                return;
            }
            model::set_id_slot(Some(you));
            let redo = std::mem::take(&mut g.pending);
            g.shadow_soft = patch::soft_values(&p);
            enter(app, p);
            follow(app, state, true);
            for (_, ops) in redo {
                patch::apply_project(&mut app.project, &ops);
            }
            app.touch();
            app.commit_now();
            app.dirty = false;
        }
        Msg::Peers(p) => {
            if let Some(g) = app.ses.guest.as_mut() {
                g.rights = p.iter().find(|x| x.id == g.me).map(|x| x.rights).unwrap_or_default();
                let ids: HashSet<u32> = p.iter().filter(|x| x.online).map(|x| x.id).collect();
                g.peers = p;
                app.ses.pointers.retain(|k, _| ids.contains(k));
            }
        }
        Msg::Project { project, denied, ack } => {
            let Ok(p) = serde_json::from_value::<Project>(project) else { return };
            if let Some(g) = app.ses.guest.as_mut() {
                if g.active {
                    return;
                }
                g.pending.retain(|x| x.0 > ack);
                g.shadow_soft = patch::soft_values(&p);
            }
            app.with_live(|a| replace(a, p));
            if denied {
                app.notice(t("ses.not_allowed"));
            }
        }
        Msg::Ops { by, ops, ack, .. } => {
            if app.ses.guest.as_ref().map(|g| g.active || g.stash.is_none()).unwrap_or(true) {
                return;
            }
            app.commit_now();
            let author = Author {
                id: by,
                name: if by == 0 { app.ses.guest.as_ref().map(|g| g.host.clone()).unwrap_or_default() } else { app.ses.name(by) },
                color: app.ses.color(by),
            };
            let Some(g) = app.ses.guest.as_mut() else { return };
            g.pending.retain(|x| x.0 > ack);
            if ops.is_empty() {
                return;
            }
            let mine: Vec<Op> = g.pending.iter().flat_map(|x| x.1.clone()).collect();
            let before = app.project.clone();
            patch::apply_project(&mut app.project, &ops);
            patch::apply_project(&mut app.project, &mine);
            let fwd = patch::diff_project(&before, &app.project);
            let back = patch::diff_project(&app.project, &before);
            app.history.record_remote(author, &before, &app.project, fwd, back);
            app.base = Arc::new(app.project.clone());
            app.rev += 1;
            app.committed_rev = app.rev;
            app.fix_selection();
        }
        Msg::State(s) => follow(app, s, false),
        Msg::Cursor(c) => point(app, c),
        Msg::Release => {
            app.engine.with(|s| s.muted = true);
            if let Some(g) = app.ses.guest.as_mut() {
                g.active = false;
                g.pending.clear();
                g.outputs = None;
            }
        }
        _ => {}
    }
}

fn set_phase(app: &mut App, p: Phase) {
    if let Some(g) = app.ses.guest.as_mut() {
        g.phase = p;
    }
}

fn guest_tick(app: &mut App) {
    let events: Vec<ClientEvent> =
        app.ses.guest.as_ref().and_then(|g| g.client.as_ref()).map(|c| c.rx.try_iter().take(2000).collect()).unwrap_or_default();
    if events.iter().any(|e| matches!(e, ClientEvent::Msg(m) if matches!(**m, Msg::State(_)))) {
        send_live(app, true);
    }
    for e in events {
        match e {
            ClientEvent::Connected { host_ip } => {
                if let Some(g) = app.ses.guest.as_mut() {
                    g.host_ip = host_ip.or(g.host_ip.take());
                }
            }
            ClientEvent::Msg(m) => guest_msg(app, *m),
            ClientEvent::Failed(f) => {
                let Some(g) = app.ses.guest.as_mut() else { return };
                g.client = None;
                if g.stash.is_none() {
                    g.phase = Phase::Failed(f.key());
                } else if matches!(f, Fail::Expired) && !g.login.backup {
                    return leave(app, Some(t("ses.ended")));
                } else {
                    g.next_try = Instant::now() + Duration::from_millis(if g.login.backup { 700 } else { 2000 });
                }
            }
            ClientEvent::Lost => {
                let Some(g) = app.ses.guest.as_mut() else { return };
                g.client = None;
                if g.stash.is_none() {
                    g.phase = Phase::Failed(Fail::Unreachable.key());
                } else {
                    g.phase = Phase::Reconnecting;
                    g.lost.get_or_insert_with(Instant::now);
                    g.next_try = Instant::now() + Duration::from_millis(300);
                    app.ses.pointers.clear();
                }
            }
        }
        if app.ses.guest.is_none() {
            return;
        }
    }
    let auto = app.settings.session.takeover_auto;
    let Some(g) = app.ses.guest.as_mut() else { return };
    if g.stash.is_some() && g.client.is_none() && Instant::now() >= g.next_try {
        g.client = Some(Client::connect(g.login.clone()));
    }
    if g.login.backup && !g.active && auto && g.lost.map(|l| l.elapsed() > TAKEOVER).unwrap_or(false) {
        take_over(app);
    }
    send_live(app, false);
}

pub fn take_over(app: &mut App) {
    let map = app.settings.session.takeover_to_host;
    let Some(g) = app.ses.guest.as_mut().filter(|g| g.stash.is_some() && g.login.backup && !g.active) else { return };
    g.active = true;
    let ip = g.host_ip.clone();
    let original = app.project.universes.clone();
    for o in app.project.universes.iter_mut().flat_map(|u| u.outputs.iter_mut()) {
        o.interface = String::new();
        let local = o.target.trim().starts_with("127.") || o.target.trim().eq_ignore_ascii_case("localhost");
        if let Some(ip) = ip.as_ref().filter(|i| local && map && !i.starts_with("127.")) {
            o.target = ip.clone();
        }
    }
    let mapped = app.project.universes.clone();
    if let Some(g) = app.ses.guest.as_mut() {
        g.outputs = Some((original, mapped));
    }
    app.engine.with(|s| {
        s.take_log();
        s.set_log(false);
    });
    app.rev += 1;
    app.push_project();
    app.base = Arc::new(app.project.clone());
    app.committed_rev = app.rev;
    app.engine.with(|s| s.muted = false);
    diag::warn(Category::Network, "session: the host is gone, this PC sends DMX now");
}

fn send_live(app: &mut App, now: bool) {
    let ready = app
        .ses
        .guest
        .as_ref()
        .map(|g| g.phase == Phase::Joined && !g.active && (now || g.last_live.elapsed() >= LIVE_EVERY))
        .unwrap_or(false);
    if !ready {
        return;
    }
    let (cmds, values) = app.engine.with(|s| (s.take_log(), s.values()));
    let soft = patch::soft_values(&app.project);
    let held = app.held.clone();
    let Some(g) = app.ses.guest.as_mut() else { return };
    g.last_live = Instant::now();
    let l = Live {
        seq: g.live_seq + 1,
        cmds,
        values: g.shadow.delta(&values),
        soft: soft_delta(&g.shadow_soft, &soft),
        held: held.symmetric_difference(&g.shadow_held).map(|k| (*k, held.contains(k))).collect(),
    };
    if l.is_empty() {
        return;
    }
    let master = l.values.touches_master() || l.cmds.iter().any(|c| c.is_master());
    let other = l.values.bpm.is_some()
        || !l.values.programmer.is_empty()
        || !l.values.intensity.is_empty()
        || !l.values.speed.is_empty()
        || l.cmds.iter().any(|c| !c.is_master())
        || !l.soft.is_empty()
        || !l.held.is_empty();
    let denied = (master && !g.rights.master) || (other && !g.rights.operate);
    g.live_seq += 1;
    g.shadow = values;
    g.shadow_soft = soft;
    g.shadow_held = held;
    if let Some(c) = &g.client {
        c.send(&Msg::Live(l), false);
    }
    if denied {
        app.notice(t("ses.not_allowed"));
    }
}

fn drag_target(app: &App, ctx: &egui::Context) -> Option<u64> {
    if let Some(c) = app.show_ui.dragging().filter(|_| app.tab == Tab::Show) {
        return Some(egui::Id::new(("clip", c)).value());
    }
    if !ctx.input(|i| i.pointer.any_down()) {
        return if ctx.wants_keyboard_input() { ctx.memory(|m| m.focused()).map(|i| i.value()) } else { None };
    }
    ctx.dragged_id().or_else(|| ctx.viewport(|v| v.hits.click.map(|w| w.id))).map(|i| i.value())
}

fn small_enough(r: Rect, panel: Rect) -> bool {
    r.is_positive() && r.area() < panel.area() * 0.3
}

fn my_cursor(app: &App, ctx: &egui::Context) -> Cursor {
    let panel = app.ses.panel;
    let tab = app.tab as u8;
    let page = if app.tab == Tab::Console { app.vc.page as u32 } else { 0 };
    let away = Cursor { tab, page, away: true, ..Default::default() };
    if app.blind.is_some() || app.overlay.is_some() || !app.settings.session.cursors {
        return away;
    }
    let Some(pos) = ctx.input(|i| i.pointer.latest_pos().filter(|_| i.viewport().focused.unwrap_or(true))) else {
        return Cursor { hold: drag_target(app, ctx), ..Cursor { tab, page, rel: [-1.0; 2], ..Default::default() } };
    };
    let rel = (pos - panel.min) / panel.size().max(Vec2::splat(1.0));
    let mut c = Cursor { tab, page, rel: [rel.x, rel.y], hold: drag_target(app, ctx), ..Default::default() };
    if let Some((r, o)) = app.vc.view.filter(|v| app.tab == Tab::Console && v.0.contains(pos)) {
        let _ = r;
        c.canvas = Some([pos.x - o.x, pos.y - o.y]);
    } else if let Some((r, scroll, zoom, vs)) = app.show_ui.view.filter(|v| app.tab == Tab::Show && v.0.contains(pos)) {
        c.canvas = Some([(scroll + ((pos.x - r.left()) / zoom) as f64) as f32, pos.y - r.top() + vs]);
    } else if app.tab != Tab::Stage {
        c.anchor = ctx.viewport(|v| {
            v.hits
                .contains_pointer
                .iter()
                .filter(|w| small_enough(w.rect, panel))
                .min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
                .map(|w| (w.id.value(), (pos.x - w.rect.left()) / w.rect.width(), (pos.y - w.rect.top()) / w.rect.height()))
        });
    }
    c
}

fn send_cursor(app: &mut App, ctx: &egui::Context) {
    if app.ses.last_cursor.elapsed() < Duration::from_millis(45) {
        return;
    }
    let live = app.ses.host.as_ref().map(|h| h.members.iter().any(|m| m.conn.is_some() && !m.peer.backup)).unwrap_or(false)
        || app.ses.guest.as_ref().map(|g| g.phase == Phase::Joined).unwrap_or(false);
    if !live {
        return;
    }
    let mut c = my_cursor(app, ctx);
    c.by = app.ses.me_id();
    if c == app.ses.sent_cursor && app.ses.last_cursor.elapsed() < Duration::from_secs(3) {
        return;
    }
    app.ses.last_cursor = Instant::now();
    app.ses.sent_cursor = c.clone();
    if app.ses.host.is_some() {
        relay(app, &c, None);
    } else if let Some(cl) = app.ses.guest.as_ref().and_then(|g| g.client.as_ref()) {
        cl.send(&Msg::Cursor(c), true);
    }
}

fn place(app: &App, c: &Cursor, rects: &HashMap<u64, Rect>) -> Option<Pos2> {
    let panel = app.ses.panel;
    if let Some([x, y]) = c.canvas {
        return match app.tab {
            Tab::Console => app.vc.view.map(|(r, o)| (r, o + Vec2::new(x, y))),
            Tab::Show => app
                .show_ui
                .view
                .map(|(r, scroll, zoom, vs)| (r, Pos2::new(r.left() + ((x as f64 - scroll) * zoom as f64) as f32, r.top() + y - vs))),
            _ => None,
        }
        .filter(|(r, p)| r.expand(2.0).contains(*p))
        .map(|x| x.1);
    }
    if let Some((id, x, y)) = c.anchor {
        if let Some(r) = rects.get(&id) {
            return Some(r.min + Vec2::new(x * r.width(), y * r.height()));
        }
    }
    let p = panel.min + Vec2::new(c.rel[0], c.rel[1]) * panel.size();
    ctx_rect(panel).contains(p).then_some(p)
}

fn ctx_rect(panel: Rect) -> Rect {
    Rect::from_min_max(Pos2::ZERO, panel.max + Vec2::splat(40.0))
}

fn arrow(p: &egui::Painter, at: Pos2, col: Color32) {
    let pts = [(0.0, 0.0), (0.0, 15.0), (3.7, 11.7), (6.3, 17.3), (8.9, 16.1), (6.4, 10.7), (11.0, 10.7)];
    let v: Vec<Pos2> = pts.iter().map(|(x, y)| at + Vec2::new(*x, *y)).collect();
    p.add(egui::Shape::convex_polygon(vec![v[0], v[1], v[2], v[6]], col, egui::Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![v[2], v[3], v[4], v[5]], col, egui::Stroke::NONE));
    p.add(egui::Shape::closed_line(v, egui::Stroke::new(1.0_f32, Color32::from_black_alpha(210))));
}

fn name_tag(p: &egui::Painter, at: Pos2, name: &str, col: Color32) {
    let g = p.layout_no_wrap(name.to_string(), FontId::proportional(11.5), Color32::BLACK);
    let r = Rect::from_min_size(at, g.size() + Vec2::new(10.0, 4.0));
    p.rect_filled(r, theme::R, col);
    p.galley(r.min + Vec2::new(5.0, 2.0), g, Color32::BLACK);
}

pub fn overlay(app: &mut App, ctx: &egui::Context) {
    super::session_page::popups(app, ctx);
    app.ses.animate = false;
    app.ses.locks.clear();
    if app.ses.host.is_none() && app.ses.guest.is_none() {
        return;
    }
    send_cursor(app, ctx);
    if app.ses.pointers.is_empty() {
        return;
    }
    let panel = app.ses.panel;
    let mut rects: HashMap<u64, Rect> = HashMap::new();
    ctx.viewport(|v| {
        for (_, list) in v.this_pass.widgets.layers() {
            for w in list {
                rects.insert(w.id.value(), w.rect);
            }
        }
    });
    if app.tab == Tab::Show {
        for (r, id) in &app.show_ui.clip_rects {
            rects.insert(egui::Id::new(("clip", *id)).value(), *r);
        }
    }
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("session_cursors")));
    let tab = app.tab as u8;
    let page = if app.tab == Tab::Console { app.vc.page as u32 } else { 0 };
    let covered = app.overlay.is_some();
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    let mut ids: Vec<u32> = app.ses.pointers.keys().copied().collect();
    ids.sort();
    for id in ids {
        let Some(c) = app.ses.pointers.get(&id).map(|x| x.cur.clone()) else { continue };
        if c.away || c.tab != tab || c.page != page || covered {
            continue;
        }
        let col = theme::rgb(app.ses.color(id));
        let name = if id == 0 { app.ses.guest.as_ref().map(|g| g.host.clone()).unwrap_or_default() } else { app.ses.name(id) };
        if let Some(r) = c.hold.and_then(|h| rects.get(&h)).copied().filter(|r| small_enough(*r, panel)) {
            p.rect_stroke(r.expand(1.0), theme::R, egui::Stroke::new(2.0_f32, col), egui::StrokeKind::Outside);
            app.ses.locks.push((r, id));
        }
        if !app.settings.session.cursors || c.rel[0] < -0.5 {
            continue;
        }
        let Some(goal) = place(app, &c, &rects) else { continue };
        let Some(e) = app.ses.pointers.get_mut(&id) else { continue };
        let at = match e.shown {
            Some(o) if (goal - o).length() > 0.5 && (goal - o).length() < 1200.0 => {
                app.ses.animate = true;
                o + (goal - o) * (1.0 - (-dt * 18.0).exp())
            }
            _ => goal,
        };
        e.shown = Some(at);
        arrow(&p, at, col);
        name_tag(&p, at + Vec2::new(12.0, 16.0), &name, col);
    }
}

pub fn badge(app: &mut App, ui: &mut egui::Ui) {
    let peers = app.ses.everyone(&app.settings);
    let waiting = app.ses.host.as_ref().map(|h| h.waiting.len()).unwrap_or(0);
    let active = app.ses.host.is_some() || app.ses.guest.is_some();
    let mut text = t("ses.title");
    if waiting > 0 {
        text = format!("{text}  ({waiting})");
    }
    let g = ui.painter().layout_no_wrap(text.clone(), FontId::proportional(13.0), theme::TEXT());
    let online: Vec<&Peer> = peers.iter().filter(|p| p.online).take(8).collect();
    let squares = online.len() as f32 * 20.0;
    let (rect, r) = ui.allocate_exact_size(Vec2::new(g.size().x + 24.0 + squares, 26.0), egui::Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, theme::R, if r.hovered() { theme::CARD_HI() } else { theme::CARD() });
    p.rect_stroke(
        rect,
        theme::R,
        egui::Stroke::new(1.0_f32, if waiting > 0 { theme::ACCENT() } else { theme::LINE() }),
        egui::StrokeKind::Inside,
    );
    p.text(
        rect.left_center() + Vec2::new(12.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.0),
        if active || r.hovered() { theme::STRONG() } else { theme::TEXT() },
    );
    let mut x = rect.left() + g.size().x + 20.0;
    for m in online {
        let q = Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(17.0));
        p.rect_filled(q, theme::R, theme::rgb(m.color));
        let first = m.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        p.text(q.center(), Align2::CENTER_CENTER, first, FontId::proportional(11.0), Color32::BLACK);
        x += 20.0;
    }
    if theme::tip(r, &t("ses.title"), &t("ses.tip")).clicked() {
        app.overlay = Some(Overlay::Settings);
        app.st.page = super::settings_tab::Page::Session;
    }
}

pub fn bar(app: &mut App, ctx: &egui::Context) {
    let mut lines: Vec<(Color32, String, u8)> = Vec::new();
    if let Some(h) = &app.ses.host {
        if let Some(o) = &h.handover {
            lines.push((theme::RED, tf("ses.bar_taken", &[("name", o.name.clone())]), if o.changed { 2 } else { 1 }));
        } else if h.hold_until.is_some() {
            lines.push((theme::YELLOW, t("ses.bar_hold"), 0));
        }
    }
    if let Some(g) = app.ses.guest.as_ref().filter(|g| g.stash.is_some()) {
        if g.active {
            lines.push((theme::RED, t("ses.bar_active"), 0));
        } else if g.phase != Phase::Joined {
            lines.push((theme::YELLOW, t("ses.bar_lost"), if g.login.backup { 3 } else { 4 }));
        } else if g.login.backup {
            lines.push((theme::BLUE, tf("ses.bar_backup", &[("name", g.host.clone())]), 4));
        } else if !g.rights.edits() {
            lines.push((theme::BLUE, t(if g.rights.operate { "ses.bar_operate" } else { "ses.bar_watch" }), 0));
        }
    }
    let mut act = 0;
    for (i, (col, text, buttons)) in lines.into_iter().enumerate() {
        egui::TopBottomPanel::top(egui::Id::new(("session_bar", i)))
            .exact_height(32.0)
            .frame(egui::Frame::new().fill(col.gamma_multiply(0.16)).inner_margin(egui::Margin::symmetric(10, 3)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    theme::led(ui.painter(), ui.cursor().min + Vec2::new(5.0, 13.0), true, col);
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new(crate::rtl::one_line(&text)).color(theme::STRONG()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match buttons {
                        1 | 2 => {
                            if buttons == 2 && ui.button(t("ses.back_plain")).on_hover_text(t("ses.back_plain_tip")).clicked() {
                                act = 1;
                            }
                            if ui.add(theme::primary(t("ses.back"))).on_hover_text(t("ses.back_tip")).clicked() {
                                act = buttons;
                            }
                        }
                        3 => {
                            if ui.add(theme::primary(t("ses.takeover"))).on_hover_text(t("ses.takeover_tip")).clicked() {
                                act = 3;
                            }
                        }
                        4 => {
                            if ui.button(t("ses.leave")).clicked() {
                                act = 4;
                            }
                        }
                        _ => {}
                    });
                });
            });
    }
    match act {
        1 => app.with_live(|a| take_back(a, false)),
        2 => app.with_live(|a| take_back(a, true)),
        3 => app.with_live(take_over),
        4 => leave(app, None),
        _ => {}
    }
}
