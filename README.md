<div align="center">
    <img src="https://github.com/raynedotstudio/github-resources/raw/main/branding/rise/icons/core/icon/release/windows.png"
        title="Rise Player Core" alt="Rise Player Core logo" width="128" />
    <h1>Rise Player Core</h1>
    <p>
        <b>The part of Rise Player that finds and plays all of your media.</b>
    </p>
    <p>Part of the Rise Media suite of applications</p>
</div>

**Rise Player Core** is the backend for all of your media in Rise Player. Whether it's videos, the music stored on your devices, discs or your favourite streaming services, the core is what finds it and plays it. One core for every version of Rise Player.

It's used by [Rise Player for Windows](https://github.com/raynedotstudio/rise-player-windows) and [Rise Player for Mac](https://github.com/raynedotstudio/rise-player-swift), which is still experimental.

> [!NOTE]
> This is only the core, so there's no app to install here. To get Rise Player, go to [Downloads](#downloads).

## Design

The core is built with Rust and libmpv. It used to be part of the Windows app and was written in C#. We moved it to Rust to make Rise Player faster and use less RAM, and so we don't have to write everything again for other platforms.

There's no user interface here at all, as each app has its own. The Windows app uses WinUI 3 and the Mac app uses AppKit. Both talk to the core using a C interface, so any language that can use a C library will work with it too.

## Features

Some of these depend on the platform, or on what each app has added so far.

### The basics

- Music and video playback with libmpv
- Library indexing and search
- Queue, Smart Queue, crossfade and repeat
- Playlists (.m3u, .m3u8, .pls and .xspf)
- Reading and editing metadata, and converting files
- Lyrics from Unison, lrcmux and LRCLIB
- Audio CD playback and ripping
- Media keys and casting to devices
- Extensions, made with .NET, Rust or C on Windows, and Swift on the Mac

### Streaming services

- Apple Music and Spotify accounts
- Links from Apple Music, Spotify and YouTube (needs yt-dlp)
- Fused library, with your streaming library and your files in one place

### Visualisers

- Milkdrop (.milk) and Winamp Classic (.avs) visualisers
- Magnetosphere, if you have a copy of iTunes

### Coming soon

You can see most of what's planned on the issues pages for [Windows](https://github.com/raynedotstudio/rise-player-windows/issues) and [Mac](https://github.com/raynedotstudio/rise-player-swift/issues). Guess you'll have to wait and see for the rest ;)

## Downloads

The core is already included in Rise Player:

- [Download Rise Player for Windows](https://github.com/raynedotstudio/rise-player-windows/releases/latest)
- [Build Rise Player for Mac](https://github.com/raynedotstudio/rise-player-swift/blob/main/docs/BUILD.md), as there isn't a download just yet

When there's a newer core, you can update it from **Settings > Components** without having to install the whole app again.

## Contributing

If you'd like to contribute, feel free to submit a pull request. Our [building instructions](/docs/BUILD.md) will help you get started and show you where everything is. The contributing guides are in the app repositories, for [Windows](https://github.com/raynedotstudio/rise-player-windows/blob/main/docs/CONTRIBUTING.md) and [Mac](https://github.com/raynedotstudio/rise-player-swift/blob/main/docs/CONTRIBUTING.md). If you want to change how something looks, that's in those repositories too :)

Found a bug? [Submit an issue](https://github.com/raynedotstudio/rise-player-windows/issues/new/choose) on the Windows repository, even if you think it's from the core. Bugs in the Mac app itself go on the [Mac repository](https://github.com/raynedotstudio/rise-player-swift/issues/new/choose).

## Credits

Rise Player is designed and developed by [Joseph Beattie (@josephbeattie)](https://github.com/josephbeattie).

The core also uses these projects:

- [mpv and libmpv](https://github.com/mpv-player/mpv) are used for playback.
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) is used for links and music videos.
- [Unison](https://github.com/better-lyrics/unison), [lrcmux](https://lrcmux.dev) and [LRCLIB](https://github.com/tranxuanthang/lrclib) provide lyrics.
- [MusicBrainz](https://musicbrainz.org) and the [Cover Art Archive](https://coverartarchive.org) provide CD info, artwork and song credits.
- [libimobiledevice](https://libimobiledevice.org) is used for Apple devices.
- MilkDrop 2 and Advanced Visualization Studio by Nullsoft, and [vis_avs](https://github.com/grandchild/vis_avs), are used for visualisers.
- [Ferrosphere](https://github.com/p4block/ferrosphere) is used for Magnetosphere support. Magnetosphere itself was made by Robert Hodgin and The Barbarian Group.
- GeneralUser GS provides MIDI sounds.

Without these projects we wouldn't be able to make Rise Player, so go help them out however you can!

## Licensing

This is free software with no warranty of any kind. Sorry :(

We use the [GPL License V3](/LICENSE). Some of our visualisers and our MIDI sounds have their own licenses: [AVS](/rise-avs/THIRD-PARTY.md), [MilkDrop](/rise-milk/THIRD-PARTY.md), [Magnetosphere](/rise-magnetosphere/THIRD-PARTY.md) and [GeneralUser GS](/assets/GeneralUser-GS-LICENSE.txt).
