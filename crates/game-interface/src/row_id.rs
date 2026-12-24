use bytemuck::{Pod, Zeroable};

/// Names one row of one table for as long as the game runs, wherever the row moves.
///
/// The lower half is a slot that is used again after a row is removed. The upper half is the
/// generation, a number the table counts up with every new row. An old id therefore never points
/// to a new row. Zero means "no row", because generations start at 1.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Pod, Zeroable)]
pub struct RowId(pub u64);

impl RowId {
    pub const NONE: RowId = RowId(0);

    pub const fn new(slot: u32, generation: u32) -> RowId {
        RowId((generation as u64) << 32 | slot as u64)
    }
    pub const fn slot(self) -> u32 {
        self.0 as u32
    }
    pub const fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
    pub const fn is_none(self) -> bool {
        self.generation() == 0
    }
}
