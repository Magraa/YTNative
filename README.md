<p align="center">
  <img src="packaging/icons/ytnative.svg" width="96" height="96" alt="YTNative icon">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>A fast, native YouTube desktop client for Windows.</strong></p>
<p align="center">
  <a href="https://github.com/Magraa/YTNative/releases"><img src="https://img.shields.io/github/v/tag/Magraa/YTNative?label=release&color=6d28d9" alt="Release"></a>
  <a href="https://github.com/Magraa/YTNative/actions/workflows/ci.yml"><img src="https://github.com/Magraa/YTNative/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x86__64-0078D4?logo=windows" alt="Platform: Windows x86_64">
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
</p>
<p align="center">
  <a href="docs/user-guide.md">User guide</a> ·
  <a href="docs/install.md">Install</a> ·
  <a href="FEATURES.md">Features</a> ·
  <a href="IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/Magraa/YTNative/releases">Releases</a>
</p>
<p align="center">
  <strong>English</strong> ·
  <a href="docs/i18n/pt-BR/README.md">Português (Brasil)</a> ·
  <a href="docs/i18n/es/README.md">Español</a> ·
  <a href="docs/i18n/fr/README.md">Français</a> ·
  <a href="docs/i18n/de/README.md">Deutsch</a> ·
  <a href="docs/i18n/it/README.md">Italiano</a>
</p>

Search shows videos and Shorts together, the way YouTube does. Click a video or
Short and it plays in a native window with hardware video decoding: no browser
engine, no telemetry, and no account needed. Built with **Rust, egui, and libmpv**.

<p align="center">
  <img src="assets/screenshots/watch.png" width="880" alt="YTNative watch view with tabs, player controls, queue, and up next">
</p>

## Preview

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/home-shorts.png" alt="Home feed with Shorts shelf and subscriptions"><br>
      <sub>Home feed, Shorts shelf, and local subscriptions</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/shorts.png" alt="Vertical Shorts player"><br>
      <sub>Endless vertical Shorts player</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/profiles.png" alt="Local profiles and optional account sign-in"><br>
      <sub>Separate local profiles without an account</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/miniplayer.png" alt="Compact mini player over Home feed"><br>
      <sub>Compact mini player and on-device For you ranking</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="assets/screenshots/channel-light.png" width="76%" alt="Channel view in light theme and Portuguese"><br>
      <sub>Channel tabs, light theme, and six interface languages</sub>
    </td>
  </tr>
</table>

*Screenshots captured from the built-in offline demo harness (`--demo`).*

## Speed

From opening to a moving picture, on one Windows 10 PC, before and after
YTNative's changes:

| What | Before | Now |
|---|---:|---:|
| A video opened by link | 7–12 s | **3–4 s** |
| A Short clicked in a list | 8 s | **1 s** |
| The next Short | 12 s | **1 s** |
| A video already looked up | 7–12 s | **1 s** |

Most of the wait is finding a video's streams. YTNative uses a faster lookup,
and looks up the videos you are likely to open next before you click. [How it
works and how to turn it off](docs/user-guide.md#running).

## What you can do

| Area | In YTNative |
|---|---|
| Watch | In-window video, full screen, theater mode, audio-only mode (for one video or always), pop-out picture-in-picture, endless vertical Shorts, and a compact mini player |
| Discover | Combined video and Shorts search with filters, channel tabs, playlists, and paginated feeds |
| Stay in control | Captions (with global on/off setting, size, and background options), chapters, queue editing, per-channel speeds, configurable video buffer, keyboard shortcuts, `Ctrl+K` command palette, and desktop media controls |
| Keep a library | Separate local profiles without an account, each with its own recommendations, device subscriptions, Watch later, local playlists, history/resume, History sync, Google Takeout import, and optional signed-out downloads |
| Read and explore | Descriptions, comments, and animated attachments; optional transcripts, timeline previews, SponsorBlock, and DeArrow |
| Make it yours | Six interface languages (`EN`, `PT-BR`, `ES`, `FR`, `DE`, `IT`), light/dark themes, custom palettes, and system or bundled fonts |

Accounts are optional. Your browser session is kept in Windows Credential
Manager, never in a file. [Read about accounts and stored
data](docs/user-guide.md#your-library-with-or-without-an-account).

## Install

Requires **64-bit Windows 10 or 11**, **OpenGL 2.0+**, **Rust 1.98+**,
**Visual Studio C++ Build Tools**, **Deno**, and **libmpv 0.42+** (with Lua).
Check the [Releases](https://github.com/Magraa/YTNative/releases) page for tagged
versions, or build directly from source in PowerShell:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

The [install guide](docs/install.md) walks through every prerequisite,
optional tools (`ffmpeg`), updates, and troubleshooting. Linux and macOS code is
kept in the tree, but YTNative is built and tested on Windows x86_64.

## Architecture & Contributing

YTNative is structured as a layered Cargo workspace (`crates/ytnative-*`) with
libmpv FFI isolated to `ytnative-mpv`, `#![deny(unsafe_code)]` across all other
crates, and privacy-redacted local logs:

- [Architecture overview](docs/ARCHITECTURE.md) — crate layers, frame loop, and playback pipeline
- [Implementation plan](IMPLEMENTATION_PLAN.md) and [Roadmap](ROADMAP.md) — design notes and upcoming work
- [Contributing](CONTRIBUTING.md), [Code of conduct](CODE_OF_CONDUCT.md), and [Security policy](SECURITY.md)

## Licence

YTNative is free software under **GPL-3.0-only**. Upstream attribution
([YouTFast](https://github.com/bcosta19/youtfast) 0.15.0) and third-party notices
are in [NOTICE.md](NOTICE.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

YTNative is not affiliated with YouTube or Google.
