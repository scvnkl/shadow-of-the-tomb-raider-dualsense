use crate::shared::State;

pub fn decode(bytes: &[u8], bt: bool) -> Option<(State, bool)> {
    let (b, t) = match (bt, bytes.first()?, bytes.len()) {
        (false, 1, 64..) => (&bytes[1..], 7),
        (true, 0x31, 78..) => (&bytes[2..], 7),
        (true, 1, 10..) => (&bytes[1..], 4),
        _ => return None,
    };
    let (lt, rt) = if t == 4 { (b[7], b[8]) } else { (b[4], b[5]) };
    // DS4 and DualSense share the first two button bytes, including the hat.
    // Forward trackpad click, but leave PS and the microphone to Windows.
    let mut buttons = u16::from_le_bytes([b[t], b[t + 1]]);
    if buttons & 15 > 8 {
        buttons = (buttons & !15) | 8
    }
    let special = b[t + 2] & 2;
    Some((
        State {
            axes: b[..4].try_into().ok()?,
            buttons,
            special,
            lt,
            rt,
            padding: 0,
        },
        special != 0,
    ))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Free,
    Bow,
    Pistol,
    Shotgun,
    Rifle,
}
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free / Свободные курки",
            Self::Bow => "Bow / Лук",
            Self::Pistol => "Pistol / Пистолет",
            Self::Shotgun => "Shotgun / Дробовик",
            Self::Rifle => "Rifle / Винтовка",
        }
    }
    pub fn code(self) -> u8 {
        match self {
            Self::Free => 0,
            Self::Bow => 0x11,
            Self::Pistol | Self::Shotgun => 0x12,
            Self::Rifle => 0x13,
        }
    }
}
pub struct Profile {
    pub selected: Mode,
    hat: u16,
    aiming: bool,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            selected: Mode::Bow,
            hat: 8,
            aiming: false,
        }
    }
}
impl Profile {
    pub fn step(&mut self, s: State) -> Mode {
        let hat = s.buttons & 15;
        if hat != self.hat && s.buttons & 0x100 == 0 {
            self.selected = match hat {
                0 => Mode::Bow,
                2 => Mode::Rifle,
                4 => Mode::Pistol,
                6 => Mode::Shotgun,
                _ => self.selected,
            };
        }
        self.hat = hat;
        // A little hysteresis avoids motor chatter near the aim threshold.
        if s.lt >= 36 {
            self.aiming = true
        }
        if s.lt <= 15 {
            self.aiming = false
        }
        if self.aiming {
            self.selected
        } else {
            Mode::Free
        }
    }
}
fn zones(kind: u8, strength: [u8; 10], hz: u8) -> [u8; 11] {
    let mut fx = [0u8; 11];
    fx[0] = kind;
    let (mut mask, mut forces) = (0u16, 0u32);
    for (i, p) in strength.iter().copied().enumerate() {
        if p > 0 {
            mask |= 1 << i;
            forces |= u32::from(p - 1) << (i * 3)
        }
    }
    fx[1..3].copy_from_slice(&mask.to_le_bytes());
    fx[3..7].copy_from_slice(&forces.to_le_bytes());
    fx[9] = hz;
    fx
}
fn crc(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for b in std::iter::once(&0xa2).chain(data) {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = (c >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(c & 1))
        }
    }
    !c
}
pub fn output(bt: bool, seq: u8, mode: Mode, motors: Option<u32>) -> Vec<u8> {
    let mut data = vec![0u8; if bt { 78 } else { 63 }];
    let start = if bt {
        data[..3].copy_from_slice(&[0x31, seq << 4, 0x10]);
        3
    } else {
        data[0] = 2;
        1
    };
    let common = &mut data[start..];
    common[0] = 12;
    if let Some(v) = motors {
        common[0] |= 3;
        common[2] = (v >> 24) as u8;
        common[3] = (v >> 8) as u8;
    }
    let off = [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let right = match mode {
        Mode::Free => off,
        Mode::Bow => zones(0x21, [0, 0, 1, 2, 2, 3, 4, 4, 5, 6], 0),
        Mode::Pistol => [0x25, 0x24, 0, 3, 0, 0, 0, 0, 0, 0, 0],
        Mode::Shotgun => [0x25, 0x88, 0, 5, 0, 0, 0, 0, 0, 0, 0],
        Mode::Rifle => zones(0x26, [0, 0, 3, 3, 3, 3, 3, 3, 3, 3], 13),
    };
    let left = if mode == Mode::Free {
        off
    } else {
        zones(0x21, [0, 0, 2, 2, 2, 2, 2, 2, 2, 2], 0)
    };
    common[10..21].copy_from_slice(&right);
    common[21..32].copy_from_slice(&left);
    if bt {
        let sum = crc(&data[..74]);
        data[74..].copy_from_slice(&sum.to_le_bytes());
    }
    data
}
#[test]
fn transport_parity() {
    let mut u = [0u8; 64];
    u[..11].copy_from_slice(&[1, 50, 60, 70, 80, 40, 230, 0, 0x21, 0xac, 7]);
    let mut b = [0u8; 78];
    b[0] = 0x31;
    b[2..65].copy_from_slice(&u[1..]);
    let short = [1, 50, 60, 70, 80, 0x21, 0xac, 3, 40, 230];
    let s = State {
        axes: [50, 60, 70, 80],
        buttons: 0xac21,
        special: 2,
        lt: 40,
        rt: 230,
        padding: 0,
    };
    for (bytes, bt) in [(&u[..], false), (&b[..], true), (&short[..], true)] {
        assert_eq!(decode(bytes, bt), Some((s, true)));
        assert_eq!(decode(&bytes[..8], bt), None)
    }
}
#[test]
fn profiles() {
    let mut p = Profile::default();
    let mut s = State::default();
    for (hat, mode) in [
        (0, Mode::Bow),
        (2, Mode::Rifle),
        (6, Mode::Shotgun),
        (4, Mode::Pistol),
    ] {
        s.buttons = hat;
        s.lt = 0;
        assert_eq!(p.step(s), Mode::Free);
        s.lt = 36;
        assert_eq!(p.step(s), mode);
        s.lt = 20;
        assert_eq!(p.step(s), mode);
        s.lt = 12;
        assert_eq!(p.step(s), Mode::Free);
    }
    s.buttons = 0x100;
    s.lt = 120;
    assert_eq!(p.step(s), Mode::Pistol);
    s.buttons = 0;
    assert_eq!(p.step(s), Mode::Pistol);
}
#[test]
fn packets() {
    let b = output(true, 7, Mode::Bow, Some(0x22004400));
    assert_eq!(&b[..7], &[0x31, 0x70, 0x10, 15, 0, 0x22, 0x44]);
    assert_eq!(&b[13..16], &[0x21, 0xfc, 3]);
    assert_eq!(&b[74..], &crc(&b[..74]).to_le_bytes());
    let f = output(false, 0, Mode::Free, None);
    assert_eq!((f.len(), f[1], f[11], f[22]), (63, 12, 5, 5));
    assert_ne!(
        output(false, 0, Mode::Shotgun, None),
        output(false, 0, Mode::Pistol, None)
    );
    assert_eq!(output(false, 0, Mode::Rifle, None)[20], 13)
}
