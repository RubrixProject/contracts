//! The interface between a game module and the engine that runs it.
//!
//! The specification is `docs/game-interface.md` in this repository. This crate holds the same
//! thing as Rust types, together with the checks that both sides need:
//!
//! - [`description`]: what tables a game has, readable without running it
//! - [`live`]: where the tables are after a tick
//! - [`records`]: the framing shared by everything that is a list
//! - [`inbox`]: what the engine tells the game before a tick
//! - [`command`]: what the game asks the engine to do
//!
//! Nothing here runs a game. All numbers are little-endian, all addresses are 32-bit offsets
//! into the memory of the game.
#![no_std]
extern crate alloc;

#[cfg(target_endian = "big")]
compile_error!("the game interface is little-endian, and so are all systems we support");

pub mod command;
pub mod description;
pub mod inbox;
pub mod live;
pub mod records;
mod row_id;
mod text;

pub use row_id::RowId;
pub use text::plain;

/// Version of the interface. See "Version" in the specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
}

/// The version this crate describes. Raise it with every change that old modules would misread.
/// A test compares all layouts with the ones stored for this version.
pub const VERSION: Version = Version { major: 0, minor: 4 };

impl Version {
    /// Whether an engine with `self` can run a game made for `game`.
    ///
    /// Before 1.0 nothing is promised, so only the same version fits. From 1.0 on, a newer engine
    /// runs older games of the same major version.
    pub const fn runs(self, game: Version) -> bool {
        self.major == game.major && if self.major == 0 { self.minor == game.minor } else { self.minor >= game.minor }
    }
}

impl core::fmt::Display for Version {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// Custom section of the module that holds the [`description`].
pub const SECTION: &str = "game-interface";

/// Names of what a game exports.
pub mod exports {
    /// The one linear memory of the game.
    pub const MEMORY: &str = "memory";
    /// `reserve(bytes: u32) -> address: u32`: room for the next inbox, aligned to 8.
    pub const RESERVE: &str = "reserve";
    /// `start(bytes: u32) -> address: u32`: begins a new game. Returns an [`Outbox`](crate::live::Outbox).
    pub const START: &str = "start";
    /// `tick(bytes: u32) -> address: u32`: one step. Returns an [`Outbox`](crate::live::Outbox).
    pub const TICK: &str = "tick";
    /// `migrate(bytes: u32) -> address: u32`: instead of `start`, continues from the tables of another
    /// version of the game. Optional: without it, a game cannot be reloaded with changed code.
    pub const MIGRATE: &str = "migrate";
}

/// Names of what a game may import. Anything else is refused.
pub mod imports {
    pub const MODULE: &str = "engine";
    /// `log(level: u32, address: u32, bytes: u32)`: one line of text for the author.
    pub const LOG: &str = "log";
    /// `panic(address: u32, bytes: u32)`: says why the game is about to trap. The game traps after it.
    pub const PANIC: &str = "panic";
}

/// Models that every engine has, for columns with the role `Look`, and their solid forms for the role `Solid`.
///
/// Simple shapes for the first minutes of a game. Those without a size of their own fit exactly
/// into a cube of one metre around their origin.
pub mod looks {
    pub const BLOCK: u64 = 1;
    /// A block cut in half from edge to edge: a ramp that rises towards the front.
    pub const WEDGE: u64 = 2;
    pub const BALL: u64 = 3;
    /// Stands upright, like the next two.
    pub const CYLINDER: u64 = 4;
    /// Two metres tall.
    pub const CAPSULE: u64 = 5;
    pub const CONE: u64 = 6;
    /// Flat, seen from above.
    pub const PLANE: u64 = 7;
    /// A person, 1.8 metres tall. The origin is between the feet.
    pub const FIGURE: u64 = 8;

