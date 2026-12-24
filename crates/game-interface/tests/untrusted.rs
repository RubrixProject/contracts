//! Everything a hostile or damaged module can put in front of the readers.

#![allow(clippy::unwrap_used)]

use game_interface::{command::*, description::*, inbox::*, records::*, *};

const TABLES: &[TableSpec] = &[
    TableSpec {
        name: "a",
        number: 1,
        marks: 0,
        columns: &[ColumnSpec { name: "x", number: 1, kind: Kind::F32, size: 4, role: None, of: 0 }],
    },
    TableSpec {
        name: "b",
        number: 2,
        marks: 1,
        columns: &[
            ColumnSpec { name: "name", number: 1, kind: Kind::Text, size: 24, role: None, of: 0 },
            ColumnSpec { name: "id", number: 2, kind: Kind::Row, size: 8, role: None, of: 0 },
        ],
    },
];
const GOOD: [u8; encoded_len(TABLES)] = encode(60, TABLES);

fn section(name: &str, content: &[u8]) -> Vec<u8> {
    let mut s = vec![name.len() as u8];
    s.extend_from_slice(name.as_bytes());
    s.extend_from_slice(content);
    let mut out = vec![0];
    let mut n = s.len();
    while n > 127 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
    out.extend_from_slice(&s);
    out
}
fn module(sections: &[Vec<u8>]) -> Vec<u8> {
    [b"\0asm\x01\0\0\0".to_vec(), sections.concat()].concat()
}

#[test]
fn a_description_is_found_between_other_sections() {
    let m = module(&[section("name", b"abc"), section(SECTION, &GOOD), section("producers", &[0; 300])]);
    assert_eq!(Description::of_module(&m).unwrap(), Description::parse(&GOOD).unwrap());
}

#[test]
fn modules_without_exactly_one_description_are_refused() {
    let one = section(SECTION, &GOOD);
    assert_eq!(Description::of_module(b"MZ"), Err(BadDescription::NotAModule));
    assert_eq!(Description::of_module(&module(&[])), Err(BadDescription::Missing));
    assert_eq!(Description::of_module(&module(&[one.clone(), one])), Err(BadDescription::Twice));
    assert_eq!(
        Description::of_module(&module(&[section(SECTION, &[GOOD, GOOD].concat())])),
        Err(BadDescription::Twice)
    );
}

#[test]
fn every_shortened_module_and_description_is_refused() {
    let m = module(&[section(SECTION, &GOOD)]);
    for n in 0..m.len() {
        assert!(Description::of_module(&m[..n]).is_err(), "cut after {n} bytes");
    }
    for n in 0..GOOD.len() {
        assert!(Description::parse(&GOOD[..n]).is_err(), "cut after {n} bytes");
    }
}

/// Every byte with a few wrong values: an error or another valid description, never a panic.
#[test]
fn a_changed_byte_never_panics() {
    let mut refused = 0;
    for i in 0..GOOD.len() {
        for v in [0, 1, 0x7f, 0x80, 0xff] {
            let mut bad = GOOD;
            bad[i] = v;
            refused += usize::from(Description::parse(&bad).is_err());
        }
    }
    assert!(refused > GOOD.len(), "most of these changes break a rule, but only {refused} were refused");
}

