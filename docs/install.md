# Install YTNative

[Back to the overview](../README.md) · [User guide](user-guide.md)

**English** · [Português (Brasil)](i18n/pt-BR/install.md) · [Español](i18n/es/install.md) ·
[Français](i18n/fr/install.md) · [Deutsch](i18n/de/install.md) · [Italiano](i18n/it/install.md)

YTNative is built from source on your own PC (check the
[GitHub Releases](https://github.com/Magraa/YTNative/releases) page for tagged
releases). It needs 64-bit Windows 10 or 11 and a graphics driver with OpenGL
2.0 or newer.

## 1. Install the tools

In PowerShell, one line at a time (skip what you already have):

| Tool | Why |
|---|---|
| `winget install Git.Git` | Clones the source repository |
| `winget install Rustlang.Rustup` | Builds the program |
| `winget install Microsoft.VisualStudio.2022.BuildTools` | Visual Studio's C++ build tools, which Rust needs |
| `winget install DenoLand.Deno` | Runs the YouTube checks yt-dlp has to answer |
| `winget install Gyan.FFmpeg` | Optional: downloads above 360p |

You also need **libmpv 0.42 or newer**, which plays the video. The script finds
it by itself if YTNative is already in `dist`, or if MSYS2 is installed with
its `mingw-w64-ucrt-x86_64-mpv` package. Otherwise, add `-MpvFolder` and the
folder that holds `libmpv-2.dll`.

## 2. Build it

Clone the repository, open PowerShell in the project folder, and run the setup
and yt-dlp scripts:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

`setup-windows.ps1` builds the app, which takes several minutes the first time.
It ends up in `dist\YTNative`, and `-Shortcut` adds it to the Start menu.
`update-yt-dlp.ps1` downloads yt-dlp (24 MB), which finds the videos' streams,
from its GitHub page and puts it beside the app. Nothing is changed outside the
project folder except that shortcut.

A yt-dlp on `PATH`, such as winget's, works too, but then finding a video takes
about a second longer.

## Update

Pull the latest changes (`git pull`), then run the setup script again.
Your settings and library stay. Keep yt-dlp up to date as well, because YouTube
changes often:

```powershell
git pull
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

## Remove

Delete `dist\YTNative` and the YTNative shortcut in the Start menu. To delete
your library, settings and cache too, delete `%APPDATA%\ytnative` and
`%LOCALAPPDATA%\ytnative`. Signed-in accounts are removed in the app, on the
account page.

## If something goes wrong

| What you see | What to do |
|---|---|
| Videos do not play, or stop working one day | Update yt-dlp (above) and check that `deno --version` works in a new PowerShell window. Restart YTNative afterwards. |
| The script finds no `libmpv-2.dll` | Pass its folder with `-MpvFolder`. |
| The script finds no C++ build tools | Install them (step 1), choosing "Desktop development with C++". |
| No window appears, or it says OpenGL is missing | Update the graphics driver. In a virtual machine, turn on 3D acceleration. |
| YouTube asks for a check | Wait for the countdown in the app. See the [user guide](user-guide.md#help). |
