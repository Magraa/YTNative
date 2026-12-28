# Roadmap

This file tracks work that is not done. It is not a commitment.
[CHANGELOG.md](CHANGELOG.md) records what changed, [FEATURES.md](FEATURES.md)
what is in the app, and [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) the
plan and its measurements.

## Faster still

- Memory after many videos in a row.

## Product follow-ups

- Live chat needs its own design and resource/privacy limits.
- Live streams that YouTube refuses signed out play only with an account read
  from the browser; accounts from a sign-in window or a cookies.txt file cannot
  help there yet.
- A sign-in window for Linux and macOS, if a browser there stops letting yt-dlp
  read its cookies.
- A backup that holds every profile, not only the one in use.
- Keep up with YouTube's changes to its responses.

## Building and testing

- A way to run the app on a separate data folder. Trying a build now uses the
  real library and settings, and it cannot run beside an open window.
- `scripts/setup-windows.ps1` needs a `libmpv-2.dll` that is already on the PC.
  Fetching a verified build of it would make a first setup simpler.

## Before sharing binary builds

- Review of the bundled Windows libraries' licences and sources.
- Linux and macOS: the code is there, untested in YTNative.
