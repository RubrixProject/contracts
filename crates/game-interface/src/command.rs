//! What a game asks the engine to do: a list of [`records`](crate::records).
//!
//! The engine carries commands out after a complete tick, in their order. It refuses a single
//! command that is unknown or has a wrong value, and tells the author. The others still count.
//! A list that cannot be read to its end is an error of the game.

use crate::{RowId, records::Record};
use bytemuck::{Pod, Zeroable};

pub mod kinds {
    pub const SOUND: u16 = 1;
    pub const EFFECT: u16 = 2;
    pub const END: u16 = 3;
    pub const CAST: u16 = 4;
    pub const NEAR: u16 = 5;
    pub const ACCEPT: u16 = 6;
    pub const REQUEST: u16 = 7;
    pub const EVENT: u16 = 8;
}

/// Longest payload of one command in bytes.
pub const MAX_PAYLOAD: usize = 4096;
/// Largest list of commands in bytes, for one tick.
pub const MAX_LIST: usize = 4 << 20;

/// Play a sound once.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Sound {
    /// Asset id of the sound.
    pub sound: u64,
    pub position: [f32; 3],
    /// 0 to 1.
    pub volume: f32,
}

/// Show an effect once, such as sparks.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Effect {
    /// Asset id of the effect.
    pub effect: u64,
    pub position: [f32; 3],
    /// Larger than 0.
    pub scale: f32,
}

/// The game is over. The engine does not call it again.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct End {
    /// The game gives it a meaning. 0 is the normal end.
    pub code: u32,
    pub reserved: u32,
}

/// A question: what is the first solid thing on this way? The answer is a [`Hit`](crate::inbox::Hit).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Cast {
    /// A row that is not in the way, usually the one that asks. [`RowId::NONE`] for none.
    pub except: RowId,
    /// Permanent number of the table of that row.
    pub except_table: u32,
    /// Comes back with the answer.
    pub number: u32,
    pub start: [f32; 3],
    /// Direction and length.
    pub way: [f32; 3],
    /// 0 for a ray, otherwise the size of a ball that moves along the way.
    pub radius: f32,
    pub reserved: u32,
}

/// A question: which rows with a body touch this ball? The answer is a [`Found`](crate::inbox::Found).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Near {
    /// Comes back with the answer.
    pub number: u32,
    /// So many rows at most, the nearest first. Never more than [`MOST_FOUND`].
    pub most: u32,
    pub centre: [f32; 3],
    /// Larger than 0.
    pub radius: f32,
}

/// Rows in the answer to one [`Near`].
pub const MOST_FOUND: u32 = 256;

/// One type of player request allowed in the next tick.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct Accept {
    pub kind: u16,
    pub bytes: u16,
    pub per_second: u16,
    pub reserved: u16,
}

/// A short player request or an event for a player. Unused bytes are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct Message {
    pub player: u32,
    pub kind: u16,
    pub bytes: u16,
    pub data: [u8; 32],
}

/// One command that was understood and checked.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Command {
    Sound(Sound),
    Effect(Effect),
    End(End),
    Cast(Cast),
    Near(Near),
    Accept(Accept),
    Request(Message),
    Event(Message),
}

/// Why one command was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BadCommand {
    Unknown(u16),
    TooLong(usize),
    WrongLength { name: &'static str, bytes: usize, expected: usize },
    WrongValue { name: &'static str, field: &'static str },
}

impl core::fmt::Display for BadCommand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BadCommand::Unknown(kind) => write!(f, "this engine does not know command {kind}"),
            BadCommand::TooLong(bytes) => {
                write!(f, "a command of {bytes} bytes is longer than the limit of {MAX_PAYLOAD}")
            }
            BadCommand::WrongLength { name, bytes, expected } => {
                write!(f, "{name}: has {bytes} bytes instead of {expected}")
            }
            BadCommand::WrongValue { name, field } => write!(f, "{name}: {field} is not a usable value"),
        }
    }
}

impl Command {
    /// Understands and checks one record.
    pub fn read(record: &Record<'_>) -> Result<Command, BadCommand> {
        fn one<T: Pod>(record: &Record<'_>, name: &'static str) -> Result<T, BadCommand> {
            record.read().ok_or(BadCommand::WrongLength { name, bytes: record.payload.len(), expected: size_of::<T>() })
        }
        fn all_finite(v: [f32; 3], name: &'static str, field: &'static str) -> Result<(), BadCommand> {
            if v.iter().all(|v| v.is_finite()) { Ok(()) } else { Err(BadCommand::WrongValue { name, field }) }
        }
        if record.payload.len() > MAX_PAYLOAD {
            return Err(BadCommand::TooLong(record.payload.len()));
        }
        match record.kind {
            kinds::SOUND => {
                let c: Sound = one(record, "sound")?;
                all_finite(c.position, "sound", "position")?;
                if !(0.0..=1.0).contains(&c.volume) {
                    return Err(BadCommand::WrongValue { name: "sound", field: "volume" });
                }
                Ok(Command::Sound(c))
            }
            kinds::EFFECT => {
                let c: Effect = one(record, "effect")?;
                all_finite(c.position, "effect", "position")?;
                if !(c.scale > 0.0 && c.scale.is_finite()) {
                    return Err(BadCommand::WrongValue { name: "effect", field: "scale" });
                }
                Ok(Command::Effect(c))
            }
            kinds::END => Ok(Command::End(one(record, "end")?)),
            kinds::CAST => {
                let c: Cast = one(record, "cast")?;
                all_finite(c.start, "cast", "start")?;
                all_finite(c.way, "cast", "way")?;
                if !(c.radius >= 0.0 && c.radius.is_finite()) {
                    return Err(BadCommand::WrongValue { name: "cast", field: "radius" });
                }
                Ok(Command::Cast(c))
            }
            kinds::NEAR => {
                let c: Near = one(record, "near")?;
                all_finite(c.centre, "near", "centre")?;
                if !(c.radius > 0.0 && c.radius.is_finite()) {
                    return Err(BadCommand::WrongValue { name: "near", field: "radius" });
                }
                Ok(Command::Near(c))
            }
            kinds::ACCEPT => {
                let a: Accept = one(record, "accept")?;
                if a.kind == 0 || a.bytes > 32 || !(1..=60).contains(&a.per_second) || a.reserved != 0 {
                    return Err(BadCommand::WrongValue { name: "accept", field: "type, length or rate" });
                }
                Ok(Command::Accept(a))
            }
            kinds::REQUEST | kinds::EVENT => {
                let m: Message = one(record, "message")?;
                if m.kind == 0 || m.bytes > 32 || m.data[m.bytes as usize..].iter().any(|b| *b != 0) {
                    return Err(BadCommand::WrongValue { name: "message", field: "type, length or padding" });
                }
                Ok(if record.kind == kinds::REQUEST { Command::Request(m) } else { Command::Event(m) })
            }
            other => Err(BadCommand::Unknown(other)),
        }
    }
}