/// A table with a place and a look, and what happens if one number of its columns is another one.
#[test]
fn roles_that_make_no_sense_are_refused() {
    const COLUMNS: [ColumnSpec; 3] = [
        ColumnSpec { name: "pos", number: 1, kind: Kind::Vec3, size: 12, role: Some(Role::Position), of: 0 },
        ColumnSpec { name: "look", number: 2, kind: Kind::Asset, size: 8, role: Some(Role::Look), of: 0 },
        ColumnSpec { name: "aim", number: 3, kind: Kind::Vec3, size: 12, role: None, of: 0 },
    ];
    const SHOWN: &[TableSpec] = &[TableSpec { name: "a", number: 1, marks: 0, columns: &COLUMNS }];
    const BYTES: [u8; encoded_len(SHOWN)] = encode(20, SHOWN);

    let read = Description::parse(&BYTES).unwrap();
    let found: Vec<_> = Role::ALL.into_iter().filter_map(|r| Some((r, read.tables[0].with_role(r)?))).collect();
    assert_eq!(found, [(Role::Position, 0), (Role::Look, 1)]);
    let with = |column: usize, field: usize, value: u16| {
        let at = size_of::<Header>() + size_of::<TableEntry>() + column * size_of::<ColumnEntry>() + field;
        let mut bytes = BYTES;
        bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
        match Description::parse(&bytes) {
            Err(BadDescription::Table { index: 0, cause }) => cause,
            other => panic!("column {column}, field at {field} = {value} gave {other:?}"),
        }
    };
    let role = core::mem::offset_of!(ColumnEntry, role);
    assert_eq!(with(2, role, Role::ALL.len() as u16 + 1), "a field has an unknown role");
    assert_eq!(with(2, role, Role::Rotation as u16), "the type of a field does not fit its role");
    assert_eq!(with(2, role, Role::Position as u16), "two fields have the same role");
    assert_eq!(with(0, role, 0), "a look and a body need a position, and words need a screen");
    assert_eq!(with(1, role + 2, 1), "a reserved number of a field is not zero");
    assert_eq!(with(2, core::mem::offset_of!(ColumnEntry, of), 5), "a field that is no row id names a table");

    let mut bytes = BYTES;
    for ticks in 0..=100u32 {
        bytes[core::mem::offset_of!(Header, ticks)..][..4].copy_from_slice(&ticks.to_le_bytes());
        assert_eq!(Description::parse(&bytes).is_ok(), TICKS.contains(&ticks), "{ticks} ticks per second");
    }
}

#[test]
fn another_version_is_named() {
    let mut other = GOOD;
    other[0] = 3;
    // Whatever follows, the version is readable.
    let error = Description::parse(&other[..4]).unwrap_err();
    assert_eq!(
        error,
        BadDescription::OtherVersion { game: Version { major: 3, minor: VERSION.minor }, engine: VERSION }
    );
    assert!(error.to_string().contains(&format!("3.{}", VERSION.minor)), "{error}");
}

#[test]
fn versions_fit_as_promised() {
    let v = |major, minor| Version { major, minor };
    assert!(v(0, 1).runs(v(0, 1)) && !v(0, 2).runs(v(0, 1)) && !v(0, 1).runs(v(0, 2)));
    assert!(v(1, 4).runs(v(1, 0)) && !v(1, 0).runs(v(1, 4)) && !v(2, 0).runs(v(1, 0)));
}

#[test]
fn records_survive_writing_and_reading() {
    let mut list = Vec::new();
    for n in 0..20u8 {
        append(&mut list, n.into(), &[&vec![n; n as usize / 2], &vec![n; n as usize - n as usize / 2]]);
        assert_eq!(list.len() % ALIGN, 0);
    }
    let read: Vec<_> = Records::new(&list).map(Result::unwrap).collect();
    assert!(
        read.len() == 20 && read.iter().enumerate().all(|(n, r)| r.kind as usize == n && r.payload == vec![n as u8; n])
    );
}

#[test]
fn a_length_outside_the_list_ends_it_with_an_error() {
    let mut list = Vec::new();
    append(&mut list, 1, &[&[1; 8]]);
    append(&mut list, 2, &[&[2; 8]]);
    for bytes in [9u32, 1 << 20, u32::MAX - 7, u32::MAX] {
        let mut bad = list.clone();
        bad[20..24].copy_from_slice(&bytes.to_le_bytes());
        let read: Vec<_> = Records::new(&bad).collect();
        assert!(read.len() == 2 && read[0].is_ok(), "{read:?}");
        assert_eq!(read[1].unwrap_err().at, 16);
    }
    assert!(Records::new(&list[..20]).last().unwrap().is_err(), "a head that is cut off");
}

fn command(kind: u16, payload: &[u8]) -> Result<Command, BadCommand> {
    Command::read(&Record { kind, payload })
}