    /// All of them with their names.
    pub const ALL: [(u64, &str); 8] = [
        (BLOCK, "block"),
        (WEDGE, "wedge"),
        (BALL, "ball"),
        (CYLINDER, "cylinder"),
        (CAPSULE, "capsule"),
        (CONE, "cone"),
        (PLANE, "plane"),
        (FIGURE, "figure"),
    ];
    /// Smaller numbers belong to the engine, this and larger ones to the game. For all assets.
    pub const FIRST_OWN: u64 = 1 << 16;
}

/// What a column with the role `Body` can say. See "Bodies" in the specification.
pub mod bodies {
    /// The row has no body.
    pub const NONE: u8 = 0;
    /// Stays where it is, and stops everything else.
    pub const RESTS: u8 = 1;
    /// Goes where the game puts it, and takes along or pushes away what is in its way.
    pub const MOVED: u8 = 2;
    /// Falls, rolls and collides.
    pub const FREE: u8 = 3;
    /// Stands upright and walks where the game wants.
    pub const CHARACTER: u8 = 4;
    /// Notices what is inside, and stops nothing.
    pub const ZONE: u8 = 5;
}

/// What counts for a row whose table lacks a column with the role of the same name.
pub mod usual {
    pub const FRICTION: f32 = 0.6;
    pub const EYE: [f32; 3] = [0.0, 1.5, 0.0];
    pub const DISTANCE: f32 = 5.0;
    pub const SIZE: f32 = 0.04;
}

/// Bits of [`Input::buttons`](inbox::Input). An engine decides which keys they are.
pub mod buttons {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 1 << 1;
    /// Opens a door, takes a thing, talks to somebody.
    pub const USE: u32 = 1 << 2;
    /// What a player does most. The left button of a mouse.
    pub const FIRST: u32 = 1 << 3;
    pub const SECOND: u32 = 1 << 4;
    /// These four have no meaning of their own.
    pub const ONE: u32 = 1 << 5;
    pub const TWO: u32 = 1 << 6;
    pub const THREE: u32 = 1 << 7;
    pub const FOUR: u32 = 1 << 8;

    /// All of them with their names.
    pub const ALL: [(u32, &str); 9] = [
        (JUMP, "jump"),
        (RUN, "run"),
        (USE, "use"),
        (FIRST, "first"),
        (SECOND, "second"),
        (ONE, "one"),
        (TWO, "two"),
        (THREE, "three"),
        (FOUR, "four"),
    ];
}

/// Sounds that every engine has, for [`Sound`](command::Sound).
pub mod sounds {
    pub const TAP: u64 = 1;
    pub const THUD: u64 = 2;
    pub const JUMP: u64 = 3;
    pub const LAND: u64 = 4;
    pub const COIN: u64 = 5;
    pub const THROW: u64 = 6;
    pub const CRASH: u64 = 7;
    pub const WIN: u64 = 8;

    /// All of them with their names.
    pub const ALL: [(u64, &str); 8] = [
        (TAP, "tap"),
        (THUD, "thud"),
        (JUMP, "jump"),
        (LAND, "land"),
        (COIN, "coin"),
        (THROW, "throw"),
        (CRASH, "crash"),
        (WIN, "win"),
    ];
}

/// Effects that every engine has, for [`Effect`](command::Effect).
pub mod effects {
    pub const SPARKS: u64 = 1;
    pub const DUST: u64 = 2;
    pub const SMOKE: u64 = 3;
    pub const GLITTER: u64 = 4;

    /// All of them with their names.
    pub const ALL: [(u64, &str); 4] = [(SPARKS, "sparks"), (DUST, "dust"), (SMOKE, "smoke"), (GLITTER, "glitter")];
}

/// Importance of a log line, the first parameter of `log`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Level {
    Error = 1,
    Warning = 2,
    Info = 3,
    Debug = 4,
}

impl Level {
    /// Unknown numbers count as debug output, because a log line is never worth an error.
    pub const fn from_number(n: u32) -> Level {
        match n {
            1 => Level::Error,
            2 => Level::Warning,
            3 => Level::Info,
            _ => Level::Debug,
        }
    }
}
