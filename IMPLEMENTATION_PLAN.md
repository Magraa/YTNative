# YTNative implementation plan

YTNative is a fast native YouTube client for Windows. It starts from an
existing open-source client ([NOTICE.md](NOTICE.md)).

The goal, in one line: **search shows videos and Shorts together like YouTube
does, and whatever you click starts playing quickly.**

## 1. Why not a rewrite

The code YTNative starts from already has the hard parts: hardware video
through libmpv, YouTube's search/feed/comments, a Shorts player, SponsorBlock,
downloads, history, playlists and sign-in. That is about 115,000 lines. Its
weak points are few and local, so changing them costs far less than starting
again.

| | Before | Cause in the code |
|---|---|---|
| Shorts in search | never shown | `SearchOptions::params()` always asks YouTube for type "video", which excludes Shorts |
| Click to moving picture | 7–12 s on this PC | every open starts yt-dlp from zero; nothing is looked up before the click |
| `/shorts/` links | open in the wide player | the link's kind is dropped, so the video is not marked as a Short |
| Next Short | 8–12 s per swipe | the next Short is looked up only after the swipe |

### Measured before any change (this PC, 28 Dec 2026)

| What | Time |
|---|---|
| Normal video, click to moving picture (5 videos) | 12.3, 11.7, 7.1, 8.4, 9.6 s |
| Short opened by link (3) | 12.1, 9.4, 12.0 s |
| Short opened from a channel's Shorts tab (1) | 8.3 s |
| Swipe to the next Short (1) | 12.3 s |
| yt-dlp alone, its default settings | 5.2–11.3 s |
| yt-dlp alone, `visionos` client, no manifests | 3.2–5.9 s |

The second yt-dlp row returns the same or a lighter picture format (never a
lower resolution in the videos tried). It has no automatic captions.

## 2. Principles

1. **Speed is looked up, not optimised.** Almost all of the wait is yt-dlp.
   Doing that work before the click beats any micro-optimisation.
2. **Never worse than before.** Every new fast route falls back to the
   original one.
3. **Be polite to YouTube.** Looking ahead is capped, signed out, and stops at
   the first sign of a limit. Getting blocked is the slowest outcome of all.
4. **Removing features is for simplicity.** Unused features cost almost no
   speed, so removal comes after the speed work.

## 3. Work

### Phase 1: Own identity
- Program, window, data folder, single-instance lock, notifications, media
  controls, log and icon are called YTNative.
- The self-updater is out: there are no published releases to update from.
- Licence, copyright and third-party notices stay, as the GPL requires.

### Phase 2: Search like YouTube
- The default search ("All") asks for no type, so Shorts come back with videos.
  Shorts are drawn as a shelf of tall cards inside the results.
- A "Shorts" filter shows only Shorts; "Videos" keeps the old behaviour.
- `/shorts/` links open in the vertical Shorts player.
- Endless Shorts: a search lists as few as five, so when fewer than three are
  left YTNative asks YouTube which Shorts follow and adds them.

### Phase 3: Fast start
- **Quick lookup.** YTNative runs yt-dlp itself with the faster client and hands
  mpv the finished stream addresses.
- **Look ahead.** The next two Shorts, the next video in line, and the first
  search results are looked up in advance; so is a card the mouse rests on.
  A click on one of them opens without waiting for yt-dlp.
- **Safety.** At most two lookups in the background and a cap per ten minutes;
  none while YouTube is limiting requests or memory is short; answers are kept
  in memory only and dropped before they expire.
- **Original route** for live streams, signed-in playback, and any quick lookup
  that fails.
- A setting turns looking ahead off.

### Phase 4: Remove only what the owner chooses
- [FEATURES.md](FEATURES.md) lists every feature and its decision. Removed:
  device sync, Omarchy theme support, and the website and publishing files.
  TV casting and the self-updater stay out. Everything else stays.
- `scripts/setup-windows.ps1` builds the app and puts it in `dist\YTNative`.
- `scripts/update-yt-dlp.ps1` puts yt-dlp's unpacked edition beside the app,
  checked against its published checksum. The app prefers it over `PATH`.

