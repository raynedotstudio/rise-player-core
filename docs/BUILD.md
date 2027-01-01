# Building Rise Player Core

Rise Player Core finds and plays your media, and is shared by the [Windows](https://github.com/raynedotstudio/rise-player-windows) and [Mac](https://github.com/raynedotstudio/rise-player-swift) apps. Both of them build it for you, so the easiest way to work on it is with one of the apps.

## What you need

- [Rust](https://rustup.rs)
- On Windows, Visual Studio with the **Desktop development with C++** workload
- On a Mac, Xcode

## Getting the code

Clone this repository, and the app you'd like to try it with, into the same folder:

```
git clone https://github.com/raynedotstudio/rise-player-core.git
git clone https://github.com/raynedotstudio/rise-player-windows.git
git clone https://github.com/raynedotstudio/rise-player-swift.git
```

## Building

### With an app

Build the app as usual, and it builds the core from the folder next to it. See the building instructions for [Windows](https://github.com/raynedotstudio/rise-player-windows/blob/main/docs/BUILD.md) or [Mac](https://github.com/raynedotstudio/rise-player-swift/blob/main/docs/BUILD.md).

### Just the core

```
cargo build --release -p rise-ffi
cargo test --workspace
```

You'll get `rise_core.dll` on Windows, `librise_core.dylib` on macOS or `librise_core.so` on Linux. Some of the tests need files from the Windows app, so they get skipped if you don't have it.

## If you change the core

### When an app needs your change too

Commit and push the core first, then the app. The Windows app also saves which commit it's built with:

1. Commit and push the core.
2. Build the Windows app. This puts your commit in `rise-player-core.commit`.
3. Commit that file along with your changes to the app.

### When you add or rename a setting

Run `cargo test -p rise-ffi` with the environment variable `RISE_UPDATE_NAMES` set to `1`. This updates the names that the Windows app uses, so you'll need it in the same folder.

### When older versions of the apps won't work with the new core

1. Increase `RISE_ABI_VERSION` in `rise-ffi/src/lib.rs`. The Mac app gets the new number when it's built.
2. Increase `ExpectedAbiVersion` in the Windows app to the same number.

Please don't forget the last one! The apps use this number to decide which core updates they can install.

## Versions

Every part of Rise Player has its own version, made of the year, the month and a build number. It only changes when that part does.

| Version | Shown as |
| --- | --- |
| `27.1.101` to `27.1.199` | 27.1 Experimental 1, 2 and so on |
| `27.1.201` to `27.1.299` | 27.1 Preview 1, 2 and so on |
| `27.1.300` | 27.1, the release |
| `27.1.301` | 27.1.1, the first fix |

The month is the one it comes out in, so if 27.1 isn't ready until February, it becomes 27.2. Please don't go back to a lower number, as nobody would get the update.

You'll find them in:

- **Windows app:** `apps/Rise.Player.App/Package.appxmanifest` in [rise-player-windows](https://github.com/raynedotstudio/rise-player-windows). This one needs a `0` at the end, like `27.1.201.0`
- **Mac app:** **Marketing Version** in the target's build settings, in [rise-player-swift](https://github.com/raynedotstudio/rise-player-swift). The build number follows it
- **Core:** `Cargo.toml` in [rise-player-core](https://github.com/raynedotstudio/rise-player-core)
- **Extensions:** `manifest.json` for each extension, in [rise-player-extensions](https://github.com/raynedotstudio/rise-player-extensions)

## Core updates

People can update the core from **Settings > Components** without installing a new version of the app. To release an update:

1. Increase `version` in `Cargo.toml`.
2. Push it to `main`.

GitHub then builds it for Windows (x64, ARM64 and x86) and macOS (Apple silicon and Intel), signs it and releases it.

> [!NOTE]
> The repository has to be public for this to work. It also needs a secret called `RISE_RELEASE_KEY`, which is the key we sign extensions with (PKCS #8, in base64).

## Finding your way

| Folder | What's in it |
| --- | --- |
| `rise-core` | Most of the code, and all of it works on any platform |
| `rise-ffi` | The C interface that apps use |
| `rise-mpv` | Playback with libmpv |
| `rise-http` | Web requests for streaming services |
| `rise-system` | CD drives, devices, fonts and saved sign ins |
| `rise-desktop` | Media keys, casting and File Explorer menus |
| `rise-visual`, `rise-milk`, `rise-avs`, `rise-eel`, `rise-gl` and `rise-magnetosphere` | Visualisers |
| `rise-extension` and `rise-extension-sample` | For making your own extensions in Rust or C |
