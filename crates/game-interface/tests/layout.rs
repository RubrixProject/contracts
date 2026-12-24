//! Notices every change of a layout. The accepted layouts are in `layouts/<version>.txt`.
//!
//! When this test fails, the change you made breaks existing games. If you want it, raise
//! `VERSION` in `src/lib.rs`, follow `docs/changing-a-contract.md`, and run once with
//! `WRITE_LAYOUT=1` to store the layout of the new version.

#![allow(clippy::unwrap_used)]

use core::{any::type_name, mem::offset_of};
use game_interface::{description::*, *};
use std::{fmt::Write, path::Path};

/// Describes a record completely. The pattern without `..` fails to compile when a field is
/// missing here, so a new field cannot be forgotten.
macro_rules! record {
    ($out:expr, $name:ident { $($field:ident),* }) => {{
        #[allow(dead_code)]
        fn complete(r: $name) { let $name { $($field: _),* } = r; }
        fn field<T, F>(_: fn(&T) -> &F) -> (&'static str, usize) { (type_name::<F>(), size_of::<F>()) }
        writeln!($out, "\n{} ({} bytes, aligned to {})", stringify!($name), size_of::<$name>(), align_of::<$name>()).unwrap();
        let mut filled = 0;
        $(
            let (kind, size) = field(|r: &$name| &r.$field);
            writeln!($out, "  {:3}  {:<14} {}", offset_of!($name, $field), stringify!($field), kind.rsplit("::").next().unwrap()).unwrap();
            filled += size;
        )*
        assert_eq!(filled, size_of::<$name>(), "{} has gaps", stringify!($name));
    }};
}

const EXAMPLE: &[TableSpec] = &[TableSpec {
    name: "coin",
    number: 7,
    marks: marks::REPLICATED | marks::SAVED,
    columns: &[
        ColumnSpec { name: "pos", number: 21, kind: Kind::Vec3, size: 12, role: Some(Role::Position), of: 0 },
        ColumnSpec { name: "value", number: 22, kind: Kind::U32, size: 4, role: None, of: 0 },
        ColumnSpec { name: "next", number: 23, kind: Kind::Row, size: 8, role: None, of: 7 },
    ],
}];
const EXAMPLE_BYTES: [u8; encoded_len(EXAMPLE)] = encode(30, EXAMPLE);

fn hex(bytes: &[u8]) -> String {
    bytes.chunks(16).fold(String::new(), |mut s, line| {
        let line: Vec<String> = line.iter().map(|b| format!("{b:02x}")).collect();
        writeln!(s, "  {}", line.join(" ")).unwrap();
        s
    })
}

fn layout() -> String {
    use command::{Cast, Effect, End, Near, Sound};
    use inbox::{Changes, Found, Hit, Input, OldColumn, OldTable, RowOf, Step, Touch};
    use live::{LiveColumn, LiveTable, Outbox};
    use records::Head;

    let mut out = format!(
        "Layout of the game interface, version {VERSION}. Compared by tests/layout.rs, never edited by hand.\n"
    );
    let o = &mut out;
    writeln!(o, "\nNames\n  section {SECTION}").unwrap();
    writeln!(
        o,
        "  exports {} {} {} {} {}",
        exports::MEMORY,
        exports::RESERVE,
        exports::START,
        exports::TICK,
        exports::MIGRATE
    )
    .unwrap();
    writeln!(o, "  imports {}.{} {}.{}", imports::MODULE, imports::LOG, imports::MODULE, imports::PANIC).unwrap();

    writeln!(o, "\nDescription").unwrap();
    writeln!(
        o,
        "  limits: {MAX_TABLES} tables, {MAX_COLUMNS} columns, {MAX_NAME} bytes of name, {MAX_VALUE} bytes of value"
    )
    .unwrap();
    writeln!(o, "  marks: replicated {}, saved {}", marks::REPLICATED, marks::SAVED).unwrap();
    writeln!(o, "  ticks per second: {TICKS:?}").unwrap();
    writeln!(o, "  kinds: number, name, size, alignment").unwrap();
    for k in Kind::ALL {
        let size = k.size().map_or("own".into(), |s| s.to_string());
        writeln!(o, "  {:4} {:6} {:4} {:3}", k as u16, format!("{k:?}"), size, k.align()).unwrap();
    }
    record!(o, Header { major, minor, tables, columns, name_bytes, ticks });
    record!(o, TableEntry { number, marks, first_column, columns, name, name_bytes });
    record!(o, ColumnEntry { number, kind, size, role, reserved, of, name, name_bytes });
    writeln!(o, "\nRoles: number, name, kinds, what they need").unwrap();
    for r in Role::ALL {
        let needs = r.needs().map_or(String::new(), |n| format!(" {n:?}"));
        writeln!(o, "  {:4} {:8} {:?}{needs}", r as u16, format!("{r:?}"), r.kinds()).unwrap();
    }
    let names = |all: &[(u64, &str)]| {
        let all: Vec<String> = all.iter().map(|(number, name)| format!("{name} {number}")).collect();
        all.join(", ")
    };
    writeln!(o, "\nLooks: {}", names(&looks::ALL)).unwrap();
    writeln!(o, "Sounds: {}", names(&sounds::ALL)).unwrap();
    writeln!(o, "Effects: {}", names(&effects::ALL)).unwrap();
    writeln!(o, "First number of the game: {}", looks::FIRST_OWN).unwrap();
    use bodies as b;
    writeln!(
        o,
        "Bodies: none {}, rests {}, moved {}, free {}, character {}, zone {}",
        b::NONE,
        b::RESTS,
        b::MOVED,
        b::FREE,
        b::CHARACTER,
        b::ZONE
    )
    .unwrap();
    use buttons as k;
    writeln!(
        o,
        "Buttons: jump {}, run {}, use {}, first {}, second {}, one {}, two {}, three {}, four {}",
        k::JUMP,
        k::RUN,
        k::USE,
        k::FIRST,
        k::SECOND,
        k::ONE,
        k::TWO,
        k::THREE,
        k::FOUR
    )
    .unwrap();

    record!(o, Outbox { tables, table_count, commands, command_bytes });
    record!(o, LiveTable { rows, generation, ids, columns, column_count });
    record!(o, LiveColumn { values, stride });
    writeln!(o, "\nRow id: slot {:#x}, generation {:#x}", RowId::new(u32::MAX, 0).0, RowId::new(0, u32::MAX).0)
        .unwrap();

    record!(o, Head { kind, reserved, bytes });
    use inbox::kinds as i;
    writeln!(
        o,
        "\nInbox kinds: step {}, argument {}, input {}, changes {}, old table {}, hit {}, found {}, touch {}",
        i::STEP,
        i::ARGUMENT,
        i::INPUT,
        i::CHANGES,
        i::OLD_TABLE,
        i::HIT,
        i::FOUND,
        i::TOUCH
    )
    .unwrap();
    record!(o, Step { tick, seed, seconds, reserved });
    record!(o, Input { player, buttons, axes });
    record!(o, Changes { table, column, kind, size, count });
    record!(o, OldTable { number, rows, generation, columns });
    record!(o, OldColumn { number, kind, size, values, reserved });
    record!(o, Hit { row, table, number, hit, distance, point, normal });
    record!(o, Found { number, count });
    record!(o, RowOf { row, table, reserved });
    record!(o, Touch { row, other, table, other_table, begins, speed, point, normal });
    use command::kinds as c;
    writeln!(
        o,
        "\nCommand kinds: sound {}, effect {}, end {}, cast {}, near {}",
        c::SOUND,
        c::EFFECT,
        c::END,
        c::CAST,
        c::NEAR
    )
    .unwrap();
    use command::{Accept, Message};
    writeln!(
        o,
        "  owner {}, important {}, near {}, message {}, predict {}, accept {}, request {}, event {}",
        marks::OWNER,
        marks::IMPORTANT,
        marks::NEAR,
        i::MESSAGE,
        i::PREDICT,
        c::ACCEPT,
        c::REQUEST,
        c::EVENT
    )
    .unwrap();
    record!(o, Accept { kind, bytes, per_second, reserved });
    record!(o, Message { player, kind, bytes, data });
    record!(o, Sound { sound, position, volume });
    record!(o, Effect { effect, position, scale });
    record!(o, End { code, reserved });
    record!(o, Cast { except, except_table, number, start, way, radius, reserved });
    record!(o, Near { number, most, centre, radius });
    writeln!(o, "  most rows: {}", command::MOST_FOUND).unwrap();

    write!(
        o,
        "\nExample description: table coin (7, replicated and saved) with pos (21, Vec3, the position), value (22, U32) and next (23, a row of coin), 30 ticks\n{}",
        hex(&EXAMPLE_BYTES)
    )
    .unwrap();
    let mut list = Vec::new();
    records::append(&mut list, i::ARGUMENT, &[b"units=5"]);
    records::append(&mut list, c::END, &[bytemuck::bytes_of(&End { code: 3, reserved: 0 })]);
    write!(o, "\nExample records: an argument \"units=5\" and an end with code 3\n{}", hex(&list)).unwrap();
    out
}

#[test]
fn layouts_only_change_together_with_the_version() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("layouts/{VERSION}.txt"));
    let now = layout();
    if !path.exists() && std::env::var_os("WRITE_LAYOUT").is_some() {
        std::fs::write(&path, &now).unwrap();
    }
    let accepted = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!("no layout is stored for version {VERSION}. Run this test once with WRITE_LAYOUT=1")
    });
    let changed: Vec<String> = accepted
        .lines()
        .zip(now.lines())
        .filter(|(a, b)| a != b)
        .map(|(a, b)| format!("  was {a}\n  now {b}"))
        .collect();
    assert!(
        accepted == now,
        "a layout changed, but the version is still {VERSION}. Raise it (docs/changing-a-contract.md)\n{}",
        changed.join("\n")
    );
}

#[test]
fn the_example_reads_back() {
    let d = Description::parse(&EXAMPLE_BYTES).unwrap();
    assert_eq!(d.ticks, 30);
    assert_eq!((d.tables[0].name.as_str(), d.tables[0].number, d.tables[0].marks), ("coin", 7, 3));
    let columns: Vec<_> =
        d.tables[0].columns.iter().map(|c| (c.name.as_str(), c.number, c.kind, c.size, c.role, c.of)).collect();
    let wanted = [
        ("pos", 21, Kind::Vec3, 12, Some(Role::Position), 0),
        ("value", 22, Kind::U32, 4, None, 0),
        ("next", 23, Kind::Row, 8, None, 7),
    ];
    assert_eq!(columns, wanted);
}
