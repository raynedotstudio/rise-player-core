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

The Windows app names the exact commit of the core it is built with. Once a change is pushed here, build that app and commit `rise-player-core.commit`, which the build changes.

When a change breaks the C interface, raise `RISE_ABI_VERSION` here and `ExpectedAbiVersion` in the Windows app. That includes a call or an answer that an app made for the core before it could not use: installed apps download newer cores by themselves, and go by this number alone.

## Releasing

Installed apps offer the newest release of this repository, under **Settings > Components**. To make one, raise `version` in `Cargo.toml` and push it to `main`. GitHub then builds, signs and publishes it, in `.github/workflows/release.yml`.

This needs two things, once:

1. The secret `RISE_RELEASE_KEY` in the settings of this repository: the private key that extensions are signed with, as base64 of PKCS #8. Without it nothing is released.
2. A public repository. Apps have no way to sign in to a private one.

## Licence

The core is under the [GNU General Public License, version 3](LICENSE). Parts that came from elsewhere keep their own licences, which are in the `THIRD-PARTY.md` files and beside the sound font in `assets`.
