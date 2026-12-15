pub const ARTNET_ID: &[u8; 8] = b"Art-Net\0";
pub const OP_DMX: u16 = 0x5000;

pub fn artnet_dmx(universe: u16, sequence: u8, data: &[u8; 512]) -> Vec<u8> {
    let mut p = Vec::with_capacity(18 + 512);
    p.extend_from_slice(ARTNET_ID);
    p.extend_from_slice(&OP_DMX.to_le_bytes());
    p.extend_from_slice(&[0, 14]);
    p.push(sequence);
    p.push(0);
    p.push((universe & 0xff) as u8);
    p.push(((universe >> 8) & 0x7f) as u8);
    p.extend_from_slice(&512u16.to_be_bytes());
    p.extend_from_slice(data);
    p
}

pub struct ArtDmx {
    pub universe: u16,
    pub data: Vec<u8>,
}

pub fn parse_artnet(buf: &[u8]) -> Option<(u16, Option<ArtDmx>)> {
    if buf.len() < 10 || &buf[0..8] != ARTNET_ID {
        return None;
    }
    let op = u16::from_le_bytes([buf[8], buf[9]]);
    if op != OP_DMX {
        return Some((op, None));
    }
    if buf.len() < 18 {
        return None;
    }
    let universe = buf[14] as u16 | ((buf[15] as u16 & 0x7f) << 8);
    let len = u16::from_be_bytes([buf[16], buf[17]]) as usize;
    let end = (18 + len).min(buf.len());
    Some((op, Some(ArtDmx { universe, data: buf[18..end].to_vec() })))
}

pub fn sacn_dmx(universe: u16, sequence: u8, priority: u8, cid: &[u8; 16], source: &str, data: &[u8; 512]) -> Vec<u8> {
    let mut p = vec![0u8; 638];
    p[0..2].copy_from_slice(&0x0010u16.to_be_bytes());
    p[4..16].copy_from_slice(b"ASC-E1.17\0\0\0");
    let root_len = (638 - 16) as u16;
    p[16..18].copy_from_slice(&(0x7000 | root_len).to_be_bytes());
    p[18..22].copy_from_slice(&0x0000_0004u32.to_be_bytes());
    p[22..38].copy_from_slice(cid);
    let frame_len = (638 - 38) as u16;
    p[38..40].copy_from_slice(&(0x7000 | frame_len).to_be_bytes());
    p[40..44].copy_from_slice(&0x0000_0002u32.to_be_bytes());
    let name = source.as_bytes();
    let n = name.len().min(63);
    p[44..44 + n].copy_from_slice(&name[..n]);
    p[108] = priority.min(200);
    p[111] = sequence;
    p[112] = 0;
    p[113..115].copy_from_slice(&universe.to_be_bytes());
    let dmp_len = (638 - 115) as u16;
    p[115..117].copy_from_slice(&(0x7000 | dmp_len).to_be_bytes());
    p[117] = 0x02;
    p[118] = 0xa1;
    p[119..121].copy_from_slice(&0u16.to_be_bytes());
    p[121..123].copy_from_slice(&1u16.to_be_bytes());
    p[123..125].copy_from_slice(&513u16.to_be_bytes());
    p[125] = 0;
    p[126..638].copy_from_slice(data);
    p
}

pub fn parse_sacn(buf: &[u8]) -> Option<(u16, Vec<u8>)> {
    if buf.len() < 126 || &buf[4..16] != b"ASC-E1.17\0\0\0" {
        return None;
    }
    if u32::from_be_bytes([buf[18], buf[19], buf[20], buf[21]]) != 4 {
        return None;
    }
    if u32::from_be_bytes([buf[40], buf[41], buf[42], buf[43]]) != 2 || buf[125] != 0 {
        return None;
    }
    let universe = u16::from_be_bytes([buf[113], buf[114]]);
    let count = u16::from_be_bytes([buf[123], buf[124]]) as usize;
    let end = (126 + count.saturating_sub(1)).min(buf.len());
    Some((universe, buf[126..end].to_vec()))
}

pub fn sacn_multicast(universe: u16) -> std::net::Ipv4Addr {
    std::net::Ipv4Addr::new(239, 255, (universe >> 8) as u8, (universe & 0xff) as u8)
}

