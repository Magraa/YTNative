# Changelog

What each version of YTNative changed. Credits are in [NOTICE.md](NOTICE.md).

## [0.1.0] - 2026-12-28

### Added
- Search shows Shorts together with videos, and has a Shorts filter.
- YouTube Shorts links open in the vertical Shorts player.
- Shorts never run out: after the last one listed, YouTube's own next Shorts
  follow.
- Videos you are likely to play next are looked up before you click, so they
  start sooner: the card under the pointer, the first search results, the next
  Shorts and the next video in line. **Settings → Playback → Get the next videos
  ready** turns this off.
- `scripts/setup-windows.ps1` builds the app and puts it in `dist\YTNative`.
- `scripts/update-yt-dlp.ps1` puts the newest yt-dlp beside the app, in the
  edition that starts fastest. Finding a video takes about a second less.

### Changed
- Videos that were not looked up in advance use a faster lookup, with the
  complete one as the fallback. With captions on, the complete one is used.
- A missing interface font offers to copy its details.

### Fixed
- Videos whose streams YouTube names and then refuses are looked up again right
  away, before you click when possible, instead of opening slowly or not at all.
- A video opened right after one that was ready could fail once and start late.

### Removed
- TV casting and the self-updater.
- Device sync between computers.
- Omarchy desktop theme support, which only worked on Linux. Theme files of your
  own still work.
- The website and the Linux, macOS, Winget and Homebrew publishing files.
