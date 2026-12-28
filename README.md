<p align="center">
  <img src="packaging/icons/ytnative.svg" width="96" height="96" alt="YTNative icon">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>A fast, native YouTube app for Windows.</strong></p>
<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
</p>
<p align="center">
  <a href="docs/user-guide.md">User guide</a> ·
  <a href="FEATURES.md">Features</a> ·
  <a href="IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>
<p align="center">
  <strong>English</strong> ·
  <a href="docs/i18n/pt-BR/README.md">Português (Brasil)</a> ·
  <a href="docs/i18n/es/README.md">Español</a> ·
  <a href="docs/i18n/fr/README.md">Français</a> ·
  <a href="docs/i18n/de/README.md">Deutsch</a> ·
  <a href="docs/i18n/it/README.md">Italiano</a>
</p>

Search shows videos and Shorts together, the way YouTube does. Click one and it
plays in a native window with hardware video decoding: no browser engine, no
telemetry, no account needed. Built with **Rust, egui and libmpv**.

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

## Install

Install Rust, Visual Studio's C++ build tools and Deno, then run these in the
project folder:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

The [install guide](docs/install.md) has every step.

## What you can do

| Feature | In YTNative |
|---|---|
| Watch | In-window video, full screen, theater mode, audio-only mode and a compact mini player |
| Discover | Search filters, channel tabs, playlists, Shorts and paginated feeds |
| Stay in control | Captions, chapters, queue editing, configurable video buffer, keyboard shortcuts and desktop media controls |
| Keep a library | Device subscriptions, Watch later, history/resume, History sync and Google Takeout import |
| Read and explore | Descriptions, comments and attachments; optional transcripts and timeline previews |
| Make it yours | Six interface languages (EN, PT-BR, ES, FR, DE, IT), light/dark themes and palettes |

Accounts are optional. Your browser session is kept in Windows Credential
Manager, never in a file. [Read about accounts and stored
data](docs/user-guide.md#your-library-with-or-without-an-account).

## Licence

YTNative is free software under GPL-3.0-only. The credits and notices are in
[NOTICE.md](NOTICE.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

YTNative is not affiliated with YouTube or Google.
