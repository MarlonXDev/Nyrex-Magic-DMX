pub mod crypto;
pub mod net;
pub mod rights;
pub mod tunnel;

use crate::engine::{LiveCmd, Snapshot, ValuesDelta};
use crate::patch::{Op, Soft};
use rights::Rights;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL: u32 = 1;
pub const DEFAULT_PORT: u16 = 47826;
pub const HOST_COLOR: [u8; 3] = [255, 138, 30];
pub const GUEST_COLORS: [[u8; 3]; 8] =
    [[168, 96, 255], [214, 92, 220], [118, 112, 255], [240, 92, 168], [142, 70, 210], [96, 148, 255], [196, 130, 255], [232, 110, 130]];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Peer {
    pub id: u32,
    pub name: String,
    pub color: [u8; 3],
    pub rights: Rights,
    pub backup: bool,
    pub online: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cursor {
    pub by: u32,
    pub tab: u8,
    pub page: u32,
    pub rel: [f32; 2],
    pub anchor: Option<(u64, f32, f32)>,
    pub canvas: Option<[f32; 2]>,
    pub hold: Option<u64>,
    pub away: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Live {
    pub seq: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cmds: Vec<LiveCmd>,
    #[serde(default, skip_serializing_if = "ValuesDelta::is_empty")]
    pub values: ValuesDelta,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub soft: Soft,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<(u32, bool)>,
}

impl Live {
    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty() && self.values.is_empty() && self.soft.is_empty() && self.held.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub ack: u64,
    pub engine: Snapshot,
    pub held: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub soft: Soft,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Msg {
    Join { name: String, client: String, version: String, backup: bool },
    Waiting,
    Denied,
    Busy,
    Welcome { you: u32, token: String, host: String, project: Value, state: State, peers: Vec<Peer>, ack: u64 },
    Peers(Vec<Peer>),
    Project { project: Value, denied: bool, ack: u64 },
    Ops { seq: u64, ack: u64, by: u32, ops: Vec<Op> },
    Live(Live),
    State(State),
    Cursor(Cursor),
    Taken { project: Value, state: State },
    Release,
    Kicked,
    Bye,
    Ping,
}

pub fn invite(link: &str, password: &str) -> String {
    format!("Nyrex Magic DMX\n{link}\n{password}")
}

pub fn parse_invite(text: &str) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    match lines.iter().position(|l| net::Target::parse(l).is_some() && (l.contains("://") || lines.len() > 1)) {
        Some(i) if lines.len() > 1 => (lines[i].to_string(), lines.get(i + 1).map(|s| s.to_string())),
        _ => (text.trim().to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invitations_can_be_pasted() {
        let t = invite("https://abc-def.trycloudflare.com", "k7Fq-29xZ");
        assert_eq!(parse_invite(&t), ("https://abc-def.trycloudflare.com".into(), Some("k7Fq-29xZ".into())));
        assert_eq!(parse_invite(" 192.168.0.5:47826 "), ("192.168.0.5:47826".into(), None));
    }
}
