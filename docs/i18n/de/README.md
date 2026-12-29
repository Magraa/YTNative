<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="YTNative-Symbol">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Eine schnelle, native YouTube-App für Windows.</strong></p>
<p align="center">
  <a href="https://github.com/Magraa/YTNative/releases"><img src="https://img.shields.io/github/v/tag/Magraa/YTNative?label=release&color=6d28d9" alt="Release"></a>
  <a href="https://github.com/Magraa/YTNative/actions/workflows/ci.yml"><img src="https://github.com/Magraa/YTNative/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x86__64-0078D4?logo=windows" alt="Platform: Windows x86_64">
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
</p>
<p align="center">
  <a href="user-guide.md">Benutzerhandbuch</a> ·
  <a href="install.md">Installieren</a> ·
  <a href="../../../FEATURES.md">Funktionen</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="../../../CHANGELOG.md">Änderungsprotokoll</a> ·
  <a href="https://github.com/Magraa/YTNative/releases">Releases</a>
</p>
<p align="center">
  <a href="../../../README.md">English</a> ·
  <a href="../pt-BR/README.md">Português (Brasil)</a> ·
  <a href="../es/README.md">Español</a> ·
  <a href="../fr/README.md">Français</a> ·
  <strong>Deutsch</strong> ·
  <a href="../it/README.md">Italiano</a>
</p>

*Dies ist eine Übersetzung des [englischen Originals](../../../README.md). Bei Abweichungen gilt die englische Fassung.*

Die Suche zeigt Videos und Shorts zusammen, wie bei YouTube. Ein Klick auf ein
Video oder einen Short startet die Wiedergabe in einem nativen Fenster mit
Hardware-Videodekodierung: ohne Browser-Engine, ohne Telemetrie und ohne
Kontozwang. Gebaut mit **Rust, egui und libmpv**.

<p align="center">
  <img src="../../../assets/screenshots/watch.png" width="880" alt="YTNative-Wiedergabeansicht mit Tabs, Player-Steuerung, Warteschlange und Nächste Videos">
</p>

## Vorschau

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/home-shorts.png" alt="Startseite mit Shorts-Regal und Abos"><br>
      <sub>Startseite, Shorts-Regal und lokale Abos</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/shorts.png" alt="Vertikaler Shorts-Player"><br>
      <sub>Endloser vertikaler Shorts-Player</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/profiles.png" alt="Lokale Profile und optionale Kontoanmeldung"><br>
      <sub>Getrennte lokale Profile ohne Konto</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/miniplayer.png" alt="Kompakter Miniplayer über der Startseite"><br>
      <sub>Kompakter Miniplayer und lokales „Für dich“-Ranking</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../../../assets/screenshots/channel-light.png" width="76%" alt="Kanalansicht im hellen Design und auf Portugiesisch"><br>
      <sub>Kanal-Tabs, helles Design und sechs Oberflächensprachen</sub>
    </td>
  </tr>
</table>

*Die Screenshots stammen aus dem integrierten Offline-Demo-Modus (`--demo`).*

## Geschwindigkeit

Vom Öffnen bis zum bewegten Bild, auf einem PC mit Windows 10, vor und nach den
Änderungen von YTNative:

| Was | Vorher | Jetzt |
|---|---:|---:|
| Ein per Link geöffnetes Video | 7–12 s | **3–4 s** |
| Ein in einer Liste angeklickter Short | 8 s | **1 s** |
| Der nächste Short | 12 s | **1 s** |
| Ein bereits abgefragtes Video | 7–12 s | **1 s** |

Den größten Teil der Wartezeit macht das Finden der Streams aus. YTNative nutzt
eine schnellere Abfrage und fragt Videos, die Sie wahrscheinlich als Nächstes
öffnen, schon vor dem Klick ab. [So funktioniert es und so schalten Sie es
ab](user-guide.md#ausführen).

## Was Sie tun können

| Bereich | In YTNative |
|---|---|
| Ansehen | Video im Fenster, Vollbild, Kinomodus, Nur-Audio-Modus (für ein Video oder immer), separates Bild-in-Bild-Fenster, endloser vertikaler Shorts-Player und kompakter Miniplayer |
| Entdecken | Kombinierte Video- und Shorts-Suche mit Filtern, Kanal-Tabs, Playlists und seitenweise geladenen Feeds |
| Die Kontrolle behalten | Untertitel (mit globaler Ein/Aus-Einstellung, Größe und Hintergrund), Kapitel, bearbeitbare Warteschlange, Geschwindigkeit pro Kanal, einstellbarer Videopuffer, Tastaturkürzel, Befehlspalette (`Ctrl+K`) und Desktop-Mediensteuerung |
| Eine Mediathek führen | Getrennte lokale Profile ohne Konto, jedes mit eigenen Empfehlungen, Abos auf dem Gerät, Später ansehen, lokale Playlists, Verlauf/Fortsetzen, History sync (Verlaufssynchronisierung), Import aus Google Takeout und optionale Downloads ohne Anmeldung |
| Lesen und erkunden | Beschreibungen, Kommentare und animierte Anhänge; optionale Transkripte, Vorschaubilder in der Zeitleiste, SponsorBlock und DeArrow |
| Nach Ihrem Geschmack | Sechs Oberflächensprachen (`EN`, `PT-BR`, `ES`, `FR`, `DE`, `IT`), helle/dunkle Designs, eigene Farbpaletten sowie System- oder mitgelieferte Schriften |

Konten sind optional. Die Browsersitzung liegt in der
Windows-Anmeldeinformationsverwaltung, nie in einer Datei. [Mehr über Konten
und gespeicherte Daten](user-guide.md#ihre-mediathek-mit-oder-ohne-konto).

## Installation

Erfordert **Windows 10 oder 11 (64 Bit)**, **OpenGL 2.0+**, **Rust 1.98+**,
**Visual Studio C++-Buildtools**, **Deno** und **libmpv 0.42+** (mit Lua).
Auf der Seite [Releases](https://github.com/Magraa/YTNative/releases) finden Sie
getaggte Versionen, oder bauen Sie direkt aus den Quellen in PowerShell:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

Die [Installationsanleitung](install.md) erläutert jede Voraussetzung, optionale
Werkzeuge (`ffmpeg`), Aktualisierungen und Fehlerbehebung. Code für Linux und
macOS bleibt im Baum erhalten, YTNative wird jedoch unter Windows x86_64 gebaut
und getestet.

## Architektur und Mitwirken

YTNative ist als geschichteter Cargo-Workspace (`crates/ytnative-*`) aufgebaut,
mit isolierter libmpv-FFI in `ytnative-mpv`, `#![deny(unsafe_code)]` in allen
übrigen Crates und datenschutzbereinigten lokalen Protokollen:

- [Architekturübersicht](../../../docs/ARCHITECTURE.md) — Crate-Schichten, Frame-Schleife und Wiedergabe-Pipeline
- [Implementierungsplan](../../../IMPLEMENTATION_PLAN.md) und [Roadmap](../../../ROADMAP.md) — Entwurfsnotizen und offene Punkte
- [Mitwirken](../../../CONTRIBUTING.md), [Verhaltenskodex](../../../CODE_OF_CONDUCT.md) und [Sicherheitsrichtlinie](../../../SECURITY.md)

## Lizenz

YTNative ist freie Software unter **GPL-3.0-only**. Hinweise auf das
Ausgangsprojekt ([YouTFast](https://github.com/bcosta19/youtfast) 0.15.0) und
Drittanbieter stehen in [NOTICE.md](../../../NOTICE.md) und
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative steht in keiner Verbindung zu YouTube oder Google.
