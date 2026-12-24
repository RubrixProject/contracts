//! What tables a game has. Stored in a custom section, so that engine, hub and tools can read it
//! without running the game.
//!
//! Layout: [`Header`], then all [`TableEntry`], then all [`ColumnEntry`], then the names as UTF-8.

use crate::{SECTION, VERSION, Version};
use alloc::{string::String, vec::Vec};
use bytemuck::{Pod, Zeroable};

pub const MAX_TABLES: usize = 256;
/// Of one table.
pub const MAX_COLUMNS: usize = 64;
/// What a game can choose. Physics always makes 60 steps per second, so these fit.
pub const TICKS: [u32; 3] = [60, 30, 20];
/// In bytes, for tables and columns.
pub const MAX_NAME: usize = 64;
/// Of `Bytes` and `Text`.
pub const MAX_VALUE: u16 = 256;

/// Marks of a table.
pub mod marks {
    /// Players receive the rows near them.
    pub const REPLICATED: u32 = 1;
    /// The table is part of a saved game.
    pub const SAVED: u32 = 2;
    /// Sent only to the player named by this row.
    pub const OWNER: u32 = 4;
    /// Prefer this table when there is little room.
    pub const IMPORTANT: u32 = 8;
    /// Use the smaller radius.
    pub const NEAR: u32 = 16;
    pub const ALL: u32 = REPLICATED | SAVED | OWNER | IMPORTANT | NEAR;
}

/// What a column holds. The numbers are part of the format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Kind {
    /// One byte, 0 or 1.
    Bool = 1,
    U8 = 2,
    I8 = 3,
    U16 = 4,
    I16 = 5,
    U32 = 6,
    I32 = 7,
    U64 = 8,
    I64 = 9,
    F32 = 10,
    F64 = 11,
    /// Two `f32`. This and the next two are positions, directions and rotations: always finite.
    Vec2 = 12,
    /// Three `f32`.
    Vec3 = 13,
    /// Four `f32`: x, y, z, w.
    Quat = 14,
    /// A [`RowId`](crate::RowId) of any table. May name a row that is gone.
    Row = 15,
    /// Number of an asset. Zero means none.
    Asset = 16,
    /// A fixed number of bytes.
    Bytes = 17,
    /// UTF-8 in a fixed number of bytes, filled up with zeros.
    Text = 18,
}

impl Kind {
    pub const ALL: [Kind; 18] = [
        Kind::Bool,
        Kind::U8,
        Kind::I8,
        Kind::U16,
        Kind::I16,
        Kind::U32,
        Kind::I32,
        Kind::U64,
        Kind::I64,
        Kind::F32,
        Kind::F64,
        Kind::Vec2,
        Kind::Vec3,
        Kind::Quat,
        Kind::Row,
        Kind::Asset,
        Kind::Bytes,
        Kind::Text,
    ];

    pub fn from_number(n: u16) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| *k as u16 == n)
    }
    /// Size of one value in bytes. `None` for the kinds whose columns choose it.
    pub const fn size(self) -> Option<u16> {
        Some(match self {
            Kind::Bool | Kind::U8 | Kind::I8 => 1,
            Kind::U16 | Kind::I16 => 2,
            Kind::U32 | Kind::I32 | Kind::F32 => 4,
            Kind::U64 | Kind::I64 | Kind::F64 | Kind::Vec2 | Kind::Row | Kind::Asset => 8,
            Kind::Vec3 => 12,
            Kind::Quat => 16,
            Kind::Bytes | Kind::Text => return None,
        })
    }
    /// What the address of a value must be a multiple of.
    pub const fn align(self) -> u32 {
        match self {
            Kind::Bool | Kind::U8 | Kind::I8 | Kind::Bytes | Kind::Text => 1,
            Kind::U16 | Kind::I16 => 2,
            Kind::U32 | Kind::I32 | Kind::F32 | Kind::Vec2 | Kind::Vec3 | Kind::Quat => 4,
            Kind::U64 | Kind::I64 | Kind::F64 | Kind::Row | Kind::Asset => 8,
        }
    }
}

