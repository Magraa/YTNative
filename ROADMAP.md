# Roadmap

This file tracks work that is not done. It is not a commitment.
[CHANGELOG.md](CHANGELOG.md) records what changed, [FEATURES.md](FEATURES.md)
what is in the app, and [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) the
plan and its measurements.

## Faster still

- Captions still need the complete, slower lookup. Fetching captions after the
  picture has started would let videos with captions open as fast as the others.
- Memory after many videos in a row.

## Product follow-ups

- Live chat needs its own design and resource/privacy limits.
- Cookies.txt accounts have no signed-in playback retry; any future session
  handoff to extraction tools must preserve the no-session-file boundary.
- Keep up with YouTube's changes to its responses.

## Building and testing

- A way to run the app on a separate data folder. Trying a build now uses the
  real library and settings, and it cannot run beside an open window.
- `scripts/setup-windows.ps1` needs a `libmpv-2.dll` that is already on the PC.
  Fetching a verified build of it would make a first setup simpler.

## Before sharing the app

- A public repository of its own, for the source the GPL requires and for bug
  reports.
- Review of the bundled Windows libraries' licences and sources.
- Linux and macOS: the code is there, untested in YTNative.
