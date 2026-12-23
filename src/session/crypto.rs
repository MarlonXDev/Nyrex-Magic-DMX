use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hkdf::Hkdf;
use rand_core::{OsRng, RngCore};
use sha2::Sha256;
use spake2::{Ed25519Group, Identity, Password, Spake2};

const ID: &[u8] = b"nyrex-magic-dmx/session/1";
pub const MAX_PLAIN: usize = 64 << 20;

pub struct Handshake {
    state: Spake2<Ed25519Group>,
    pub message: Vec<u8>,
}

pub struct Seal {
    cipher: ChaCha20Poly1305,
    n: u64,
}

pub struct Open {
    cipher: ChaCha20Poly1305,
    n: u64,
}

fn nonce(n: u64) -> Nonce {
    let mut b = [0u8; 12];
    b[4..].copy_from_slice(&n.to_be_bytes());
    *Nonce::from_slice(&b)
}

impl Handshake {
    pub fn new(secret: &str) -> Handshake {
        let (state, message) = Spake2::<Ed25519Group>::start_symmetric(&Password::new(secret.trim().as_bytes()), &Identity::new(ID));
        Handshake { state, message }
    }

    pub fn finish(self, other: &[u8], host: bool) -> Option<(Seal, Open)> {
        if other == self.message {
            return None;
        }
        let shared = self.state.finish(other).ok()?;
        let hk = Hkdf::<Sha256>::new(None, &shared);
        let derive = |label: &[u8]| {
            let mut k = [0u8; 32];
            hk.expand(label, &mut k).ok()?;
            Some(ChaCha20Poly1305::new(Key::from_slice(&k)))
        };
        let (to_guest, to_host) = (derive(b"to guest")?, derive(b"to host")?);
        let (out, inn) = if host { (to_guest, to_host) } else { (to_host, to_guest) };
        Some((Seal { cipher: out, n: 0 }, Open { cipher: inn, n: 0 }))
    }
}

impl Seal {
    pub fn seal(&mut self, plain: &[u8]) -> Vec<u8> {
        let mut body = Vec::with_capacity(plain.len() / 2 + 16);
        if plain.len() > 400 {
            body.push(1);
            body.extend(miniz_oxide::deflate::compress_to_vec(plain, 3));
        } else {
            body.push(0);
            body.extend_from_slice(plain);
        }
        let out = self.cipher.encrypt(&nonce(self.n), body.as_slice()).unwrap_or_default();
        self.n += 1;
        out
    }
}

impl Open {
    pub fn open(&mut self, data: &[u8]) -> Option<Vec<u8>> {
        let body = self.cipher.decrypt(&nonce(self.n), data).ok()?;
        self.n += 1;
        let (flag, rest) = body.split_first()?;
        match flag {
            0 => Some(rest.to_vec()),
            1 => miniz_oxide::inflate::decompress_to_vec_with_limit(rest, MAX_PLAIN).ok(),
            _ => None,
        }
    }
}

pub fn token() -> String {
    let mut b = [0u8; 24];
    OsRng.fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn password() -> String {
    const SET: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut s = String::new();
    while s.len() < 14 {
        if s.len() == 4 || s.len() == 9 {
            s.push('-');
        }
        let b = OsRng.next_u32() as usize;
        s.push(SET[b % SET.len()] as char);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(a: &str, b: &str) -> ((Seal, Open), (Seal, Open)) {
        let (h, g) = (Handshake::new(a), Handshake::new(b));
        let (hm, gm) = (h.message.clone(), g.message.clone());
        (h.finish(&gm, true).unwrap(), g.finish(&hm, false).unwrap())
    }

    #[test]
    fn same_password_opens_the_line() {
        let ((mut hs, mut ho), (mut gs, mut go)) = pair("k7Fq-29xZ", " k7Fq-29xZ ");
        let big = vec![7u8; 50_000];
        for m in [b"hello".to_vec(), big] {
            let c = hs.seal(&m);
            assert!(c.len() < 5_000);
            assert_eq!(go.open(&c).unwrap(), m);
            assert_eq!(ho.open(&gs.seal(&m)).unwrap(), m);
        }
        let c = hs.seal(b"x");
        assert!(go.open(&c).is_some());
        assert!(go.open(&c).is_none());
    }

    #[test]
    fn wrong_password_and_reflection_fail() {
        let ((mut hs, _), (_, mut go)) = pair("right", "wrong");
        assert!(go.open(&hs.seal(b"secret")).is_none());
        let h = Handshake::new("x");
        let m = h.message.clone();
        assert!(h.finish(&m, true).is_none());
        assert_eq!(password().len(), 14);
        assert_ne!(token(), token());
    }
}