/// What the engine uses a column for, besides keeping it. The numbers are part of the format.
///
/// "Rows that can be seen" and the two chapters after it in the specification say what each one means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Role {
    /// Where the row is.
    Position = 1,
    Rotation = 2,
    /// 1 leaves the look as large as it was made.
    Scale = 3,
    /// Which model the row shows. Zero means none. See [`looks`](crate::looks).
    Look = 4,
    /// Multiplied with the colours of the look.
    Colour = 5,
    /// Another number than before means: the row is in a new place and did not move there.
    Jump = 6,
    /// How the row takes part in physics. See [`bodies`](crate::bodies).
    Body = 7,
    /// The solid form. Without it, the one of the look.
    Solid = 8,
    /// Metres per second.
    Velocity = 9,
    /// Turning around the direction of this vector, in radians per second.
    Spin = 10,
    /// Kilograms. 0 leaves it to the engine.
    Mass = 11,
    Friction = 12,
    /// 0 stops at a wall, 1 comes back as fast as it came.
    Bounce = 13,
    /// Where a character wants to go, in metres per second.
    Walk = 14,
    /// Whether a character stands on something. Written by the engine.
    Ground = 15,
    /// Whether the game wants to know what the row touches.
    Touch = 16,
    /// The row that a camera looks at.
    Follow = 17,
    /// What the camera looks at, seen from the place of that row, in metres.
    Eye = 18,
    /// How far behind that point the camera is.
    Distance = 19,
    /// Whose camera or whose words these are. Without it, everybody's.
    Player = 20,
    /// A line of text on the screen.
    Words = 21,
    /// Where on the screen, from 0, 0 in the upper left corner to 1, 1.
    Screen = 22,
    /// How high a line of text is, in parts of the height of the screen.
    Size = 23,
}

impl Role {
    pub const ALL: [Role; 23] = [
        Role::Position,
        Role::Rotation,
        Role::Scale,
        Role::Look,
        Role::Colour,
        Role::Jump,
        Role::Body,
        Role::Solid,
        Role::Velocity,
        Role::Spin,
        Role::Mass,
        Role::Friction,
        Role::Bounce,
        Role::Walk,
        Role::Ground,
        Role::Touch,
        Role::Follow,
        Role::Eye,
        Role::Distance,
        Role::Player,
        Role::Words,
        Role::Screen,
        Role::Size,
    ];

    pub fn from_number(n: u16) -> Option<Role> {
        Role::ALL.into_iter().find(|r| *r as u16 == n)
    }
    /// What a column with this role can hold.
    pub const fn kinds(self) -> &'static [Kind] {
        match self {
            Role::Position | Role::Velocity | Role::Spin | Role::Walk | Role::Eye => &[Kind::Vec3],
            Role::Rotation => &[Kind::Quat, Kind::F32],
            Role::Scale => &[Kind::F32, Kind::Vec3],
            Role::Look | Role::Solid => &[Kind::Asset],
            Role::Colour | Role::Player => &[Kind::U32],
            Role::Jump => &[Kind::U8, Kind::U16, Kind::U32, Kind::U64],
            Role::Body => &[Kind::U8],
            Role::Mass | Role::Friction | Role::Bounce | Role::Distance | Role::Size => &[Kind::F32],
            Role::Ground | Role::Touch => &[Kind::Bool],
            Role::Follow => &[Kind::Row],
            Role::Words => &[Kind::Text],
            Role::Screen => &[Kind::Vec2],
        }
    }
    /// Without this other role in the same table, a column with this one makes no sense.
    pub const fn needs(self) -> Option<Role> {
        match self {
            Role::Look | Role::Body => Some(Role::Position),
            Role::Words => Some(Role::Screen),
            _ => None,
        }
    }
    const fn takes(self, kind: Kind) -> bool {
        let kinds = self.kinds();
        let mut i = 0;
        while i < kinds.len() {
            if kinds[i] as u16 == kind as u16 {
                return true;
            }
            i += 1;
        }
        false
    }
}

