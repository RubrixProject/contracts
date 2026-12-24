# Game interface

Between a game's WebAssembly module and the engine. **Version 0.4.** Reasons: D-0002, D-0004, D-0008, D-0011, D-0027, D-0029. Rust types and checks: `contracts/crates/game-interface/src/lib.rs`. Exact bytes of every record, with an example: [layouts/0.4.txt](../crates/game-interface/layouts/0.4.txt), which a test compares with the code.

The game owns its world and keeps it in its own memory. The engine writes an inbox, calls the game once, then reads tables and commands. Nothing is used by both sides at the same time, and nobody calls back.

**Everywhere:** numbers are little-endian. Addresses are 32-bit offsets into the game's memory. Records have a fixed layout without gaps. Fields called `reserved` are zero.

## Version

Two numbers at the start of the description. Before 1.0 nothing is promised, and an engine runs only games with exactly its version. From 1.0 on, an engine runs games with the same first number and an equal or lower second one. The first four bytes of the description keep their meaning forever, so every engine can name the version of every game.

## Module

A core WebAssembly module with one 32-bit memory. Allowed: the standard of WebAssembly 2.0 with 128-bit SIMD. Not allowed: threads, relaxed SIMD, more than one memory, 64-bit memory, and everything newer.

| Export | Type | Meaning |
|---|---|---|
| `memory` | memory | All state of the game |
| `reserve` | (bytes) → address | Room for the next inbox, aligned to 8. Called before each of the others |
| `start` | (bytes) → address of the outbox | Begins a new game |
| `tick` | (bytes) → address of the outbox | One step |
| `migrate` | (bytes) → address of the outbox | Optional. Instead of `start`: continue from the tables of another version |

All parameters and results are `i32`. `bytes` is the length of the inbox.

| Import from `engine` | Type | Meaning |
|---|---|---|
| `log` | (level, address, bytes) | One line of UTF-8 for the author. Levels: 1 error, 2 warning, 3 info, 4 debug |
| `panic` | (address, bytes) | Says why the game gives up. The call does not return |

Any other import is refused.

**State between calls lives in memory only.** The engine saves a game by copying its memory, and continues it by writing the copy into a new instance. A global or a function table that has another value after a call than after loading is lost. Compiled Rust, C and similar languages follow this by themselves.

## Description

Custom section `game-interface`, readable without running the game. A header with the number of ticks per second (60, 30 or 20), then all tables, then all columns, then all names as UTF-8 without separators.

- **Table:** permanent number, marks (1 `replicated`, 2 `saved`, 4 owner only, 8 high priority, 16 short range (32 m instead of 128)), its columns, its name.
- **Column:** permanent number, kind, size of a value, role, name, and for row ids the number of the table they belong to (0 if it can be any). The role says what the engine uses the column for, see the next three chapters. Most columns have none.
- Permanent numbers are not zero and unique (tables in the game, columns in their table). The engine recognises tables and fields by them, never by name or order. How a language assigns them is its own business: the Rust SDK makes them from names.
- Limits: 256 tables, 1 to 64 columns each, names of 1 to 64 bytes without control characters, values up to 256 bytes.

| Kind | Content | Checked by the engine after each call |
|---|---|---|
| 1 `Bool` | 1 byte | 0 or 1 |
| 2 to 9 | `U8 I8 U16 I16 U32 I32 U64 I64` | |
| 10, 11 | `F32 F64` | Not checked. Infinite and NaN are allowed |
| 12, 13, 14 | `Vec2 Vec3 Quat` of `f32` | Every number is finite |
| 15 `Row` | Row id of any table | Not checked. May name a row that is gone |
| 16 `Asset` | 64-bit number, 0 = none | Not checked here |
| 17 `Bytes` | Fixed number of bytes | |
| 18 `Text` | Fixed number of bytes | UTF-8, then zeros |

Lists of variable length do not exist. Use another table.

## Rows that can be seen

A game does not send anything to be drawn. It marks columns with a role, and the engine shows the rows. **A row is shown if its table has a position and a look, and its look is not 0.**

