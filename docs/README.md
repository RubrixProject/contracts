# Contracts

| Contract | Between | State | Version | Page |
|---|---|---|---|---|
| Game interface | game module (`sdk`) and `engine` | works, may change at any time | 0.4 | [game-interface.md](game-interface.md) |
| Network protocol | game client and server, both in `engine` | experimental | 0 | [network.md](network.md) |
| Project, scene and operations | `studio`, command line, AI tools, `engine` | experimental | 0 | [projects.md](projects.md) |
| Package and invitation | `studio`, `launcher`, `engine` | experimental | 0 | [packages.md](packages.md) |
| Hub ticket | `hub`, `launcher`, `engine` | ideas | after Phase 8 | [later-contracts.md](later-contracts.md#join-link-and-ticket) |
| Hub API | `hub`, `launcher`, command line, other sites | ideas | after Phase 8 | [later-contracts.md](later-contracts.md#hub-api) |

**Not contracts:** messages between launcher and game process, the machine-code cache, physics and renderer interfaces. They stay inside one repository and may change in any release.

Version 0 means: may break at any time. Promises begin with version 1 (`workspace/handbook/decisions/0019-compatibility-promises.md`).