// ---- Layout ----

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Header {
    /// These two stay in this place in every future version, so that any engine can name the
    /// version of any game.
    pub major: u16,
    pub minor: u16,
    pub tables: u32,
    pub columns: u32,
    pub name_bytes: u32,
    /// How often per second the game wants to be called: one of [`TICKS`].
    pub ticks: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct TableEntry {
    /// Permanent number of the table, unique in the game, not zero.
    pub number: u32,
    pub marks: u32,
    /// The columns of a table follow each other, table by table.
    pub first_column: u32,
    pub columns: u32,
    /// Place in the names.
    pub name: u32,
    pub name_bytes: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct ColumnEntry {
    /// Permanent number of the field, unique in the table, not zero.
    pub number: u32,
    pub kind: u16,
    /// Bytes of one value.
    pub size: u16,
    /// A [`Role`], or zero.
    pub role: u16,
    pub reserved: u16,
    /// For [`Kind::Row`]: number of the table whose rows the values name. Zero if it can be any table.
    pub of: u32,
    pub name: u32,
    pub name_bytes: u32,
}

// ---- Writing, while the game is compiled ----

/// A table as the SDK knows it at compile time.
#[derive(Clone, Copy)]
pub struct TableSpec {
    pub name: &'static str,
    pub number: u32,
    pub marks: u32,
    pub columns: &'static [ColumnSpec],
}

#[derive(Clone, Copy)]
pub struct ColumnSpec {
    pub name: &'static str,
    pub number: u32,
    pub kind: Kind,
    pub size: u16,
    pub role: Option<Role>,
    /// See [`ColumnEntry::of`].
    pub of: u32,
}

/// Length of what [`encode`] writes.
pub const fn encoded_len(tables: &[TableSpec]) -> usize {
    let mut len = size_of::<Header>();
    let mut t = 0;
    while t < tables.len() {
        len += size_of::<TableEntry>() + tables[t].name.len();
        let mut c = 0;
        while c < tables[t].columns.len() {
            len += size_of::<ColumnEntry>() + tables[t].columns[c].name.len();
            c += 1;
        }
        t += 1;
    }
    len
}

struct Out<const N: usize> {
    bytes: [u8; N],
    at: usize,
}

impl<const N: usize> Out<N> {
    const fn put(mut self, from: &[u8]) -> Self {
        let mut i = 0;
        while i < from.len() {
            self.bytes[self.at + i] = from[i];
            i += 1;
        }
        self.at += from.len();
        self
    }
    const fn u16(self, v: u16) -> Self {
        self.put(&v.to_le_bytes())
    }
    const fn u32(self, v: u32) -> Self {
        self.put(&v.to_le_bytes())
    }
}

/// Writes a description at compile time. `ticks` is one of [`TICKS`], `N` must be [`encoded_len`] of the same tables.
///
/// # Panics
/// If the tables break a rule of the format. At compile time, that is a compile error.
pub const fn encode<const N: usize>(ticks: u32, tables: &[TableSpec]) -> [u8; N] {
    assert!(ticks_fit(ticks), "a game has 60, 30 or 20 ticks per second");
    assert!(tables.len() <= MAX_TABLES, "a game can have 256 tables");
    let (mut columns, mut names) = (0, 0);
    let mut t = 0;
    while t < tables.len() {
        let table = &tables[t];
        assert!(table.number != 0, "zero is not a table number");
        assert!(table.marks & !marks::ALL == 0, "unknown table mark");
        assert!(
            table.marks & marks::OWNER == 0 || has_role(table.columns, Role::Player),
            "owner-only rows need a player"
        );
        assert!(!table.columns.is_empty() && table.columns.len() <= MAX_COLUMNS, "a table has 1 to 64 fields");
        assert!(!table.name.is_empty() && table.name.len() <= MAX_NAME, "a table name has 1 to 64 bytes");
        let mut other = 0;
        while other < t {
            assert!(tables[other].number != table.number, "two tables have the same name or number");
            other += 1;
        }
        let mut c = 0;
        while c < table.columns.len() {
            let column = &table.columns[c];
            assert!(column.number != 0, "zero is not a field number");
            assert!(!column.name.is_empty() && column.name.len() <= MAX_NAME, "a field name has 1 to 64 bytes");
            assert!(size_fits(column.kind, column.size), "a value of Text or bytes has 1 to 256 bytes");
            if let Some(role) = column.role {
                assert!(role.takes(column.kind), "the type of a field does not fit its role");
            }
            let mut other = 0;
            while other < c {
                assert!(table.columns[other].number != column.number, "two fields have the same name or number");
                assert!(
                    column.role.is_none() || role_number(&table.columns[other]) != role_number(column),
                    "two fields of a table have the same role"
                );
                other += 1;
            }
            names += column.name.len();
            c += 1;
        }
        let mut c = 0;
        while c < table.columns.len() {
            let column = &table.columns[c];
            if let Some(role) = column.role
                && let Some(needed) = role.needs()
            {
                assert!(has_role(table.columns, needed), "a look and a body need a position, and words need a screen");
            }
            assert!(column.of == 0 || matches!(column.kind, Kind::Row), "only a row id names a table");
            c += 1;
        }
        columns += table.columns.len();
        names += table.name.len();
        t += 1;
    }

    let mut out = Out { bytes: [0; N], at: 0 };
    out = out.u16(VERSION.major).u16(VERSION.minor);
    out = out.u32(tables.len() as u32).u32(columns as u32).u32(names as u32).u32(ticks);
    // Names are stored table by table: the name of the table, then those of its fields.
    let (mut column, mut name, mut t) = (0, 0, 0);
    while t < tables.len() {
        let table = &tables[t];
        out = out.u32(table.number).u32(table.marks);
        out = out.u32(column).u32(table.columns.len() as u32);
        out = out.u32(name).u32(table.name.len() as u32);
        column += table.columns.len() as u32;
        name += table.name.len() as u32;
        let mut c = 0;
        while c < table.columns.len() {
            name += table.columns[c].name.len() as u32;
            c += 1;
        }
        t += 1;
    }
    name = 0;
    t = 0;
    while t < tables.len() {
        name += tables[t].name.len() as u32;
        let mut c = 0;
        while c < tables[t].columns.len() {
            let column = &tables[t].columns[c];
            out = out.u32(column.number).u16(column.kind as u16).u16(column.size);
            out = out.u16(role_number(column)).u16(0).u32(column.of);
            out = out.u32(name).u32(column.name.len() as u32);
            name += column.name.len() as u32;
            c += 1;
        }
        t += 1;
    }
    t = 0;
    while t < tables.len() {
        out = out.put(tables[t].name.as_bytes());
        let mut c = 0;
        while c < tables[t].columns.len() {
            out = out.put(tables[t].columns[c].name.as_bytes());
            c += 1;
        }
        t += 1;
    }
    assert!(out.at == N, "the length is not encoded_len of these tables");
    out.bytes
}

const fn role_number(column: &ColumnSpec) -> u16 {
    match column.role {
        Some(role) => role as u16,
        None => 0,
    }
}

const fn has_role(columns: &[ColumnSpec], role: Role) -> bool {
    let mut c = 0;
    while c < columns.len() {
        if role_number(&columns[c]) == role as u16 {
            return true;
        }
        c += 1;
    }
    false
}

const fn ticks_fit(ticks: u32) -> bool {
    let mut i = 0;
    while i < TICKS.len() {
        if TICKS[i] == ticks {
            return true;
        }
        i += 1;
    }
    false
}

const fn size_fits(kind: Kind, size: u16) -> bool {
    match kind.size() {
        Some(s) => s == size,
        None => size >= 1 && size <= MAX_VALUE,
    }
}

// ---- Reading, from a game we do not trust ----

/// A description that follows every rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Description {
    pub version: Version,
    /// Calls per second.
    pub ticks: u32,
    pub tables: Vec<Table>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub number: u32,
    pub marks: u32,
    pub columns: Vec<Column>,
}

impl Table {
    /// Place of the column with this role. There is one at most.
    pub fn with_role(&self, role: Role) -> Option<usize> {
        self.columns.iter().position(|c| c.role == Some(role))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub number: u32,
    pub kind: Kind,
    pub size: u16,
    pub role: Option<Role>,
    /// For row ids: number of the table they belong to, if it is always the same one. Zero otherwise. The table may be
    /// missing.
    pub of: u32,
}

/// Why a module has no usable description.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BadDescription {
    /// Not a WebAssembly module, or cut off.
    NotAModule,
    /// The module has no section with a description, so it was not made for this interface.
    Missing,
    /// Two parts of the program both describe themselves as the game.
    Twice,
    /// Made for another version of the interface.
    OtherVersion { game: Version, engine: Version },
    /// Lengths do not match, or a number is outside its range.
    Damaged(&'static str),
    /// A rule is broken in this table.
    Table { index: usize, cause: &'static str },
}

impl core::fmt::Display for BadDescription {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BadDescription::NotAModule => write!(f, "this is not a WebAssembly module, or it is damaged"),
            BadDescription::Missing => {
                write!(f, "this module does not describe a game (it has no section \"{SECTION}\")")
            }
            BadDescription::Twice => {
                write!(f, "this module describes more than one game. Mark only one struct with #[game]")
            }
            BadDescription::OtherVersion { game, engine } => {
                write!(
                    f,
                    "this game was made for version {game} of the game interface, and this engine runs version {engine}. Build the game with a matching SDK"
                )
            }
            BadDescription::Damaged(cause) => write!(f, "the description of this game is damaged: {cause}"),
            BadDescription::Table { index, cause } => {
                write!(f, "the description of table {index} in this game is wrong: {cause}")
            }
        }
    }
}
impl core::error::Error for BadDescription {}

impl Description {
    /// Finds and reads the description inside a WebAssembly module.
    pub fn of_module(module: &[u8]) -> Result<Description, BadDescription> {
        Description::parse(find(module)?)
    }

    /// Reads the content of the section.
    pub fn parse(section: &[u8]) -> Result<Description, BadDescription> {
        let short = BadDescription::Damaged("it is too short");
        // The version comes first and alone: a later version may change everything after it.
        let v = section.first_chunk::<4>().ok_or(short.clone())?;
        let game = Version { major: u16::from_le_bytes([v[0], v[1]]), minor: u16::from_le_bytes([v[2], v[3]]) };
        if !VERSION.runs(game) {
            return Err(BadDescription::OtherVersion { game, engine: VERSION });
        }
        let (head, rest) = section.split_at_checked(size_of::<Header>()).ok_or(short.clone())?;
        let head: Header = bytemuck::pod_read_unaligned(head);
        let (tables, columns) = (head.tables as usize, head.columns as usize);
        if tables > MAX_TABLES || columns > tables * MAX_COLUMNS {
            return Err(BadDescription::Damaged("it lists too many tables or fields"));
        }
        if !ticks_fit(head.ticks) {
            return Err(BadDescription::Damaged("a game has 60, 30 or 20 ticks per second"));
        }
        let (table_bytes, rest) = rest.split_at_checked(tables * size_of::<TableEntry>()).ok_or(short.clone())?;
        let (column_bytes, names) = rest.split_at_checked(columns * size_of::<ColumnEntry>()).ok_or(short.clone())?;
        if names.len() < head.name_bytes as usize {
            return Err(short);
        }
        if names.len() > head.name_bytes as usize {
            return Err(BadDescription::Twice); // the linker joins sections with the same name
        }

        let mut result = Vec::with_capacity(tables);
        let mut next_column = 0;
        for (index, entry) in entries::<TableEntry>(table_bytes).enumerate() {
            let wrong = |cause| BadDescription::Table { index, cause };
            if entry.number == 0 || result.iter().any(|t: &Table| t.number == entry.number) {
                return Err(wrong("its number is zero or used twice"));
            }
            if entry.marks & !marks::ALL != 0 {
                return Err(wrong("it has an unknown mark"));
            }
            let count = entry.columns as usize;
            if entry.first_column as usize != next_column
                || count == 0
                || count > MAX_COLUMNS
                || count > columns - next_column
            {
                return Err(wrong("its fields are not in the list of fields"));
            }
            next_column += count;
            let mut table = Table {
                name: name(names, entry.name, entry.name_bytes).ok_or(wrong("its name is not valid"))?,
                number: entry.number,
                marks: entry.marks,
                columns: Vec::with_capacity(count),
            };
            for c in entries::<ColumnEntry>(column_bytes).skip(entry.first_column as usize).take(count) {
                let kind = Kind::from_number(c.kind).ok_or(wrong("a field has an unknown type"))?;
                if !size_fits(kind, c.size) {
                    return Err(wrong("the size of a field does not fit its type"));
                }
                if c.number == 0 || table.columns.iter().any(|o| o.number == c.number) {
                    return Err(wrong("the number of a field is zero or used twice"));
                }
                let role = match c.role {
                    0 => None,
                    n => Some(Role::from_number(n).ok_or(wrong("a field has an unknown role"))?),
                };
                if role.is_some_and(|r| !r.takes(kind)) {
                    return Err(wrong("the type of a field does not fit its role"));
                }
                if role.is_some_and(|r| table.with_role(r).is_some()) {
                    return Err(wrong("two fields have the same role"));
                }
                if c.reserved != 0 {
                    return Err(wrong("a reserved number of a field is not zero"));
                }
                if c.of != 0 && kind != Kind::Row {
                    return Err(wrong("a field that is no row id names a table"));
                }
                let name = name(names, c.name, c.name_bytes).ok_or(wrong("the name of a field is not valid"))?;
                table.columns.push(Column { name, number: c.number, kind, size: c.size, role, of: c.of });
            }
            for needed in table.columns.iter().filter_map(|c| c.role?.needs()) {
                if table.with_role(needed).is_none() {
                    return Err(wrong("a look and a body need a position, and words need a screen"));
                }
            }
            if table.marks & marks::OWNER != 0 && table.with_role(Role::Player).is_none() {
                return Err(wrong("owner-only rows need a player"));
            }
            result.push(table);
        }
        if next_column != columns {
            return Err(BadDescription::Damaged("some fields belong to no table"));
        }
        Ok(Description { version: game, ticks: head.ticks, tables: result })
    }
}

fn entries<T: Pod>(bytes: &[u8]) -> impl Iterator<Item = T> + '_ {
    bytes.chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned)
}

