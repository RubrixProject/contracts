# Later contracts

Notes to start from, not specifications. Each becomes a page of its own in the phase that builds it.

## Network protocol

See [network version 0](network.md).

## Projects, scenes and operations

The [version 0 contracts](projects.md) now cover projects, scenes, template instances, operations and cooked levels.
- A tree with parents. Prefab instances store a reference and changed fields.
- Every edit is a named operation with checked arguments and an exact inverse.
- Every file has a version. Upgrades go one version at a time.
- Finished ("cooked") scenes are a separate, fast format for the engine, not for people.

## Package

See [playable packages v0](packages.md) for .rbix, website links and independent invitations.

- A set of files named by their BLAKE3 hash, and one signed manifest: game id, version, needed interface version, module, assets, table descriptions, start scene.
- Usable as a folder on a web server, as an upload with only the missing files, and as one single file.
- The module can be fetched first.
- Portable code only. No machine code, no scripts to install anything.
- Limits for number, size and names of files, checked before anything is opened.

## Join link and ticket

- A link names hub or server address, game, version, and optionally a ticket.
- The ticket is short-lived, valid for one player and one room, and signed by the hub.
- A server without a hub accepts players without one, if its owner wants that.
- The link never contains a login.

## Hub API

- Versioned HTTP with JSON. The same for our website, the launcher, the command line and other sites.
- Catalogue, versions, uploads of missing files, tickets, servers, profile, export.
- Types are defined here in Rust and generated for TypeScript.
- A public test set shows whether an independent hub fits.
