<p align="center">
  <img src="https://github.com/raynedotstudio/github-resources/blob/main/branding/rise/icons/core/icon/release/windows.png" alt="Rise Player logo" width="128" />
</p>

<h1 align="center">Rise Player Core</h1>

**Note: This is only the core, so there's no app to install here. To download Rise Player, [click here](https://github.com/raynedotstudio/rise-player-windows/releases/latest)**

### Clone the repository to build or [see building instructions](/docs/BUILD.md)

**Rise Player Core** is the backend for all of your media in Rise Player. If it's videos, the music stored on your devices, discs or even your favourite streaming services; the core is what finds it and plays it. One core for every version of Rise Player. Only Windows for now, with other platforms coming later.

[Go to Rise Player for Windows](https://github.com/raynedotstudio/rise-player-windows)
## Design

Created with **Rust and libmpv**, **Rise Player Core** used to be part of the Windows app and was written in C#. We moved it to Rust to make Rise Player faster and use less RAM, and so we don't have to write everything again for other platforms. There is no user interface here at all, as each app has its own. The Windows app uses **WinUI 3** and talks to the core using a C interface, so any language that can use a C library will work with it too. **(go to bottom for more details)**

## All Features

**The basics**
* Music and video playback with libmpv
* Library indexing and search
* Queue, Smart Queue, crossfade and repeat
* Playlists (.m3u, .m3u8, .pls and .xspf)
* Reading and editing metadata, and converting files
* Lyrics from Unison, lrcmux and LRCLIB
* Audio CD playback and ripping
* Media keys and casting to devices
* Extensions, made with .NET, Rust or C

**Streaming Services**
* Apple Music and Spotify accounts
* Links from Apple Music, Spotify and YouTube (needs yt-dlp)
* Fused library, with your streaming library and your files in one place

**Devices and visualisers**
* Device Support for iPods, iPhones, iPads, Zunes, phones and cameras
* Updating and restoring Apple devices (VERY early, back up first!)
* Milkdrop (.milk) and Winamp Classic (.avs) visualisers
* Magnetosphere, if you have a copy of iTunes

## Planned features

**Most planned features are available on the [GitHub Issues Page](https://github.com/raynedotstudio/rise-player-windows/issues) for the Windows app. Guess you'll have to wait and see for the rest ;)**

## Licensing

This is free software with no warranty of any kind. Sorry :(

We use the GPL License V3 - [View our License](/LICENSE). Some of our visualisers and our MIDI sounds have their own licenses: [AVS](/rise-avs/THIRD-PARTY.md), [MilkDrop](/rise-milk/THIRD-PARTY.md), [Magnetosphere](/rise-magnetosphere/THIRD-PARTY.md) and [GeneralUser GS](/assets/GeneralUser-GS-LICENSE.txt).

## Downloads and Contribute

The core is already included when you install Rise Player. When there's a newer one, you can update it from **Settings > Components** without having to install the whole app again.

If you'd like to contribute, feel free to submit a pull request. Our [contributing document](https://github.com/raynedotstudio/rise-player-windows/blob/main/docs/CONTRIBUTING.md) is in the Windows repo. If you want to change how something looks, that's in the Windows repo too :)

**Found a bug? [Submit an issue](https://github.com/raynedotstudio/rise-player-windows/issues/new/choose) on the Windows repo, even if you think it's from the core.**

## Credits

**Creators and Development**

* [**Joseph Beattie (@josephbeattie)**](https://github.com/josephbeattie): **Design and Development**

**Projects we use**

* [**mpv and libmpv**](https://github.com/mpv-player/mpv): **Playback**
* [**yt-dlp**](https://github.com/yt-dlp/yt-dlp): **Links and music videos**
* [**Unison**](https://github.com/better-lyrics/unison), [**lrcmux**](https://lrcmux.dev) and [**LRCLIB**](https://github.com/tranxuanthang/lrclib): **Lyrics**
* [**MusicBrainz**](https://musicbrainz.org) and the [**Cover Art Archive**](https://coverartarchive.org): **CD info, artwork and song credits**
* [**libimobiledevice**](https://libimobiledevice.org): **Apple devices**
* **MilkDrop 2 and Advanced Visualization Studio by Nullsoft**, and [**vis_avs**](https://github.com/grandchild/vis_avs): **Visualisers**
* [**Ferrosphere**](https://github.com/p4block/ferrosphere): **Magnetosphere support. Magnetosphere itself was made by Robert Hodgin and The Barbarian Group**
* **GeneralUser GS**: **MIDI sounds**

Without these projects we wouldn't be able to make Rise Player, so go help them out however you can!

### Notes

**What's in each folder**
* `rise-core`: most of the code, and all of it works on any platform
* `rise-ffi`: the C interface that apps use (this is what becomes `rise_core.dll`)
* `rise-mpv`: playback with libmpv
* `rise-http`: web requests for streaming services
* `rise-system`: CD drives, devices, fonts and saved sign ins
* `rise-desktop`: media keys, casting and File Explorer menus
* `rise-visual`, `rise-milk`, `rise-avs`, `rise-eel`, `rise-gl` and `rise-magnetosphere`: visualisers
* `rise-extension` and `rise-extension-sample`: for making your own extensions in Rust or C