fn name(names: &[u8], at: u32, bytes: u32) -> Option<String> {
    let end = at.checked_add(bytes)?;
    let text = core::str::from_utf8(names.get(at as usize..end as usize)?).ok()?;
    // Names are shown in logs and tools, so they must not be able to disturb them.
    let plain = !text.is_empty() && text.len() <= MAX_NAME && !text.chars().any(char::is_control);
    plain.then(|| String::from(text))
}

/// Content of the section with the description, found without decoding anything else.
pub fn find(module: &[u8]) -> Result<&[u8], BadDescription> {
    let mut rest = module.strip_prefix(b"\0asm\x01\0\0\0").ok_or(BadDescription::NotAModule)?;
    let mut found = None;
    while let [id, after @ ..] = rest {
        let (size, body) = leb128(after).ok_or(BadDescription::NotAModule)?;
        let (section, next) = body.split_at_checked(size as usize).ok_or(BadDescription::NotAModule)?;
        if *id == 0 {
            let (length, text) = leb128(section).ok_or(BadDescription::NotAModule)?;
            let (name, content) = text.split_at_checked(length as usize).ok_or(BadDescription::NotAModule)?;
            if name == SECTION.as_bytes() && found.replace(content).is_some() {
                return Err(BadDescription::Twice);
            }
        }
        rest = next;
    }
    found.ok_or(BadDescription::Missing)
}

/// An unsigned number as WebAssembly stores it, and what follows it.
fn leb128(bytes: &[u8]) -> Option<(u32, &[u8])> {
    let mut value = 0u64;
    for (i, b) in bytes.iter().take(5).enumerate() {
        value |= u64::from(b & 0x7f) << (7 * i);
        if b & 0x80 == 0 {
            return Some((u32::try_from(value).ok()?, &bytes[i + 1..]));
        }
    }
    None
}