| Role | Kind | Meaning | Without the column |
|---|---|---|---|
| 1 `Position` | `Vec3` | Metres. x points to the right, y up, z to the viewer | The table is not shown |
| 2 `Rotation` | `Quat` | From the look as it was made. Its front points to -z | Not turned |
| | `F32` | The same as a turn around y by this angle: radians, counter-clockwise seen from above | |
| 3 `Scale` | `F32` or `Vec3` | 1 is the size the look was made in | 1 |
| 4 `Look` | `Asset` | The model | The table is not shown |
| 5 `Colour` | `U32` | 0x00RRGGBB in sRGB. The colours of the look are multiplied with it. The engine ignores the highest byte | White |
| 6 `Jump` | `U8 U16 U32 U64` | Any number. If it differs from the one after the last tick, the row did not move to its new place, it is simply there | The row always moves |

- A table has each role at most once. A look needs a position in the same table. A role does not change what is stored, so it may change with a reload.
- **Between two ticks** the engine shows places between the last two: of position, rotation and scale. New rows and those with another `Jump` start at their new place. A row is recognised by its id, never by its place in the table.
- **Looks below 65,536 belong to the engine.** Every engine has 1 block, 2 wedge, 3 ball, 4 cylinder, 5 capsule, 6 cone, 7 plane, 8 figure. They fit into a cube of 1 m around their origin, except the capsule (2 m tall) and the figure (a person of 1.8 m who stands on the origin). Larger numbers belong to the game, and so do those of its sounds and effects.
- An engine may limit how many rows it shows, and how large and how small they can be.

## Bodies

Bodies are rows, too. A game never creates or removes one by command. So a saved game contains everything, and after a crash or a reload the engine makes the bodies again from the rows. **A row has a body if its table has a position and a body, and its body is not 0.**

| Role | Kind | Meaning | Without the column |
|---|---|---|---|
| 7 `Body` | `U8` | 0 none. 1 rests: it stays where it is and stops everything else. 2 is moved by the game, and takes along or pushes away what is in its way. 3 is free: it falls, rolls and collides. 4 is a character: it stands upright and walks where the game wants. 5 is a zone: it notices what is inside and stops nothing | No bodies |
| 8 `Solid` | `Asset` | The solid form, with the same numbers as looks | The form of the look, or a block |
| 9 `Velocity` | `Vec3` | Metres per second. Of free bodies and characters | Nobody can see or change it, and a reload loses it |
| 10 `Spin` | `Vec3` | Turning around the direction of this vector, in radians per second. Of free bodies | Same |
| 11 `Mass` | `F32` | Kilograms. Of free bodies and characters. 0 leaves it to the engine | From the size: 500 kg for a cubic metre. 80 kg for a character |
| 12 `Friction` | `F32` | 0 is ice, 1 is rubber | 0.6 |
| 13 `Bounce` | `F32` | 0 stops at a wall, 1 comes back as fast as it came | 0 |
| 14 `Walk` | `Vec3` | Of characters: where the game wants them to go, and how fast. Only x and z count | They stand |
| 15 `Ground` | `Bool` | Of characters: do they stand on something? Written by the engine | |
| 16 `Touch` | `Bool` | Does the game want to know what the row touches? | No |

- Place, turn and scale of the row are those of its body. Physics makes 60 steps per second, whatever the ticks of the game are.
- **Both sides write.** The engine sends new places, turns, speeds and `Ground` with `Changes`. If the game writes another value than the engine did, the engine takes it: another place puts the body there, another speed gives it that speed. So a character jumps when the game sets the y of its `Velocity`.
- Rows with a body 2 move to a new place within the time of one tick and push others on their way. If their `Jump` changes, they are simply there.
- A body turns only as far as its row can say it: in all directions with a `Quat`, around the vertical axis with an angle, and not at all without a rotation.
- What the engine shows around a game, its scenery, can be solid as well. It belongs to no row.
- An engine has limits for the number of bodies, for their size, their speed and their distance from the middle. What is beyond them has no body, and the author is told.

## Cameras and words

