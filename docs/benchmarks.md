# Benchmarks

How to measure memory, processor use and startup on Linux. There are no results
for YTNative yet. Its opening times on Windows are in the
[README](../README.md#speed) and the [plan](../IMPLEMENTATION_PLAN.md).

## Memory and processor use

This compares the app with the website wrapped in Electron, on a search page and
while playing a video.

The harness is in [tools/benchmark](../tools/benchmark). It relies on Hyprland
(`hyprctl`) and `grim`, and runs the clients on a headless output so the real
screen is untouched:

```sh
hyprctl output create headless YTSHOT
hyprctl eval 'hl.monitor({ output = "YTSHOT", mode = "1920x1080@60", position = "0x5000", scale = 1 })'
ws=$(hyprctl monitors all -j | python3 -c 'import json,sys; print(next(m["activeWorkspace"]["id"] for m in json.load(sys.stdin) if m["name"]=="YTSHOT"))')
hyprctl eval "hl.window_rule({ match = { class = \"^(ytnative|yt-electron-bench|electron)$\" }, workspace = \"${ws} silent\", fullscreen = true })"

profile=$(mktemp -d)
python3 tools/benchmark/bench.py ytnative 10 20 --shot search-ytnative.png -- \
  env XDG_CONFIG_HOME=$profile/config XDG_DATA_HOME=$profile/data \
      XDG_CACHE_HOME=$profile/cache XDG_STATE_HOME=$profile/state \
      ./ytnative "blender open movie"

BENCH_URL='https://www.youtube.com/results?search_query=blender+open+movie' \
  python3 tools/benchmark/bench.py electron 10 20 --shot search-electron.png -- \
  electron --ozone-platform=wayland --user-data-dir="$(mktemp -d)" tools/benchmark/electron-app

hyprctl output remove YTSHOT
```

For playback, pass `25 20` and `https://www.youtube.com/watch?v=WhWc3b3KhnY`.
If another YTNative window is already open on the desktop, also give the child
an isolated `XDG_RUNTIME_DIR` (with symlinks to `pipewire-0`, `pulse`, `bus`
and an absolute `WAYLAND_DISPLAY`) so the single-instance lock does not hand
the launch over to the running copy.

The Lua `hyprctl eval` lines match Hyprland 0.56 with a Lua configuration; older
versions use `hyprctl keyword monitor` and `windowrule` instead.

## Startup

How long YTNative takes from launch to a filled page, measured in the
unchanged binary: [`tools/benchmark/startup/probe.c`](../tools/benchmark/startup/probe.c)
is an `LD_PRELOAD` library that timestamps frames (`eglSwapBuffers`), texture
uploads (`glTexImage2D`: icons, the font atlas, thumbnails), files opened,
connections and DNS lookups. Times count from the `exec`:

- **First frame:** the window on screen, with its icons and text.
- **Last thumbnail:** the last thumbnail visible on the page, drawn.
- **Content → last thumbnail:** from the list being drawn (its thumbnails are
  asked for) to the last of them on screen.

Each launch runs signed out, full screen at 1920×1080 on the headless output,
with a profile of its own. *Search* opens `ytnative "blender open movie"` (four
thumbnails visible). *Home* starts from a library of 12 public channels and 8
Blender open movies in the history, so its For you fills (20 thumbnails
visible). *Thumbnails on disk* keeps the profile of an earlier run; *empty
cache* starts each run from nothing; *files out of memory* first drops the
binary, its libraries, Mesa's drivers and the installed fonts from the page
cache ([`evict.py`](../tools/benchmark/startup/evict.py)), as after a while
without opening the app on a machine short of memory.

To reproduce, build the probe and run each binary in turn, on Hyprland with
`grim` (the same headless output as above, without the window rule: each
launch carries its own):

```sh
cc -O2 -fPIC -shared -o tools/benchmark/startup/probe.so tools/benchmark/startup/probe.c -ldl
hyprctl output create headless YTBENCH
hyprctl eval 'hl.monitor({ output = "YTBENCH", mode = "1920x1080@60", position = "0x5000", scale = 1 })'
for run in 0 1 2 3 4; do
  for build in before after; do
    python3 tools/benchmark/startup/run.py out $build ./ytnative-$build home warm 1 start=$run
  done
done
python3 tools/benchmark/startup/summarize.py out
hyprctl output remove YTBENCH
```

Add `evict` after the run count for the files-out-of-memory case.