fn osc_pad(buf: &mut Vec<u8>) {
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}

fn osc_string(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
    osc_pad(buf);
}

pub fn osc_float(path: &str, value: f32) -> Vec<u8> {
    let mut b = Vec::with_capacity(path.len() + 12);
    osc_string(&mut b, path);
    osc_string(&mut b, ",f");
    b.extend_from_slice(&value.to_be_bytes());
    b
}

#[derive(Clone, Debug, PartialEq)]
pub struct OscMessage {
    pub path: String,
    pub value: Option<f32>,
}

fn read_osc_string(buf: &[u8], pos: &mut usize) -> Option<String> {
    let start = *pos;
    let end = start + buf[start..].iter().position(|b| *b == 0)?;
    let s = std::str::from_utf8(&buf[start..end]).ok()?.to_string();
    *pos = (end + 4) & !3;
    Some(s)
}

pub fn parse_osc(buf: &[u8]) -> Vec<OscMessage> {
    let mut out = Vec::new();
    parse_osc_into(buf, &mut out, 0);
    out
}

fn parse_osc_into(buf: &[u8], out: &mut Vec<OscMessage>, depth: u8) {
    if buf.is_empty() || depth > 4 {
        return;
    }
    if buf.starts_with(b"#bundle\0") {
        let mut pos = 16;
        while pos + 4 <= buf.len() {
            let size = u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]) as usize;
            pos += 4;
            if pos + size > buf.len() {
                break;
            }
            parse_osc_into(&buf[pos..pos + size], out, depth + 1);
            pos += size;
        }
        return;
    }
    let mut pos = 0;
    let Some(path) = read_osc_string(buf, &mut pos) else { return };
    if !path.starts_with('/') {
        return;
    }
    let mut value = None;
    if pos < buf.len() {
        if let Some(tags) = read_osc_string(buf, &mut pos) {
            if let Some(t) = tags.chars().nth(1) {
                if pos + 4 <= buf.len() {
                    let raw = [buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]];
                    value = match t {
                        'f' => Some(f32::from_be_bytes(raw)),
                        'i' => Some(i32::from_be_bytes(raw) as f32),
                        _ => None,
                    };
                } else if t == 'T' {
                    value = Some(1.0);
                } else if t == 'F' {
                    value = Some(0.0);
                }
            }
        }
    }
    out.push(OscMessage { path, value });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artnet_roundtrip() {
        let mut data = [0u8; 512];
        data[0] = 255;
        data[511] = 7;
        let p = artnet_dmx(0x123, 5, &data);
        assert_eq!(p.len(), 530);
        assert_eq!(&p[0..8], b"Art-Net\0");
        assert_eq!(p[8], 0x00);
        assert_eq!(p[9], 0x50);
        assert_eq!(p[11], 14);
        assert_eq!(p[14], 0x23);
        assert_eq!(p[15], 0x01);
        let (op, dmx) = parse_artnet(&p).unwrap();
        assert_eq!(op, OP_DMX);
        let dmx = dmx.unwrap();
        assert_eq!(dmx.universe, 0x123);
        assert_eq!(dmx.data[0], 255);
        assert_eq!(dmx.data[511], 7);
    }

    #[test]
    fn sacn_roundtrip() {
        let mut data = [0u8; 512];
        data[3] = 99;
        let p = sacn_dmx(7, 1, 100, &[1; 16], "test", &data);
        assert_eq!(p.len(), 638);
        let (u, d) = parse_sacn(&p).unwrap();
        assert_eq!(u, 7);
        assert_eq!(d.len(), 512);
        assert_eq!(d[3], 99);
        assert_eq!(sacn_multicast(258), std::net::Ipv4Addr::new(239, 255, 1, 2));
    }

    #[test]
    fn osc_roundtrip() {
        let p = osc_float("/0/dmx/5", 0.5);
        assert_eq!(p.len() % 4, 0);
        let m = parse_osc(&p);
        assert_eq!(m, vec![OscMessage { path: "/0/dmx/5".into(), value: Some(0.5) }]);
    }
}