Both are rows of any table with these roles. A row belongs to one player if its table has a `Player`, otherwise to everybody.

| Role | Kind | Meaning | Without the column |
|---|---|---|---|
| 17 `Follow` | `Row` | The row that the camera looks at. The column has to name its table, which has a position | No camera |
| 18 `Eye` | `Vec3` | The camera looks at this point, seen from the place of that row | 0, 1.5, 0 |
| 19 `Distance` | `F32` | How far behind that point the camera is. 0 looks through the eyes of that row, which is not shown then | 5 |
| 20 `Player` | `U32` | Number of the player | Everybody |
| 21 `Words` | `Text` | One line on the screen. Empty shows nothing | No words |
| 22 `Screen` | `Vec2` | Where on the screen: 0, 0 is the upper left corner and 1, 1 the lower right one. The same part of the line lies there, so 0.5 puts its middle into the middle | Needed for words |
| 23 `Size` | `F32` | How high the line is, in parts of the height of the screen | 0.04 |

- The direction of a camera is the one in the `Input` of its player. The engine turns it in every picture, not only in every tick, and moves it closer if something solid is in between. If a player has several cameras, the first row counts.
- `Colour` colours words, too.

## Row ids

64 bits: the lower half is a slot, the upper half a generation. A slot is used again after its row was removed. The generation is a counter of the table that grows with every new row and starts at 1. So an old id never means a new row, and 0 means no row.

## Outbox

`start`, `tick` and `migrate` return the address of an `Outbox`: address and number of `LiveTable` entries, address and length of the commands. Every table has one entry, in the order of the description, with its row count, highest generation so far, the address of the row ids, and the address of its `LiveColumn` entries. Those give the address of the first value and the distance between two values.

- Row `n` is the `n`th id and the `n`th value of every column. Rows may move between calls.
- The distance equals the size for separate columns. It is larger if a game keeps whole rows together.
- Without rows, addresses mean nothing.
- **All addresses are read again after every call.**

## Lists of records

Inbox and commands are lists. Each record is a head (kind, reserved, payload length), the payload, and zeros up to the next multiple of 8. A reader skips kinds it does not know. If a length points outside the list, the whole list is broken.

### Inbox

A game learns about the outside only from here, so the same inboxes always give the same game.

| Kind | Payload |
|---|---|
| 1 `Step` | Always first. Tick number, seed for all randomness of this call, length of a tick in seconds |
| 2 argument | UTF-8 text from whoever started the game, up to 4096 bytes. Only for `start` |
| 3 `Input` | One player: number, buttons, four finite axes, see "Input". A player without a record is not in the game |
| 4 `Changes` | Values that the engine changed in one column, such as positions of moved bodies: row ids, then values. Applied before the game's own code runs. Rows that are gone are skipped |
| 5 `OldTable` | Only for `migrate`: one table of the old version with its columns, row ids and values |
| 6 `Hit` | Answer to a `Cast`: the row that was hit and its table, distance, point, direction of the surface. Table 0 is something without a row |
| 7 `Found` | Answer to a `Near`: rows and their tables, the nearest first |
| 8 `Touch` | A row that asked for it began or stopped touching something: both rows and tables, point, direction, speed |
| 9 message | On the authority, a checked request. During prediction, an event from the authority |
| 10 prediction | Local player number as u32, before Input. Ignore on the authority |

`start` gets tick 0, the first `tick` gets 1. `migrate` gets the last tick the old version completed.

Answers and touches describe the same moment as the values in `Changes`.

### Multiplayer

Only tables marked replicated may be sent. Owner-only requires a Player column and a matching player. The first character of that player can be predicted. Other nearby rows, including those without a position, are read-only views. See [network version 0](network.md).

For prediction, a client can use migrate to install the replicated tables, with a prediction record and the previous input for button edges. It then calls tick for local inputs. Only the local character is displayed from this calculation. A speculative replay must not send requests twice. Game authors may supply a smaller prediction routine.

