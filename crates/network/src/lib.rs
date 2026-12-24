//! The fixed records and framing of network version 0. See docs/network.md.
#![no_std]

pub const VERSION: u8 = 0;
pub const DATAGRAM: usize = 1100;
pub const FRAME: usize = 20 * 1024;
pub const PLAYERS: usize = 64;
pub const ROWS: usize = 16384;
pub const INPUT: u8 = 1;
pub const STATE: u8 = 2;
pub const CREATE: u8 = 3;
pub const REMOVE: u8 = 4;
pub const RESET: u8 = 5;
pub const REQUEST: u8 = 6;
pub const EVENT: u8 = 7;
pub const SOUND: u8 = 8;
pub const EFFECT: u8 = 9;

/// The first bytes of a stream. The secret never goes to the module.
pub struct Join {
    pub room: u16,
    pub game: [u8; 32],
    pub secret: [u8; 16],
}
impl Join {
    pub fn bytes(&self) -> [u8; 51] {
        let mut bytes = [VERSION; 51];
        bytes[1..3].copy_from_slice(&self.room.to_le_bytes());
        bytes[3..35].copy_from_slice(&self.game);
        bytes[35..].copy_from_slice(&self.secret);
        bytes
    }
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.first() != Some(&VERSION) {
            return None;
        }
        Some(Self {
            room: u16::from_le_bytes(bytes.get(1..3)?.try_into().ok()?),
            game: bytes.get(3..35)?.try_into().ok()?,
            secret: bytes.get(35..)?.try_into().ok()?,
        })
    }
}

/// One sample of intent. It never contains an identity, position or speed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Action {
    pub buttons: u16,
    pub right: i8,
    pub forward: i8,
    pub yaw: i16,
    pub pitch: i16,
}
impl Action {
    pub fn bytes(self) -> [u8; 8] {
        let [a, b] = self.buttons.to_le_bytes();
        let [c, d] = self.yaw.to_le_bytes();
        let [e, f] = self.pitch.to_le_bytes();
        [a, b, self.right as u8, self.forward as u8, c, d, e, f]
    }
    pub fn read([a, b, x, y, c, d, e, f]: [u8; 8]) -> Option<Self> {
        let action = Self {
            buttons: u16::from_le_bytes([a, b]),
            right: x as i8,
            forward: y as i8,
            yaw: i16::from_le_bytes([c, d]),
            pitch: i16::from_le_bytes([e, f]),
        };
        (action.buttons < 512
            && action.right >= -127
            && action.forward >= -127
            && action.yaw.unsigned_abs() <= 31416
            && action.pitch.unsigned_abs() <= 15708)
            .then_some(action)
    }
}

/// A checked cursor. No alignment or native layout is assumed.
pub fn take<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    let (a, b) = bytes.split_first_chunk::<N>()?;
    *bytes = b;
    Some(*a)
}
/// Read a canonical compact unsigned integer.
pub fn compact(bytes: &mut &[u8]) -> Option<u64> {
    let mut n = 0;
    for shift in (0..64).step_by(7) {
        let [b] = take(bytes)?;
        if shift == 63 && b > 1 || shift != 0 && b == 0 {
            return None;
        }
        n |= u64::from(b & 127) << shift;
        if b < 128 {
            return Some(n);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_zero() {
        let join = Join { room: 513, game: [3; 32], secret: [4; 16] };
        let bytes = join.bytes();
        assert_eq!(&bytes[..4], &[0, 1, 2, 3]);
        assert_eq!(&bytes[35..], &[4; 16]);
        assert!(Join::read(&bytes[..50]).is_none());
        assert_eq!(Join::read(&bytes).map(|j| j.room), Some(513));
        let sample = Action { forward: 127, ..Action::default() };
        assert_eq!(sample.bytes(), [0, 0, 0, 127, 0, 0, 0, 0]);
        assert_eq!(Action::read(sample.bytes()), Some(sample));
        assert!(Action::read([255; 8]).is_none());
        assert_eq!([INPUT, STATE, CREATE, REMOVE, RESET, REQUEST, EVENT, SOUND, EFFECT], [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(compact(&mut &[130, 1][..]), Some(130));
        for b in [&[128][..], &[255; 10], &[128, 0]] {
            assert_eq!(compact(&mut &*b), None);
        }
    }
}
