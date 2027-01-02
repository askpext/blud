use std::io::{self, Read};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Model {
    Realme,
    RealmeT310,
    RealmePreview(&'static str),
    Cmf,
    Basic(&'static str),
}
impl Model {
    pub fn detect(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "realme buds t200x" => Some(Self::Realme),
            "realme buds n1" => Some(Self::RealmePreview("realme Buds N1")),
            "realme buds air 7" | "realme buds air7" => {
                Some(Self::RealmePreview("realme Buds Air 7"))
            }
            "realme buds t310" => Some(Self::RealmeT310),
            "cmf buds 2a" => Some(Self::Cmf),
            _ => crate::catalog::brand(name).map(Self::Basic),
        }
    }
    fn realme_family(self) -> bool {
        matches!(
            self,
            Self::Realme | Self::RealmeT310 | Self::RealmePreview(_)
        )
    }
    pub fn services(self) -> &'static [u128] {
        match self {
            Self::Basic(_) => &[],
            Self::RealmePreview(_) => &[0x0000079ad10211e19b2300025b00a5a5],
            Self::Realme => &[
                0x0000079ad10211e19b2300025b00a5a5,
                0x00001107d10211e19b2300025b00a5a5,
                0x0000110100001000800000805f9b34fb,
            ],
            // realme Buds T310 answers the OPPO frames on RFCOMM UUID 0x079A (verified on
            // firmware 1.1.0.45); SPP 0x1101 and 0x1107 are fallbacks.
            Self::RealmeT310 => &[
                0x0000079ad10211e19b2300025b00a5a5,
                0x0000110100001000800000805f9b34fb,
                0x00001107d10211e19b2300025b00a5a5,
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
    pub spatial: Option<bool>,
    pub dual: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
pub enum Change {
    Noise(u8),
    Eq(u8),
    Spatial(bool),
    Dual(bool),
}
impl Change {
    pub fn confirmed(self, s: &State) -> bool {
        match self {
            Self::Noise(v) => s.noise == Some(v),
            Self::Eq(v) => s.eq == Some(v),
            Self::Spatial(v) => s.spatial == Some(v),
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
fn noise_mode(v: u8) -> Option<u8> {
    match v {
        1 => Some(0),
        8 => Some(1),
        2 => Some(2),
        _ => None,
    }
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
        if let Self::RealmePreview(_) = self {
            if !self.queries().contains(&(id, data)) {
                return Vec::new();
            }
            return Self::RealmeT310.frame(id, seq, data);
        }
        let [lo, hi] = id.to_le_bytes();
        let n = data.len() as u8;
        assert!(data.len() < 121);
        let mut out = match self {
            Self::Basic(_) | Self::RealmePreview(_) => return vec![],
            Self::Realme | Self::RealmeT310 => vec![0xaa, 7 + n, 0, 0, lo, hi, seq, n, 0],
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
            // Handshake and reads only. No event subscription, pairing or setting changes.
            Self::RealmePreview(_) => vec![
                (0x100, &[]),
                (0x103, &[]),
                (0x106, &[]),
                (0x10c, &[1, 1]),
                (0x105, &[]),
            ],
            Self::Realme => vec![
                (0x100, &[]),
                (0x103, &[]),
                (0x105, &[]),
                (0x106, &[]),
                (0x10c, &[1, 1]),
                (0x10f, &[]),
                (0x10d, &[1, 17]),
            ],
            Self::RealmeT310 => vec![
                (0x100, &[]),
                // Subscribe to battery, ANC and generic notifications (code 03 is ANC).
                (0x205, &[3, 1, 2, 3]),
                (0x103, &[]),
                (0x105, &[]),
                (0x106, &[]),
                (0x10c, &[1, 1]),
                (0x10f, &[]),
                (0x10d, &[1, 17]),
                // 3D sound (spatial audio) is feature switch 0x1B.
                (0x10d, &[1, 0x1b]),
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
            (Self::Realme | Self::RealmeT310, Noise(i)) if state.noise.is_some() => {
                Some((0x404, vec![1, 1, *[1, 8, 2].get(i as usize)?]))
            }
            (Self::Cmf, Noise(i)) if state.noise.is_some() => {
                Some((0xf00f, vec![1, *[5, 1, 7].get(i as usize)?, 0]))
            }
            (Self::Realme | Self::RealmeT310, Eq(i)) if i < 4 && state.eq.is_some() => {
                Some((0x406, vec![i]))
            }
            (Self::RealmeT310, Spatial(b)) if state.spatial.is_some() => {
                Some((0x403, vec![0x1b, b as u8]))
            }
            (Self::Realme | Self::RealmeT310, Dual(b)) if state.dual.is_some() => {
                Some((0x403, vec![17, b as u8]))
            }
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
        if self.realme_family() {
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
            // T310 pushes arrive with Slice=0x08 (unsolicited, unfragmented, same header layout).
            let slice_ok = if matches!(self, Self::RealmeT310 | Self::RealmePreview(_)) {
                matches!(data[0], 0 | 4 | 8)
            } else {
                matches!(data[0], 0 | 4)
            };
            if !slice_ok || u16::from_le_bytes([data[5], data[6]]) as usize != n - 7 {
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
        if let Self::RealmePreview(_) = self {
            if matches!(id, 0x8103 | 0x8105 | 0x8106 | 0x810c) {
                Self::RealmeT310.update(s, id, p);
            }
            return;
        }
        match (self, id, p) {
            (Self::Realme | Self::RealmeT310, 0x8103, [0, a, b, c, ..]) => {
                s.product = Some(format!("{c:02X}{b:02X}{a:02X}"))
            }
            (Self::Realme | Self::RealmeT310, 0x8105, [0, count, bytes @ ..]) => {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    let fields = text
                        .trim_end_matches(char::from(0))
                        .split(',')
                        .collect::<Vec<_>>();
                    if fields.len() == *count as usize * 3 && *count <= 12 {
                        let mut rows = fields
                            .chunks_exact(3)
                            .filter(|row| matches!(row[0], "1" | "2" | "3") && row[1] == "2")
                            .map(|row| row[2])
                            .collect::<Vec<_>>();
                        // T310 reports the same version for buds 1 and 2; show it once.
                        if self == Self::RealmeT310 {
                            let mut unique = Vec::new();
                            for v in rows {
                                if !unique.contains(&v) {
                                    unique.push(v);
                                }
                            }
                            rows = unique;
                        }
                        s.firmware = version(&rows.join("."));
                    }
                }
            }
            (Self::Cmf, 0xc042, raw) => {
                s.firmware = std::str::from_utf8(raw)
                    .ok()
                    .and_then(|s| version(s.trim_end_matches(char::from(0))))
            }
            (Self::Realme | Self::RealmeT310, 0x8106, [0, n, rest @ ..])
            | (Self::RealmeT310, 0x0204, [1, n, rest @ ..])
            | (Self::Cmf, 0xc007 | 0xe001, [n, rest @ ..])
                if rest.len() >= *n as usize * 2 =>
            {
                let offset = if self.realme_family() { 1 } else { 2 };
                for part in rest.chunks_exact(2).take(*n as usize) {
                    let i = part[0].wrapping_sub(offset) as usize;
                    if i < 3 {
                        let v = part[1] & 127;
                        s.battery[i] = (v <= 100 && (v > 0 || self == Self::Cmf)).then_some(v);
                        s.charging[i] = part[1] & 128 != 0;
                    }
                }
            }
            (Self::Realme | Self::RealmeT310, 0x810c, [0, 1, 1, v, ..]) => {
                s.noise = noise_mode(*v);
            }
            (Self::RealmeT310, 0x0204, [3, 1, 1, v, ..])
            | (Self::RealmeT310, 0x0204, [3, 1, v]) => {
                s.noise = noise_mode(*v);
            }
            (Self::Cmf, 0xc01e | 0xe003, [1, v, ..]) => {
                s.noise = match v {
                    0 | 5 => Some(0),
                    1..=4 => Some(1),
                    7 | 254 => Some(2),
                    _ => None,
                }
            }
            (Self::Realme | Self::RealmeT310, 0x810f, [0, v, ..])
            | (Self::Cmf, 0xc050, [v, ..]) => {
                s.eq = Some(*v);
            }
            (Self::RealmeT310, 0x0504, [v]) if *v < 4 => {
                s.eq = Some(*v);
            }
            (Self::RealmeT310, 0x810d, [0, 1, 0x1b, v, ..]) if *v <= 1 => {
                s.spatial = Some(*v == 1);
            }
            (Self::Realme | Self::RealmeT310, 0x810d, [0, 1, 17, v, ..])
            | (Self::Cmf, 0xc027, [v, ..])
                if *v <= 1 =>
            {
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
    fn preview_is_read_only() {
        for (name, product) in [
            ("realme Buds N1", 0x40),
            ("realme buds Air 7", 0x48),
            ("REALME Buds Air7", 0x48),
        ] {
            let m = Model::detect(name).unwrap();
            assert!(matches!(m, Model::RealmePreview(_)));
            assert_eq!(m.services(), &[0x0000079ad10211e19b2300025b00a5a5]);
            let mut s = State::default();
            for (id, p) in [
                (0x8103, &[0, 0x12, product, 6][..]),
                (0x8106, &[0, 3, 1, 92, 2, 80, 3, 0xff]),
                (0x810c, &[0, 1, 1, 8]),
                (0x8105, b"\0\x011,2,1.1.0.66"),
            ] {
                let frame = m.frame(id & 0x7fff, 1, if id == 0x810c { &[1, 1] } else { &[] });
                assert_eq!(frame[0], 0xaa);
                let reply = Model::RealmeT310.frame(id, 1, p);
                let (cmd, data) = m.read(&mut reply.as_slice()).unwrap();
                m.update(&mut s, cmd, &data);
            }
            assert_eq!(s.battery, [Some(92), Some(80), None]);
            assert_eq!(s.product, Some(format!("06{product:02X}12")));
            assert_eq!(s.firmware.as_deref(), Some("1.1.0.66"));
            assert_eq!(s.noise, Some(1));
            for c in [
                Change::Noise(0),
                Change::Eq(0),
                Change::Dual(true),
                Change::Spatial(true),
            ] {
                assert!(m.write(c, &s).is_none());
            }
            for id in [0x404, 0x406, 0x403, 0x205, 0x10c] {
                assert!(m.frame(id, 1, &[1, 1, 8]).is_empty());
            }
        }
        for name in ["realme Buds Air7 Pro", "realme Buds N1 Pro"] {
            assert!(!matches!(
                Model::detect(name),
                Some(Model::RealmePreview(_))
            ));
        }
    }
    #[test]
    fn captured_frames() {
        assert_eq!(
            Model::Realme.frame(0x100, 1, &[]),
            [170, 7, 0, 0, 0, 1, 1, 0, 0]
        );
        assert_eq!(crc(b"123456789"), 0x4b37);
        for m in [Model::Realme, Model::RealmeT310, Model::Cmf] {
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

#[cfg(test)]
mod t310 {
    use super::*;

    // Captured on realme Buds T310 (product 063C12, firmware 1.1.0.45) over RFCOMM 0x079A.
    // Only protocol bytes are included; no addresses, serials or personal names.
    fn body_frame(slice: u8, id: u16, seq: u8, payload: &[u8]) -> Vec<u8> {
        let n = 7 + payload.len();
        let mut v = vec![
            0xaa,
            n as u8,
            slice,
            0,
            (id & 0xff) as u8,
            (id >> 8) as u8,
            seq,
            payload.len() as u8,
            0,
        ];
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn exact_model_detection_only() {
        assert_eq!(Model::detect("realme Buds T310"), Some(Model::RealmeT310));
        assert_eq!(
            Model::detect("  REALME buds T310  "),
            Some(Model::RealmeT310)
        );
        assert_eq!(Model::detect("realme Buds T200x"), Some(Model::Realme));
        for name in [
            "realme Buds T310+",
            "realme Buds T310i",
            "realme buds t310 lite",
            "realme Buds T31",
            "LE_realme Buds T310",
            "realme Buds T200",
        ] {
            assert_ne!(Model::detect(name), Some(Model::RealmeT310), "{name}");
        }
        let m = Model::RealmeT310;
        assert_eq!(
            m.services().first(),
            Some(&0x0000079ad10211e19b2300025b00a5a5)
        );
        assert!(m.services().contains(&0x0000110100001000800000805f9b34fb));
        assert!(
            Model::Basic("realme")
                .write(
                    Change::Noise(1),
                    &State {
                        noise: Some(0),
                        eq: Some(0),
                        dual: Some(false),
                        ..State::default()
                    }
                )
                .is_none()
        );
    }

    #[test]
    fn slice_08_pushes_and_replies_parse_without_dropping_link() {
        let m = Model::RealmeT310;
        // Captured whole-message push: battery 90% left (01), 80% right (02), case 0 (03).
        let push = [
            0xaa, 0x0f, 0x08, 0x00, 0x04, 0x02, 0x11, 0x08, 0x00, 0x01, 0x03, 0x02, 0x50, 0x01,
            0x5a, 0x03, 0x00,
        ];
        let mut s = State::default();
        for n in 0..push.len() {
            assert!(m.read(&mut &push[..n]).is_err());
        }
        let (id, p) = m.read(&mut &push[..]).unwrap();
        assert_eq!(
            (id, p.as_slice()),
            (0x0204, &[1, 3, 2, 0x50, 1, 0x5a, 3, 0][..])
        );
        m.update(&mut s, id, &p);
        assert_eq!(s.battery, [Some(90), Some(80), None]);

        // Captured 0x0501 unsolicited camera request on Slice=0x08 with empty payload.
        let cam = [0xaa, 7, 0x08, 0, 0x01, 0x05, 0x23, 0, 0];
        let (id, p) = m.read(&mut &cam[..]).unwrap();
        m.update(&mut s, id, &p);
        assert_eq!((id, p.as_slice()), (0x0501, &[][..]));

        // Slices that carry Fsn or partial frames are not whole/push messages for T310.
        for slice in [1u8, 2, 3, 9] {
            let bad = body_frame(slice, 0x0204, 1, &[1, 1, 1, 50]);
            assert!(m.read(&mut &bad[..]).is_err(), "slice {slice}");
        }
        // T200x keeps its original accepted Slice set.
        assert!(Model::Realme.read(&mut &push[..]).is_err());

        // ANC push: 0x0204 03 01 01 <mode> on Slice=0x08.
        let anc_push = body_frame(0x08, 0x0204, 0x12, &[3, 1, 1, 8, 0]);
        let (id, p) = m.read(&mut &anc_push[..]).unwrap();
        m.update(&mut s, id, &p);
        assert_eq!(s.noise, Some(1));
        m.update(&mut s, 0x0204, &[3, 1, 2]);
        assert_eq!(s.noise, Some(2));
        // Hold-cycle mask push (03 02 ...) is not a mode change.
        m.update(&mut s, 0x0204, &[3, 2, 1, 0x0b]);
        assert_eq!(s.noise, Some(2));
    }

    #[test]
    fn reads_and_pushes_populate_all_controls() {
        let m = Model::RealmeT310;
        let mut s = State::default();

        m.update(
            &mut s,
            0x8100,
            &[0, 0xbf, 0x1f, 0x5a, 0x20, 0x45, 0x04, 0x40, 0],
        );
        m.update(&mut s, 0x8205, &[0, 3, 1, 0, 2, 0, 3, 0]);
        assert_eq!(s, State::default());

        m.update(&mut s, 0x8103, &[0, 0x12, 0x3c, 0x06]);
        assert_eq!(s.product.as_deref(), Some("063C12"));

        let mut fw = vec![0, 2];
        fw.extend_from_slice(b"1,2,1.1.0.45,2,2,1.1.0.45");
        m.update(&mut s, 0x8105, &fw);
        assert_eq!(s.firmware.as_deref(), Some("1.1.0.45"));

        m.update(&mut s, 0x8106, &[0, 3, 2, 0x50, 1, 0x5a, 3, 0]);
        assert_eq!(s.battery, [Some(90), Some(80), None]);

        m.update(&mut s, 0x810c, &[0, 1, 1, 2]);
        assert_eq!(s.noise, Some(2));
        m.update(&mut s, 0x810c, &[0, 1, 1, 1]);
        assert_eq!(s.noise, Some(0));
        m.update(&mut s, 0x810c, &[0, 1, 1, 8]);
        assert_eq!(s.noise, Some(1));
        m.update(&mut s, 0x810c, &[0, 1, 1, 0x7f]);
        assert_eq!(s.noise, None);
        m.update(&mut s, 0x810c, &[0, 1, 1, 2]);

        m.update(&mut s, 0x810f, &[0, 3]);
        assert_eq!(s.eq, Some(3));
        m.update(&mut s, 0x0504, &[1]);
        assert_eq!(s.eq, Some(1));
        m.update(&mut s, 0x0504, &[9]);
        assert_eq!(s.eq, Some(1));

        m.update(&mut s, 0x810d, &[0, 1, 0x1b, 1]);
        assert_eq!(s.spatial, Some(true));
        m.update(&mut s, 0x810d, &[0, 1, 0x1b, 0]);
        assert_eq!(s.spatial, Some(false));
        m.update(&mut s, 0x810d, &[0, 1, 17, 0]);
        assert_eq!(s.dual, Some(false));
        m.update(&mut s, 0x810d, &[0, 1, 17, 1]);
        assert_eq!(s.dual, Some(true));
        assert_eq!(s.spatial, Some(false));

        // Write acks and unrelated status replies never overwrite state.
        let snapshot = s.clone();
        for id in [0x8404, 0x8406, 0x8403] {
            m.update(&mut s, id, &[0]);
        }
        m.update(&mut s, 0x810d, &[1, 0x0b]); // unsupported switch status 01
        assert_eq!(s, snapshot);

        // T200x does not get the T310-only spatial state or write.
        let mut t200 = State::default();
        Model::Realme.update(&mut t200, 0x810d, &[0, 1, 0x1b, 1]);
        assert_eq!(t200.spatial, None);
    }

    #[test]
    fn writes_match_live_verified_frames_and_confirm() {
        let m = Model::RealmeT310;
        let empty = State::default();
        for c in [
            Change::Noise(1),
            Change::Eq(1),
            Change::Spatial(true),
            Change::Dual(true),
        ] {
            assert!(m.write(c, &empty).is_none());
        }

        let mut s = State {
            noise: Some(2),
            eq: Some(3),
            spatial: Some(false),
            dual: Some(false),
            ..State::default()
        };
        assert_eq!(m.write(Change::Noise(0), &s), Some((0x0404, vec![1, 1, 1])));
        assert_eq!(m.write(Change::Noise(1), &s), Some((0x0404, vec![1, 1, 8])));
        assert_eq!(m.write(Change::Noise(2), &s), Some((0x0404, vec![1, 1, 2])));
        assert_eq!(m.write(Change::Noise(3), &s), None);

        assert_eq!(
            m.frame(0x0404, 7, &[1, 1, 8]),
            [0xaa, 0x0a, 0, 0, 0x04, 0x04, 7, 3, 0, 1, 1, 8]
        );

        for i in 0..4 {
            let (id, p) = m.write(Change::Eq(i), &s).unwrap();
            assert_eq!((id, p.as_slice()), (0x0406, &[i][..]));
            m.update(&mut s, 0x810f, &[0, i]);
            assert!(Change::Eq(i).confirmed(&s));
        }
        assert_eq!(m.write(Change::Eq(4), &s), None);

        assert_eq!(
            m.write(Change::Spatial(true), &s),
            Some((0x0403, vec![0x1b, 1]))
        );
        assert!(!Change::Spatial(true).confirmed(&s));
        m.update(&mut s, 0x810d, &[0, 1, 0x1b, 1]);
        assert!(Change::Spatial(true).confirmed(&s));
        assert_eq!(
            m.write(Change::Spatial(false), &s),
            Some((0x0403, vec![0x1b, 0]))
        );
        m.update(&mut s, 0x810d, &[0, 1, 0x1b, 0]);
        assert!(Change::Spatial(false).confirmed(&s));
        assert_eq!(m.write(Change::Spatial(true), &s).unwrap().0, 0x0403);
        assert_eq!(Model::Realme.write(Change::Spatial(true), &s), None);

        assert_eq!(m.write(Change::Dual(true), &s), Some((0x0403, vec![17, 1])));
        m.update(&mut s, 0x810d, &[0, 1, 17, 1]);
        assert!(Change::Dual(true).confirmed(&s));
        assert!(!Change::Dual(false).confirmed(&s));
        assert_eq!(
            m.write(Change::Dual(false), &s),
            Some((0x0403, vec![17, 0]))
        );
        m.update(&mut s, 0x810d, &[0, 1, 17, 0]);
        assert!(Change::Dual(false).confirmed(&s));

        // queries() asks for ANC, EQ, dual and the T310 3D sound switch 0x1B.
        let qs = m.queries();
        assert!(qs.iter().any(|(id, p)| *id == 0x10c && *p == [1, 1]));
        assert!(qs.iter().any(|(id, p)| *id == 0x10f && p.is_empty()));
        assert!(qs.iter().any(|(id, p)| *id == 0x10d && *p == [1, 17]));
        assert!(qs.iter().any(|(id, p)| *id == 0x10d && *p == [1, 0x1b]));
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
