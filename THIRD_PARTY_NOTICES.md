# Third-party notices and corresponding source

YTNative is distributed under GPL-3.0-only; [NOTICE.md](NOTICE.md) says whose
work it is built on. Existing upstream notices are retained. Dependency sources
keep their own copyright and licenses.

- libmpv, by mpv contributors: the upstream GPL/LGPL terms depend on build
  options. On Windows the app folder holds the library and the DLLs it needs.
- egui, winit and fastframe retain their upstream notices and licenses. `Cargo.lock` names the exact version or commit of every Rust dependency.
- Lucide icons are ISC; Feather-derived icons carry the MIT notice. The
  combined original notice is `assets/icons/LICENSE.txt` and accompanies the
  binary archive.
- The binary embeds two fonts under the SIL Open Font License 1.1: Noto
  Emoji 3.002 (`assets/fonts/NotoEmoji-LICENSE.txt`), and a subset of Noto
  Sans, Sans Mono, Sans Symbols, Sans Symbols 2, Sans Math, Sans Yi, Sans
  Kannada, Sans Canadian Aboriginal and Serif Tibetan merged by
  `tools/fonts.py` (`assets/fonts/NotoFallback-LICENSE.txt`). Both notices
  accompany the binary archive.
- `EmojiSupplement.ttf` contains 14 Unicode 16/17 emoji from OpenMoji
  17.0.0 by the OpenMoji contributors at HfG Schwaebisch Gmuend
  (https://openmoji.org/), under CC BY-SA 4.0. `tools/emoji_supplement.py` made the
  subset and renamed the font; the modified subset retains
  that license. Attribution and the original license accompany the binary
  in `assets/fonts/OpenMoji-LICENSE.txt`.

Whoever receives a copy of YTNative must also be able to get its source, with the
locked Rust dependencies and the source of the native libraries that come with
it. This repository (`https://github.com/Magraa/YTNative`) hosts YTNative's source;
review the Windows libraries' sources and notices before sharing a binary package.
