# Changelog

What each version of YTNative changed. Credits are in [NOTICE.md](NOTICE.md).

## [Unreleased]

### Added
- **Recommendations** on the account page chooses where **For you** comes from:
  your Google account, or only what you watched in the YTNative profile. Each
  profile remembers its own choice, and the switch on Home is the same setting.
- A profile created while signed in can keep using the same Google account.
- **Settings → Playback → Always play audio only** opens every video with its
  sound only. Each profile remembers its own choice.

### Changed
- When YouTube has no recommendations for the account, **For you** says so and
  offers the profile's own. Before, it showed them without being asked.
- Changing where **For you** comes from reloads it at once.
- The next videos are looked up ahead in audio-only mode too.
- Chapters are listed to the right of the video, above **Up next**. In theater
  mode and in a narrow window they stay under the description.
- Going to the next or the previous Short slides it up or down into place. While
  a Short loads, its thumbnail shows instead of a black picture.

### Fixed
- Clicking a search suggestion did nothing. It now searches it.
- When YouTube refused a video signed out and the account could not play it
  either, the player blamed a bot check for almost any failure. It now says what
  failed, and the log does too. A sign-in that YouTube had not finished, or that has expired, is
  recognised and offers to sign in again.
- A sign-in window closed before YouTube had finished signing in is no longer
  taken for a complete sign-in, which left videos unable to play with the account.
- **Up next** went on with the account's recommendations after **For you** was
  set to the profile's own, in the video playing, in the other tabs and through
  Back. Autoplay then put them into the profile's history.

## [0.2.0] - 2026-12-28

### Added
- Profiles: separate libraries without any account, for example one to study and
  one for music. Each has its own subscriptions, history, playlists, open tabs and
  **For you**. Create them on the account page; switch there, from the top bar or
  from the command palette.
- **Settings → Playback → Captions** turns captions on or off for every video.
- When YouTube asks whether you are a bot, the player's error offers **Sign in**
  and any signed-in account is used to play the video. Before, only accounts read
  from a browser were.

### Changed
- **Sign in with your browser** can be folded, and stays as you leave it.
- Captions are fetched beside the video. A video with captions on starts as fast
  as any other and is looked up ahead too.

### Fixed
- Signing in with a browser failed with "Could not complete the YouTube request".
  Sign-in now runs the yt-dlp beside the app instead of a separate Python one.
- Chrome, Edge and similar browsers no longer let other programs on Windows read
  their cookies. YTNative opens a separate window of the browser to sign in
  instead.
- A sign-in that fails says why and what to do.
- YouTube sessions larger than Windows Credential Manager's limit for one entry
  can be kept.
- Turning captions off and on in the player reopened the video, which made it
  jump and go black.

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