#[test]
fn commands_with_wrong_content_are_refused_one_by_one() {
    use BadCommand::*;
    let good = Sound { sound: 1, position: [1.0, 2.0, 3.0], volume: 0.5 };
    let sound = |s: Sound| command(command::kinds::SOUND, bytemuck::bytes_of(&s));
    assert_eq!(sound(good), Ok(Command::Sound(good)));
    assert_eq!(sound(Sound { volume: 1.5, ..good }), Err(WrongValue { name: "sound", field: "volume" }));
    assert_eq!(sound(Sound { volume: f32::NAN, ..good }), Err(WrongValue { name: "sound", field: "volume" }));
    assert_eq!(
        sound(Sound { position: [0.0, f32::INFINITY, 0.0], ..good }),
        Err(WrongValue { name: "sound", field: "position" })
    );
    let effect = Effect { effect: 1, position: [0.0; 3], scale: 0.0 };
    assert_eq!(
        command(command::kinds::EFFECT, bytemuck::bytes_of(&effect)),
        Err(WrongValue { name: "effect", field: "scale" })
    );
    let cast = Cast {
        except: RowId::NONE,
        except_table: 0,
        number: 7,
        start: [0.0; 3],
        way: [0.0, -1.0, 0.0],
        radius: 0.0,
        reserved: 0,
    };
    let ask = |c: Cast| command(command::kinds::CAST, bytemuck::bytes_of(&c));
    assert_eq!(ask(cast), Ok(Command::Cast(cast)));
    let bad = Cast { way: [f32::NAN; 3], ..cast };
    assert_eq!(ask(bad), Err(WrongValue { name: "cast", field: "way" }));
    assert_eq!(ask(Cast { radius: -1.0, ..cast }), Err(WrongValue { name: "cast", field: "radius" }));
    let near = Near { number: 0, most: u32::MAX, centre: [0.0; 3], radius: f32::INFINITY };
    assert_eq!(
        command(command::kinds::NEAR, bytemuck::bytes_of(&near)),
        Err(WrongValue { name: "near", field: "radius" })
    );
    assert_eq!(command(command::kinds::END, &[0; 4]), Err(WrongLength { name: "end", bytes: 4, expected: 8 }));
    assert_eq!(command(999, &[]), Err(Unknown(999)));
    assert_eq!(command(command::kinds::END, &vec![0; MAX_PAYLOAD + 1]), Err(TooLong(MAX_PAYLOAD + 1)));
}

#[test]
fn an_inbox_from_outside_holds_only_what_callers_may_send() {
    let mut inbox = Inbox::new();
    inbox.input(Input { player: 1, buttons: 2, axes: [f32::NAN, 1.0, 0.0, 0.0] });
    inbox.changes(1, 1, Kind::F32, &[RowId::new(0, 1)], &1.0f32.to_le_bytes());
    assert_eq!(Inbox::from_bytes(inbox.as_bytes().to_vec()), Ok(inbox.clone()));
    let first = Records::new(inbox.as_bytes()).next().unwrap().unwrap().read::<Input>().unwrap();
    assert_eq!(first.axes, [0.0, 1.0, 0.0, 0.0], "values that are not finite never reach a game");
    assert!(Inbox::from_bytes(inbox.as_bytes()[..20].to_vec()).is_err());
    let mut list = Vec::new();
    append(&mut list, inbox::kinds::STEP, &[&[0; 24]]);
    assert!(Inbox::from_bytes(list).is_err(), "only the engine says which tick it is");
}

#[test]
fn text_of_a_game_cannot_disturb_a_terminal() {
    let shown = plain(b"red \x1b[31m, bell \x07, \xff, ok\n", 100);
    assert_eq!(shown, "red \u{fffd}[31m, bell \u{fffd}, \u{fffd}, ok");
    assert_eq!(plain(b"one\nERROR: fake\n\n  two", 100), "one\n  ERROR: fake\n  \n  two");
    assert_eq!(plain("left \u{202e}right".as_bytes(), 100), "left \u{fffd}right");
    assert_eq!(plain(b"abcdef", 3), "abc…");
    assert_eq!(plain("ö".repeat(10).as_bytes(), 3), "ö\u{fffd}…");
    let once = plain(b"a\n\x1bb\n\n    c\td\r\ne", 100);
    assert_eq!(plain(once.as_bytes(), 100), once);
}
