# Status of contracts

Update this file in the same commit as the work it describes. Keep it to one page.

## Works today

- **Game interface 0.4:** specification in [docs/game-interface.md](docs/game-interface.md), Rust types and checks in `crates/game-interface`. A test compares every layout with `layouts/0.4.txt`. New in 0.3: roles for bodies, characters, cameras and words, questions to physics with answers in the next tick, touches, a fixed meaning for buttons and axes, ticks per second in the description, and engine sounds and effects.
- [Network version 0](docs/network.md) and its checked records, including signed coordinates covering the 16 km physics limit. Interface 0.4 adds prediction, owner, priority and range marks, request declarations and messages.

- [Editable projects and cooked levels v0](docs/projects.md). Stable 64-bit references, typed operations and bounded, versioned scene data. Layout, damaged input and duplicate id tests.

- [Playable games and direct invitations v0](docs/packages.md). Bounded Ed25519 manifests and BLAKE3 names, with file and folder fixtures. Game, level and QUIC contracts are unchanged.

## In progress

The first Windows developer preview includes pinned standalone builds and CI. Only build setup, licences and documentation changed. The wire and package formats are unchanged. Run `python prepare.py --check` from a fresh clone.

The owner accepted package parsing and signature checks on 24 December 2026. Layout and damaged input tests exercise both forms.

## Next

Keep compatibility fixtures in step with the versioned contracts.

## Known problems

None.

Standalone builds preserve development line tables for game diagnostics and apply the same dependency profile to nested Cargo runs. The standalone formatter checks all local workspace members without following other repositories’ test dependencies.
