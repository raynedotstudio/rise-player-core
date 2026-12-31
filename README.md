# Rise Player core

The part of Rise Player that every platform shares, in Rust: the library, playback, streaming services, lyrics, devices and visualisers. It has no user interface. Each app draws its own and talks to the core through a C interface.

The apps:
- [Rise Player for Windows](https://github.com/raynedotstudio/rise-player-windows)

## What is in here

- `rise-core`: the logic itself, with nothing that belongs to one system.
- `rise-ffi`: what an app loads, built as `rise_core.dll`, `librise_core.so` or `librise_core.dylib`. Its C header is `rise-ffi/include/rise_core.h`, and the setting names for C# are in `rise-ffi/bindings`. Both are generated.
- `rise-extension`: for writing extensions in Rust or C.
- The rest is described at the top of [Cargo.toml](Cargo.toml).

## Building

Install [Rust](https://rustup.rs), then:

```
cargo build --release -p rise-ffi
cargo test --workspace
```

To work on the Windows app as well, clone it beside this folder. It builds the core by itself. Some tests use the libraries that app ships, and are skipped without it:

```
Rise Media
├── rise-player-core
└── rise-player-windows
```

After adding or renaming a setting, run `cargo test -p rise-ffi` with the environment variable `RISE_UPDATE_NAMES` set to `1`, which writes the C# names again.

## Changing the core

The Windows app names the exact commit of the core it is built with. Once a change is pushed here, run `Update-Core.ps1` in that repository and commit the file it changes.

When a change breaks the C interface, raise `RISE_ABI_VERSION` here and `ExpectedAbiVersion` in the Windows app.

## Licence

The core is under the [GNU General Public License, version 3](LICENSE). Parts that came from elsewhere keep their own licences, which are in the `THIRD-PARTY.md` files and beside the sound font in `assets`.
