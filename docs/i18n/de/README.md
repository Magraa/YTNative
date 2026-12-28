<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="YTNative-Symbol">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Eine schnelle, native YouTube-App für Windows.</strong></p>
<p align="center">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
</p>
<p align="center">
  <a href="user-guide.md">Benutzerhandbuch</a> ·
  <a href="../../../FEATURES.md">Funktionen</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="../../../CHANGELOG.md">Änderungsprotokoll</a>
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

Die Suche zeigt Videos und Shorts zusammen, wie bei YouTube. Ein Klick, und das
Video läuft in einem nativen Fenster mit Hardware-Videodekodierung: ohne
Browser-Engine, ohne Telemetrie, ohne Kontozwang. Gebaut mit **Rust, egui und
libmpv**.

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

## Installation

Installieren Sie Rust, die C++-Buildtools von Visual Studio und Deno und führen
Sie diese Befehle im Projektordner aus:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

Die [Installationsanleitung](install.md) enthält alle Schritte.

## Was Sie tun können

| Funktion | In YTNative |
|---|---|
| Ansehen | Video im Fenster, Vollbild, Kinomodus, Nur-Audio-Modus und ein kompakter Miniplayer |
| Entdecken | Suchfilter, Kanal-Tabs, Playlists, Shorts und seitenweise geladene Feeds |
| Die Kontrolle behalten | Untertitel, Kapitel, bearbeitbare Warteschlange, einstellbarer Videopuffer, Tastaturkürzel und Desktop-Mediensteuerung |
| Eine Mediathek führen | Abos auf dem Gerät, Später ansehen, Verlauf/Fortsetzen, History sync (Verlaufssynchronisierung) und Import aus Google Takeout |
| Lesen und erkunden | Beschreibungen, Kommentare und Anhänge; optionale Transkripte und Vorschaubilder in der Zeitleiste |
| Nach Ihrem Geschmack | Sechs Oberflächensprachen (EN, PT-BR, ES, FR, DE, IT), helle/dunkle Designs und Farbpaletten |

Konten sind optional. Die Browsersitzung liegt in der
Windows-Anmeldeinformationsverwaltung, nie in einer Datei. [Mehr über Konten
und gespeicherte Daten](user-guide.md#ihre-mediathek-mit-oder-ohne-konto).

## Lizenz

YTNative ist freie Software unter GPL-3.0-only. Urheber und Hinweise stehen in
[NOTICE.md](../../../NOTICE.md) und
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative steht in keiner Verbindung zu YouTube oder Google.
