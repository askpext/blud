use std::io::{self, Read};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Model {
    Realme,
    Cmf,
    Basic(&'static str),
}
impl Model {
    pub fn detect(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "realme buds t200x" => Some(Self::Realme),
            "cmf buds 2a" => Some(Self::Cmf),
            _ => crate::catalog::brand(name).map(Self::Basic),
        }
    }
    pub fn services(self) -> &'static [u128] {
        match self {
            Self::Basic(_) => &[],
            Self::Realme => &[
                0x0000079ad10211e19b2300025b00a5a5,
                0x00001107d10211e19b2300025b00a5a5,
                0x0000110100001000800000805f9b34fb,
            ],
            Self::Cmf => &[0xaeac4a03dff5498f843a34487cf133eb],
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub firmware: Option<String>,
    pub product: Option<String>,
    pub battery: [Option<u8>; 3],
    pub charging: [bool; 3],
    pub noise: Option<u8>,
    pub eq: Option<u8>,
    pub dual: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
pub enum Change {
    Noise(u8),
    Eq(u8),
    Dual(bool),
}
impl Change {
    pub fn confirmed(self, s: &State) -> bool {
        match self {
            Self::Noise(v) => s.noise == Some(v),
            Self::Eq(v) => s.eq == Some(v),
            Self::Dual(v) => s.dual == Some(v),
        }
    }
}
fn version(s: &str) -> Option<String> {
    let raw = s.trim_start_matches(['v', 'V']);
    (raw.len() <= 36
        && raw
            .split('.')
            .all(|p| !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit())))
    .then(|| s.to_string())
}
fn crc(bytes: &[u8]) -> u16 {
    let mut c = 0xffff;
    for b in bytes {
        c ^= *b as u16;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xa001
            } else {
                c >> 1
            };
        }
    }
    c
}
impl Model {
    pub fn frame(self, id: u16, seq: u8, data: &[u8]) -> Vec<u8> {
        let [lo, hi] = id.to_le_bytes();
        let n = data.len() as u8;
        assert!(data.len() < 121);
        let mut out = match self {
            Self::Basic(_) => return vec![],
            Self::Realme => vec![0xaa, 7 + n, 0, 0, lo, hi, seq, n, 0],
            Self::Cmf => vec![0x55, 0x60, 1, lo, hi, n, 0, seq],
        };
        out.extend(data);
        if self == Self::Cmf {
            out.extend(crc(&out).to_le_bytes());
        }
        out
    }
    pub fn queries(self) -> Vec<(u16, &'static [u8])> {
        match self {
            Self::Basic(_) => vec![],
            Self::Realme => vec![
                (0x100, &[]),
                (0x103, &[]),
                (0x105, &[]),
                (0x106, &[]),
                (0x10c, &[1, 1]),
                (0x10f, &[]),
                (0x10d, &[1, 17]),
            ],
            Self::Cmf => vec![
                (0xc042, &[]),
                (0xc007, &[]),
                (0xc01e, &[]),
                (0xc050, &[]),
                (0xc027, &[]),
            ],
        }
    }
    pub fn write(self, change: Change, state: &State) -> Option<(u16, Vec<u8>)> {
        use Change::*;
        match (self, change) {
            (Self::Realme, Noise(i)) if state.noise.is_some() => {
                Some((0x404, vec![1, 1, *[1, 8, 2].get(i as usize)?]))
            }
            (Self::Cmf, Noise(i)) if state.noise.is_some() => {
                Some((0xf00f, vec![1, *[5, 1, 7].get(i as usize)?, 0]))
            }
            (Self::Realme, Eq(i)) if i < 4 && state.eq.is_some() => Some((0x406, vec![i])),
            // B185 has listening modes; its IDs do not map to the Realme preset table.
            (Self::Realme, Dual(b)) if state.dual.is_some() => Some((0x403, vec![17, b as u8])),
            (Self::Cmf, Dual(b)) if state.dual.is_some() => Some((0xf01a, vec![b as u8])),
            _ => None,
        }
    }
    pub fn read(self, r: &mut impl Read) -> io::Result<(u16, Vec<u8>)> {
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        let byte = |r: &mut dyn Read| -> io::Result<u8> {
            let mut b = [0];
            r.read_exact(&mut b)?;
            Ok(b[0])
        };
        if self == Self::Realme {
            if byte(r)? != 0xaa {
                return Err(bad());
            }
            let mut n = 0usize;
            for shift in [0, 7, 14] {
                let b = byte(r)?;
                n |= ((b & 127) as usize) << shift;
                if b < 128 {
                    break;
                }
                if shift == 14 {
                    return Err(bad());
                }
            }
            if !(7..=65542).contains(&n) {
                return Err(bad());
            }
            let mut data = vec![0; n];
            r.read_exact(&mut data)?;
            if !matches!(data[0], 0 | 4) || u16::from_le_bytes([data[5], data[6]]) as usize != n - 7
            {
                return Err(bad());
            }
            Ok((u16::from_le_bytes([data[2], data[3]]), data.split_off(7)))
        } else {
            let mut h = [0; 8];
            r.read_exact(&mut h)?;
            if h[0] != 0x55 {
                return Err(bad());
            }
            let n = u16::from_le_bytes([h[5], h[6]]) as usize;
            let mut data = h.to_vec();
            data.resize(8 + n, 0);
            r.read_exact(&mut data[8..])?;
            if h[1] & 32 != 0 {
                let mut check = [0; 2];
                r.read_exact(&mut check)?;
                if crc(&data).to_le_bytes() != check {
                    return Err(bad());
                }
            }
            Ok((u16::from_le_bytes([h[3], h[4]]), data.split_off(8)))
        }
    }
    pub fn update(self, s: &mut State, id: u16, p: &[u8]) {
        match (self, id, p) {
            (Self::Realme, 0x8103, [0, a, b, c, ..]) => {
                s.product = Some(format!("{c:02X}{b:02X}{a:02X}"))
            }
            (Self::Realme, 0x8105, [0, count, bytes @ ..]) => {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    let fields = text
                        .trim_end_matches(char::from(0))
                        .split(',')
                        .collect::<Vec<_>>();
                    if fields.len() == *count as usize * 3 && *count <= 12 {
                        let versions = fields
                            .chunks_exact(3)
                            .filter(|row| matches!(row[0], "1" | "2" | "3") && row[1] == "2")
                            .map(|row| row[2])
                            .collect::<Vec<_>>()
                            .join(".");
                        s.firmware = version(&versions);
                    }
                }
            }
            (Self::Cmf, 0xc042, raw) => {
                s.firmware = std::str::from_utf8(raw)
                    .ok()
                    .and_then(|s| version(s.trim_end_matches(char::from(0))))
            }
            (Self::Realme, 0x8106, [0, n, rest @ ..])
            | (Self::Cmf, 0xc007 | 0xe001, [n, rest @ ..])
                if rest.len() >= *n as usize * 2 =>
            {
                let offset = if self == Self::Realme { 1 } else { 2 };
                for part in rest.chunks_exact(2).take(*n as usize) {
                    let i = part[0].wrapping_sub(offset) as usize;
                    if i < 3 {
                        let v = part[1] & 127;
                        s.battery[i] = (v <= 100 && (v > 0 || self == Self::Cmf)).then_some(v);
                        s.charging[i] = part[1] & 128 != 0;
                    }
                }
            }
            (Self::Realme, 0x810c, [0, 1, 1, v, ..]) => {
                s.noise = match v {
                    1 => Some(0),
                    8 => Some(1),
                    2 => Some(2),
                    _ => None,
                }
            }
            (Self::Cmf, 0xc01e | 0xe003, [1, v, ..]) => {
                s.noise = match v {
                    0 | 5 => Some(0),
                    1..=4 => Some(1),
                    7 | 254 => Some(2),
                    _ => None,
                }
            }
            (Self::Realme, 0x810f, [0, v, ..]) | (Self::Cmf, 0xc050, [v, ..]) => {
                s.eq = Some(*v);
            }
            (Self::Realme, 0x810d, [0, 1, 17, v]) | (Self::Cmf, 0xc027, [v, ..]) if *v <= 1 => {
                s.dual = Some(*v == 1)
            }
            _ => (),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captured_frames() {
        assert_eq!(
            Model::Realme.frame(0x100, 1, &[]),
            [170, 7, 0, 0, 0, 1, 1, 0, 0]
        );
        assert_eq!(crc(b"123456789"), 0x4b37);
        for m in [Model::Realme, Model::Cmf] {
            let f = m.frame(0x1234, 4, &[1, 2, 3]);
            assert_eq!(m.read(&mut &f[..]).unwrap(), (0x1234, vec![1, 2, 3]));
            for n in 0..f.len() {
                assert!(m.read(&mut &f[..n]).is_err())
            }
        }
    }
    #[test]
    fn batteries() {
        let mut s = State::default();
        Model::Realme.update(&mut s, 0x8106, &[0, 3, 1, 90, 2, 208, 3, 255]);
        assert_eq!(s.battery, [Some(90), Some(80), None]);
        assert!(s.charging[1]);
        Model::Cmf.update(&mut s, 0xc007, &[3, 2, 80, 3, 70, 4, 40]);
        assert_eq!(s.battery, [Some(80), Some(70), Some(40)]);
    }
    #[test]
    fn only_write_known_settings() {
        let mut s = State::default();
        let m = Model::Realme;
        assert!(m.write(Change::Noise(1), &s).is_none());
        m.update(&mut s, 0x810c, &[0, 1, 1, 2]);
        assert_eq!(s.noise, Some(2));
        assert_eq!(m.write(Change::Noise(1), &s).unwrap().1, [1, 1, 8]);
        assert_eq!(
            Model::detect("realme Buds T200"),
            Some(Model::Basic("realme"))
        );
    }
}
#[cfg(test)]
mod controls {
    use super::*;
    #[test]
    fn realme_settings_are_confirmed_by_device() {
        let m = Model::Realme;
        let mut s = State::default();
        m.update(&mut s, 0x810d, &[0, 1, 17, 1]);
        m.update(&mut s, 0x810f, &[0, 3]);
        assert!(Change::Dual(true).confirmed(&s));
        assert!(!Change::Eq(0).confirmed(&s));
        assert_eq!(m.write(Change::Eq(0), &s), Some((0x406, vec![0])));
        assert_eq!(m.write(Change::Dual(false), &s), Some((0x403, vec![17, 0])));
        m.update(&mut s, 0x810f, &[0, 0]);
        assert!(Change::Eq(0).confirmed(&s));
    }
    #[test]
    fn cmf_keeps_its_own_modes() {
        let m = Model::Cmf;
        let mut s = State::default();
        m.update(&mut s, 0xc050, &[1]);
        m.update(&mut s, 0xc01e, &[1, 7, 0]);
        assert!(m.write(Change::Eq(0), &s).is_none());
        assert!(Change::Noise(2).confirmed(&s));
        assert_eq!(m.write(Change::Noise(0), &s), Some((0xf00f, vec![1, 5, 0])));
        let mut corrupt = m.frame(0xc007, 1, &[1, 2, 60]);
        corrupt[10] ^= 1;
        assert!(m.read(&mut &corrupt[..]).is_err());
    }
}

#[test]

fn basic_devices_never_get_vendor_commands() {
    use crate::protocol::{Change, Model, State};
    let known = State {
        noise: Some(0),
        dual: Some(true),
        eq: Some(2),
        ..State::default()
    };
    for &(brand, aliases) in crate::catalog::BRANDS {
        for alias in aliases {
            let m = Model::detect(alias).unwrap();
            assert_eq!(m, Model::Basic(brand));
            assert!(m.services().is_empty() && m.queries().is_empty());
            for c in [Change::Dual(false), Change::Eq(0), Change::Noise(1)] {
                assert!(m.write(c, &known).is_none());
            }
        }
    }
}
