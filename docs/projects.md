# Projects, scenes, edits and runtime levels, version 0

The authoritative editable file is project.json, UTF-8 with LF, two-space indentation, no absolute paths. Editors write a sorted numeric map of records and a next id. Every id is a nonzero 64-bit integer written as a quoted decimal so JavaScript never rounds it. Scenes and prefab templates own object hierarchies. Instances store a reference and overrides indexed by template object. Parent and gameplay links stay in the same hierarchy. Positions use metres, local rotations XYZ degrees, scales positive factors. A scene may name a local Wasm module and a one-line start argument of up to 4096 bytes. Otherwise the supplied explorer receives the spawn point as comma-separated metres. Gameplay properties and links remain editable metadata. See the [declarations](../crates/project-format/src/lib.rs) for field names, defaults and variants.

An operation is a JSON object with an op name and checked fields. A versioned batch applies the listed edits in order, validates the resulting graph and publishes one change. Unknown operations, incompatible versions, dangling ids, duplicate ids, cycles, invalid transforms and malformed fields fail with no change. Inspect schemas through the creator command line. Editable files and their local history are separate from compiled output and from eventual game packages.

Runtime levels carry a versioned binary prefix, a flat list of world placements and static colliders, cameras, lighting and referenced cooked assets. The game receives only engine data, never project paths. Generated caches can be rebuilt from source. No package extension is assigned.

## Text contract

The project record has these fields in order. Decimals are the shortest round-tripping JSON representations of their Rust scalar types. Colours are sRGB `#rrggbb` and intensities are linear RGB triples. The limit is 256 MiB or 250,000 records. Hierarchy depth is at most 128.

| Field | Meaning |
|---|---|
| 1 version | Integer 0. Refuse any other version |
| 2 name | 1–128 printable UTF-8 bytes |
| 3 next | Decimal string, strictly larger than all allocated ids |
| 4 records | Map from id to a record with a `kind` tag. Numeric sort, no duplicates |

A minimal file is `{"version":0,"name":"Bay","next":"2","records":{"1":{"kind":"scene","name":"Pier"}}}`. Saving fills default fields and normalises whitespace. In the following example the second edit adds a camera. The two records get ids 2 and 3.

    {"version":0,"label":"Add a quay","edits":[
      {"op":"create","scene":"1","name":"Deck","transform":{"position":[0,-0.5,0],"scale":[12,1,16]},"parts":{"visual":{"colour":"#d89558"},"body":{}}},
      {"op":"create","scene":"1","name":"Lens","transform":{"position":[6,5,10]},"parts":{"camera":{"target":[0,0,0],"fov":55}}}
    ]}

- Scene fields include environment, spawn, optional module and argument. Prefabs use the same object structure as scenes. Each object has one owner (`scene`), an optional parent, a local transform, components and properties. A missing parent means the owner root. Properties can hold text, numbers, booleans, triples or `{"link":"2"}`. A property link must target another object in that hierarchy.
- World scale is componentwise parent scale times local scale. Rotate the scaled local translation by the parent orientation and add its position. Compose quaternions parent first. This convention has no shear. A camera targets a world point. The body is a static form with local offset and size factors, friction and bounce in [0,1]. Planes need a separate solid form.
- A prefab instance is an object with a `prefab` reference. Overrides by source object can replace supplied transform fields, appearance, solid or lamp, or hide a subtree. Templates cannot contain other instances or cameras in v0. A copy remaps links inside the copied subtree. Deleting a referenced record requires deleting or replacing its links in the transaction.
- Materials are shared records. An asset records its relative source, BLAKE3 hashes of source dependencies, import metadata and the hash of its compiled data. No absolute paths, traversal, Windows devices or links. Cache and undo files are disposable. A new clone can regenerate them with `kit DIR refresh`.
- The batch has version, label, edits, optional preview flag and optional expected source hash. The [Edit enum](../crates/project-format/src/lib.rs) determines the operation names and payloads. Both CLI and MCP expose those exact schemas with `describe`. The inverse stores before and after records keyed by id and both allocator states. Undo preserves every original id. Stale source hashes reject the save.

## Cooked levels

`.level` is a local cache, never a distribution format. The header bytes are `4c 45 56 45 4c 00 00 00`. The remaining bytes use Postcard 1.2 in the declaration order of [level-format](../crates/level-format/src/lib.rs). There are no native layout casts. Integers and list counts use unsigned varints, floats are little-endian f32. Read exactly one level and reject extra bytes.

Fields 1–7 are sun direction, sunlight, zenith, horizon, ground light, fog and exposure. Fields 8–13 are camera, lamp, material, draw, collider and asset vectors. A draw retains the source and instance numbers and a flattened pose (position, xyzw quaternion, scale). A zero mesh or material selects the built-in form or default surface. Asset bytes are checked by the engine's versioned asset cache reader. Maximum 256 MiB, a million expanded placements, 4,096 assets, 4,096 cameras and 65,536 lamps. The empty-level layout is tested byte for byte. Future breaking changes need a new version.