### Phase 5: Sign-in, profiles and captions
Five things the owner reported on 28 December 2026, in the order they were done.

| Report | Cause | Change |
|---|---|---|
| Browser sign-in: "Could not complete the YouTube request" | The app asked for yt-dlp's Python package, which was not installed, and hid the reason. Chrome and Edge also seal their cookies on Windows, so no program can read them. | Use the yt-dlp beside the app. For Chrome, Edge and similar, open a separate window of the browser with an empty profile, sign in there, read the session when it closes, delete the profile. Say what went wrong. |
| "Confirm you are not a bot" | YouTube's limit on this internet connection. The app may not go around it. | Play with the account when there is one, whichever way it signed in; otherwise offer **Sign in** in the error. |
| Turning captions off and on glitches | Each switch opened the video again through the complete lookup. | Fetch captions as text and hand them to the player that is already running. |
| No setting for captions | | **Settings → Playback → Captions**. |
| Separate modes without an account | | Profiles: each has its own library and **For you**. |

- **Profiles.** `library.json` keeps the profile in use where the library always
  was, and the others beside it, so nothing else has to know about them.
  Switching stops the video, saves its place, clears what belonged to the other
  profile and opens Home on **For you**.
- **Recommendations without an account** are YouTube's own related videos for what
  was watched in that profile, plus chosen topics, ranked on this PC. YouTube's
  personal Home feed exists only for signed-in accounts.

- **Where For you comes from** is a choice of each profile, on the account page:
  the Google account or the profile itself. One never fills in for the other. A
  profile created while signed in can share the account and starts on its own
  recommendations.
- **Always play audio only** is a choice of each profile too.

### Phase 6: Next features (not started)
1. Use the video format the graphics card can decode. The GTX 1650 SUPER is
   believed to lack AV1 decoding, which would push that work to the processor.
2. Put Deno beside the app too, so that nothing else has to be installed.
3. A Windows installer and a signed build.

## 4. How each phase is checked

- Unit tests next to every changed behaviour, plus the full test suite, `clippy`
  with warnings as errors, formatting, and the repository's guardrails.
- Live checks against YouTube, because recorded answers keep passing after
  YouTube changes.
- The same timing tool and the same videos as the table above, before and after.

### Results (same PC, 28 Dec 2026, version 0.1.0)

| What | Before | Now |
|---|---|---|
| Short clicked in a list | 8.3 s | 1.0 s |
| Swipe to the next Short, one every second, 21 in a row | 12.3 s | 0.7–2.2 s |
| First result of a search, 4 searches | 7.1–12.3 s | 0.7–1.1 s |
| Video or Short opened by link, 7 opens | 7.1–12.3 s | 2.8–3.6 s |
| Memory, one 1080p video playing | 247 MB | 248 MB |
| Processor, one 1080p video playing | 10.5% of a core | 9.5% of a core |

The first three rows are videos looked up ahead, about 5 to 10 seconds after the
list appeared. Something clicked at once takes about 3 s, like a link. With
captions on, two links took 6.1 and 9.6 s; phase 5 removes the cause, and has not
been timed yet. Tested signed out.

The unpacked yt-dlp accounts for the last step: it starts in 0.55 s instead of
1.45 s, and links took 4.1–5.3 s with the single-file one.

Memory and processor use have not improved. After about 12 videos in a row the
app held 365 MB before and between 280 and 390 MB now, in runs that are not
exactly alike.

Checked: 883 tests, `clippy`, formatting, 14 source policies, and live checks of
search, Shorts, comments, channels and the quick lookup. Not checked: signed-in
use, Linux and macOS, and the offline demo build.

## 5. Risks

| Risk | What we do |
|---|---|
| YouTube changes its answers | The `YT-n` process and its tests |
| YouTube limits this connection | Caps, one shared pause for all requests, and a setting to turn looking ahead off |
| yt-dlp drops the faster client | The quick lookup fails and the original route plays the video |
