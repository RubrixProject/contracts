<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/mark-dark.svg">
  <img src="docs/mark.svg" alt="Rubrix contracts" height="66">
</picture>

# Rubrix contracts

[![Verify](https://github.com/RubrixProject/contracts/actions/workflows/verify.yml/badge.svg)](https://github.com/RubrixProject/contracts/actions/workflows/verify.yml)

[Rubrix](https://github.com/RubrixProject/rubrix) · [Engine](https://github.com/RubrixProject/engine) · [Studio](https://github.com/RubrixProject/studio) · [Launcher](https://github.com/RubrixProject/launcher) · [SDK](https://github.com/RubrixProject/sdk) · [Contracts](https://github.com/RubrixProject/contracts) · [Games](https://github.com/RubrixProject/games)

These Rust types, specifications and test fixtures define what Rubrix components can exchange. Start here to change a file format, write a reader, or understand the Wasm boundary. Contracts have no dependency on another Rubrix repository.

| Interface | Current reader and writer |
|---|---|
| [Game ABI 0.4](docs/game-interface.md) | SDK and runtime |
| [Packages v0](docs/packages.md) | Studio export, Launcher install and independent hosts |
| [Projects and levels v0](docs/projects.md) | Studio, CLI, renderer and runtime |
| [Network v0](docs/network.md) | Authority and clients |

Version zero can break. Update the specification, types and positive and damaged fixtures together. Follow the [change procedure](docs/changing-a-contract.md). A library has no standalone executable. Run the package reader fixtures with `cargo test --locked -p package-format`.

## Build and test independently

From an empty directory with Git, Python 3.11+, [rustup](https://rustup.rs) and a C++ toolchain, run the commands below. On Windows use the Visual Studio C++ build tools and Windows SDK.

    git clone https://github.com/RubrixProject/contracts.git
    cd contracts
    python prepare.py --check

The helper fetches pinned source dependencies beside the clone and installs the pinned Rust 1.100.0 toolchain with the Wasm target. It refuses to overwrite an existing checkout. For subsequent changes run `cargo build --locked --workspace` and `cargo test --locked --workspace`. Follow the [integrated guide](https://github.com/RubrixProject/rubrix/blob/main/handbook/engineering/develop.md).

Windows 11 x64 is the tested system. Game interface 0.4 and v0 formats may change. [Status and limitations](STATUS.md) · [Contributing](https://github.com/RubrixProject/.github/blob/main/CONTRIBUTING.md) · [Private security reports](https://github.com/RubrixProject/.github/blob/main/SECURITY.md) · [Licensing including MIT OR Apache-2.0](LICENSING.md)