Messages are 40 bytes. In order, player u32, nonzero type u16, length u16 (0 to 32), then 32 bytes of data, unused bytes zero. For example player 1, type 2, one byte 7 is `01 00 00 00 02 00 01 00 07` and 31 zero bytes. The authority supplies the sender. A request declaration applies to the next tick, with exact size and a per-player rate over a second. Excess and undeclared messages are refused. Games still check permission and meaning.

### Input

A game never sees keys. It sees actions, and the engine decides which keys, mouse buttons or gamepad buttons they are.

| Bit | Button | Usual key |
|---|---|---|
| 0 | Jump | Space |
| 1 | Run | Shift |
| 2 | Use: open, take, talk | E |
| 3, 4 | First and second: what a player does most | Left and right mouse button |
| 5 to 8 | One to four, without a meaning of their own | 1 to 4 |

Axes 0 and 1 are where the player wants to go, seen from where they look: to the right and forward, together never longer than 1. Axis 2 is where they look: the angle around y, as in a `Rotation`. Axis 3 is the angle up from the horizon. A button that was pressed only between two ticks counts as pressed in the next one.

### Commands

| Kind | Payload | Refused if |
|---|---|---|
| 1 `Sound` | Asset, position, volume | Position not finite, volume outside 0 to 1 |
| 2 `Effect` | Asset, position, scale | Position not finite, scale not positive |
| 3 `End` | Code, 0 is the normal end | |
| 4 `Cast` | A number, start, direction with length, radius, one row that is not in the way. Radius 0 is a ray, otherwise a ball that moves | Not finite, radius negative |
| 5 `Near` | A number, centre, radius, how many rows at most | Not finite, radius not positive |
| 6 accept | Three u16 numbers for type, length and requests per second, then a reserved u16 | Type zero, size above 32, rate outside 1 to 60 |
| 7 request | Message from a client tick | Invalid message |
| 8 event | Message to one player or 0 for everyone | Invalid message |

`Cast` and `Near` are questions. **Their answers are in the inbox of the next tick,** with the number that the game gave them. An engine may answer only a limited number per tick, and tells the author about the others.

`Sound` and `Effect` take assets, too. Every engine has the sounds 1 tap, 2 thud, 3 jump, 4 land, 5 coin, 6 throw, 7 crash, 8 win, and the effects 1 sparks, 2 dust, 3 smoke, 4 glitter. Unknown numbers do nothing, and the author is told.

After `End` the engine does not call the game again. Limits: 4096 bytes for one command, 4 MB for the list.

## When something is wrong

| What | Result |
|---|---|
| Module or description breaks a rule | The module is refused |
| A trap, a panic, a call that takes too long, too much memory | Commands of this call are dropped. The game continues from its last checkpoint |
| Wrong address, distance, count or value in the outbox or a table | Same |
| Two columns share bytes | Same. Fields that take turns in one row are fine |
| The list of commands is broken | Same |
| One command is unknown or has a wrong value | Only this command is refused, and the author is told. The others count |
| A body has an unknown form, a negative mass, or anything else beyond the limits | Only this row has no body, and the author is told |
| A row has an unknown look, a rotation without direction, or a scale that is not positive, not finite or beyond the limits | Only this row is not shown, and the author is told. For the game nothing changes |

Why one bad command does not end a tick: a game may be newer than the engine and use a command it does not know.

## Reload with changed code

The engine reads the old tables itself, from the last checkpoint and the old description. It offers them to `migrate` of the new version, which takes over rows with their ids. Per field, matched by number:

| Change | Result |
|---|---|
| Moved to another place, renamed with the same number | Values kept |
| New field | The default the game chooses |
| Removed field | Gone, but `migrate` can still read it |
| Another type that holds every value of the old one, such as `u32` → `u64`, `i16` → `f32`, `f32` → `f64`, longer text | Converted by the engine |
| Any other type | Default, and `migrate` can still read the old values |
| State outside tables | Starts fresh |

The decision depends on the types only, never on the values that happen to be there.

## Left for later versions

Joints, worker instances with copied inputs, exact snapshots every tick (a copy of the memory is enough), looks, solid forms and sounds that belong to the game, pictures and buttons on the screen. Nothing here prevents them.
