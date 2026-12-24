//! What the engine tells a game before each call: a list of [`records`](crate::records).
//!
//! A game learns about the outside only from here. The same inbox therefore always gives the same
//! result. The first record is always a [`Step`]. A game skips records it does not know.

use crate::{RowId, description::Kind, records};
use alloc::vec::Vec;
use bytemuck::{Pod, Zeroable};

pub mod kinds {
    pub const STEP: u16 = 1;
    pub const ARGUMENT: u16 = 2;
    pub const INPUT: u16 = 3;
    pub const CHANGES: u16 = 4;
    pub const OLD_TABLE: u16 = 5;
    pub const HIT: u16 = 6;
    pub const FOUND: u16 = 7;
    pub const TOUCH: u16 = 8;
    pub const MESSAGE: u16 = 9;
    pub const PREDICT: u16 = 10;
}

/// Longest argument in bytes.
pub const MAX_ARGUMENT: usize = 4096;

/// Where the game stands. First record of every inbox.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Step {
    /// 0 for `start`, then 1, 2, 3 and so on. `migrate` gets the tick the old version reached.
    pub tick: u64,
    /// Source of all randomness. Different for every tick, the same when a tick is repeated.
    pub seed: u64,
    /// Length of a tick in seconds. Follows from the description, so only a reload can change it.
    pub seconds: f32,
    pub reserved: u32,
}

/// What one player does during this tick. A player without this record is not in the game.
/// The records are sorted by player.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Input {
    /// A number made for this game. Never an account.
    pub player: u32,
    /// See [`buttons`](crate::buttons). A button that was pressed only between two ticks counts as pressed.
    pub buttons: u32,
    /// Always finite. Where the player wants to go, seen from where they look: to the right and forward, together never
    /// longer than 1. Then where they look: the angle around the vertical axis as in a column with the role `Rotation`,
    /// and the angle up from the horizon, never more than a quarter of a circle.
    pub axes: [f32; 4],
}

/// Values the engine changed since the last tick, such as positions of physics bodies.
/// Followed by `count` row ids, then `count` values. Rows that are gone are skipped.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Changes {
    /// Permanent numbers of table and field.
    pub table: u32,
    pub column: u32,
    pub kind: u16,
    pub size: u16,
    pub count: u32,
}

/// The answer to a [`Cast`](crate::command::Cast) of the last tick, as things are now.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Hit {
    /// The row that was hit, or none.
    pub row: RowId,
    /// Permanent number of its table. 0 if something was hit that belongs to no row, such as the ground.
    pub table: u32,
    /// The number from the question.
    pub number: u32,
    /// 1 if anything was hit. Otherwise everything below is 0.
    pub hit: u32,
    /// How far the ray or the ball came, in metres.
    pub distance: f32,
    pub point: [f32; 3],
    /// Away from the surface that was hit. Its length is 1. 0 if the start is inside of something.
    pub normal: [f32; 3],
}

/// The answer to a [`Near`](crate::command::Near) of the last tick. Followed by `count` times [`RowOf`], nearest first.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Found {
    /// The number from the question.
    pub number: u32,
    pub count: u32,
}

/// A row, and which table it is in.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct RowOf {
    pub row: RowId,
    /// Permanent number of the table.
    pub table: u32,
    pub reserved: u32,
}

/// Something began or stopped touching a row that asked for it with the role `Touch`. If both sides asked, there are two
/// records.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Touch {
    /// The row that asked.
    pub row: RowId,
    /// What it touches. None if that belongs to no row, such as the ground.
    pub other: RowId,
    pub table: u32,
    pub other_table: u32,
    /// 1 if it began, 0 if it ended. At the end, everything below is 0.
    pub begins: u32,
    /// How fast the two came together, in metres per second. 0 for zones.
    pub speed: f32,
    pub point: [f32; 3],
    /// From the other one to the row that asked. Its length is 1, or 0 for zones.
    pub normal: [f32; 3],
}

/// One table of the old version, for `migrate`. Followed by `columns` times [`OldColumn`], then
/// `rows` row ids, then the values.
///
/// If the type of a field changed and every old value fits the new type, the field is listed
/// twice: once converted, once as it was.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct OldTable {
    pub number: u32,
    pub rows: u32,
    /// Generations of new rows must be higher than this.
    pub generation: u32,
    pub columns: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct OldColumn {
    pub number: u32,
    pub kind: u16,
    pub size: u16,
    /// Where the values start, counted from the start of the payload. A multiple of 8.
    pub values: u32,
    pub reserved: u32,
}

/// Puts an inbox together. The engine adds the [`Step`] itself, so this holds the rest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inbox {
    list: Vec<u8>,
}

impl Inbox {
    pub fn new() -> Inbox {
        Inbox::default()
    }
    /// Reads what [`as_bytes`](Inbox::as_bytes) gave, in another process.
    ///
    /// Only the framing and the kinds a caller may send are checked. The game copes with the rest.
    pub fn from_bytes(list: Vec<u8>) -> Result<Inbox, &'static str> {
        for record in records::Records::new(&list) {
            match record.map_err(|_| "a record is cut off")?.kind {
                kinds::INPUT | kinds::CHANGES => {}
                _ => return Err("only inputs and changes may come from outside"),
            }
        }
        Ok(Inbox { list })
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.list
    }
    /// Empties it and keeps its space.
    pub fn clear(&mut self) {
        self.list.clear();
    }
    /// Adds everything that another one holds.
    pub fn extend(&mut self, other: &Inbox) {
        self.list.extend_from_slice(&other.list);
    }
    /// Deliver a checked player request or server event.
    pub fn message(&mut self, message: &crate::command::Message) {
        records::append(&mut self.list, kinds::MESSAGE, &[bytemuck::bytes_of(message)]);
    }
    /// Run movement for the player on this computer.
    pub fn predict(&mut self, player: u32) {
        records::append(&mut self.list, kinds::PREDICT, &[&player.to_le_bytes()]);
    }
    pub fn hit(&mut self, hit: &Hit) {
        records::append(&mut self.list, kinds::HIT, &[bytemuck::bytes_of(hit)]);
    }
    pub fn found(&mut self, number: u32, rows: &[RowOf]) {
        let head = Found { number, count: rows.len() as u32 };
        records::append(&mut self.list, kinds::FOUND, &[bytemuck::bytes_of(&head), bytemuck::cast_slice(rows)]);
    }
    pub fn touch(&mut self, touch: &Touch) {
        records::append(&mut self.list, kinds::TOUCH, &[bytemuck::bytes_of(touch)]);
    }
    /// What one player does. Values that are not finite become zero. Add players in order.
    pub fn input(&mut self, mut input: Input) {
        for a in &mut input.axes {
            if !a.is_finite() {
                *a = 0.0;
            }
        }
        records::append(&mut self.list, kinds::INPUT, &[bytemuck::bytes_of(&input)]);
    }
    /// New values for some rows of a column. `values` holds one value of `kind` for each id.
    ///
    /// # Panics
    /// If the lengths do not match.
    pub fn changes(&mut self, table: u32, column: u32, kind: Kind, rows: &[RowId], values: &[u8]) {
        let size = values.len().checked_div(rows.len()).unwrap_or(0);
        assert!(
            values.len() == size * rows.len() && kind.size().is_none_or(|s| usize::from(s) == size || rows.is_empty()),
            "one value for each row"
        );
        let head = Changes { table, column, kind: kind as u16, size: size as u16, count: rows.len() as u32 };
        records::append(
            &mut self.list,
            kinds::CHANGES,
            &[bytemuck::bytes_of(&head), bytemuck::cast_slice(rows), values],
        );
    }
}
