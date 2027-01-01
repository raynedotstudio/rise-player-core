# Building Rise Player Core

**You'll need:**
* [Rust](https://rustup.rs)
* If you're on Windows, Visual Studio with the **Desktop development with C++** workload

## With the Windows app

This is the easiest way, as Visual Studio builds the core for you.

* Clone [rise-player-windows](https://github.com/raynedotstudio/rise-player-windows) and this repo into the same folder
* Open `rise-media-suite.sln` in the Windows repo
* Choose your platform and build

You can find more on this in the [Windows building instructions](https://github.com/raynedotstudio/rise-player-windows/blob/main/docs/BUILD.md).

## Just the core

```
cargo build --release -p rise-ffi
cargo test --workspace
```

You'll get `rise_core.dll` on Windows, `librise_core.dylib` on macOS or `librise_core.so` on Linux. Some of the tests need files from the Windows app, so they get skipped if you don't have it.

## If you change the core

**When the Windows app needs your change too:**
* Commit and push the core
* Build the Windows app. This puts your commit in `rise-player-core.commit`
* Commit that file along with your changes to the app

**When you add or rename a setting:**
* Run `cargo test -p rise-ffi` with the environment variable `RISE_UPDATE_NAMES` set to `1`. This updates the names that the Windows app uses

**When older versions of the app won't work with the new core:**
* Increase `RISE_ABI_VERSION` in `rise-ffi/src/lib.rs`
* Increase `ExpectedAbiVersion` in the Windows app to the same number

Please don't forget the last one! The app uses this number to decide which core updates it can install.

## Versions

Every part of Rise Player has its own version, made of the year, the month and a build number. It only changes when that part does.

* `27.1.101` is **27.1 Experimental 1**, `27.1.102` is **27.1 Experimental 2**, and so on up to 199
* `27.1.201` is **27.1 Preview 1**, `27.1.202` is **27.1 Preview 2**, and so on up to 299
* `27.1.300` is **27.1**, the release
* `27.1.301` is **27.1.1**, the first fix

The month is the one it comes out in, so if 27.1 isn't ready until February, it becomes 27.2. Please don't go back to a lower number, as nobody would get the update.

## Releasing an update

* Increase `version` in `Cargo.toml`
* Push it to `main`

GitHub then builds it for Windows (x64, ARM64 and x86) and macOS (Apple silicon and Intel), signs it and releases it. Everyone on Windows can update from **Settings > Components**.

**Note**: The repo has to be public for this to work. It also needs a secret called `RISE_RELEASE_KEY`, which is the key we sign extensions with (PKCS #8, in base64).
