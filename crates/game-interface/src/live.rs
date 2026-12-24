//! Where a game keeps its tables right now. Read again after every call, because everything moves.

use bytemuck::{Pod, Zeroable};

/// What `start`, `tick` and `migrate` return the address of. Aligned to 4.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct Outbox {
    /// Address of one [`LiveTable`] for each described table, in the same order.
    pub tables: u32,
    pub table_count: u32,
    /// Address of the [commands](crate::command). Without commands it means nothing.
    pub commands: u32,
    /// Length of the commands in bytes.
    pub command_bytes: u32,
}

/// Current size and place of one table. Without rows, the addresses mean nothing.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct LiveTable {
    pub rows: u32,
    /// The highest generation this table has given to a row so far. See [`RowId`](crate::RowId).
    pub generation: u32,
    /// Address of one [`RowId`](crate::RowId) for each row, aligned to 8.
    pub ids: u32,
    /// Address of one [`LiveColumn`] for each described column, in the same order.
    pub columns: u32,
    pub column_count: u32,
}

/// Place of the values of one column.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct LiveColumn {
    /// Address of the first value, aligned as the kind of value demands.
    pub values: u32,
    /// Distance from one value to the next in bytes. At least the size of a value, and a multiple
    /// of its alignment. Larger than the size if a game keeps whole rows together.
    pub stride: u32,
}
