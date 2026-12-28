# YTNative installieren

[Zurück zur Übersicht](README.md) · [Benutzerhandbuch](user-guide.md)

[English](../../install.md) · [Português (Brasil)](../pt-BR/install.md) · [Español](../es/install.md) ·
[Français](../fr/install.md) · **Deutsch** · [Italiano](../it/install.md)

*Dies ist eine Übersetzung des [englischen Originals](../../install.md). Bei Abweichungen gilt die englische Fassung.*

YTNative wird auf Ihrem eigenen PC aus den Quellen gebaut (auf der Seite
[GitHub Releases](https://github.com/Magraa/YTNative/releases) finden Sie die
getaggten Versionen). Es benötigt Windows 10 oder 11 mit 64 Bit und einen
Grafiktreiber mit OpenGL 2.0 oder neuer.

## 1. Werkzeuge installieren

In PowerShell, eine Zeile nach der anderen (überspringen Sie, was Sie schon haben):

| Werkzeug | Wofür |
|---|---|
| `winget install Git.Git` | Klont das Quellcode-Repository |
| `winget install Rustlang.Rustup` | Baut das Programm |
| `winget install Microsoft.VisualStudio.2022.BuildTools` | Die C++-Buildtools von Visual Studio, die Rust benötigt |
| `winget install DenoLand.Deno` | Führt die YouTube-Prüfungen aus, die yt-dlp beantworten muss |
| `winget install Gyan.FFmpeg` | Optional: Downloads über 360p |

Außerdem brauchen Sie **libmpv 0.42 oder neuer** für die Wiedergabe. Das Skript
findet es selbst, wenn YTNative schon in `dist` liegt oder MSYS2 mit dem Paket
`mingw-w64-ucrt-x86_64-mpv`. Andernfalls ergänzen Sie `-MpvFolder` und den
Ordner mit `libmpv-2.dll`.

## 2. Bauen

Klonen Sie das Repository, öffnen Sie PowerShell im Projektordner und führen
Sie die Einrichtungs- und yt-dlp-Skripte aus:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

`setup-windows.ps1` baut die App, was beim ersten Mal mehrere Minuten dauert.
Sie liegt danach in `dist\YTNative`, und `-Shortcut` fügt sie dem Startmenü
hinzu. `update-yt-dlp.ps1` lädt yt-dlp (24 MB), das die Streams der Videos
findet, von seiner GitHub-Seite herunter und legt es neben die App. Außerhalb
des Projektordners ändert sich nichts außer dieser Verknüpfung.

Ein yt-dlp im `PATH`, etwa das von winget, funktioniert auch, braucht aber etwa
eine Sekunde länger, um ein Video zu finden.

## Aktualisieren

Holen Sie die neuesten Änderungen (`git pull`) und führen Sie das
Einrichtungsskript erneut aus. Einstellungen und Mediathek bleiben erhalten.
Halten Sie auch yt-dlp aktuell, denn YouTube ändert sich oft:

```powershell
git pull
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

## Entfernen

Löschen Sie `dist\YTNative` und die YTNative-Verknüpfung im Startmenü. Um auch
Mediathek, Einstellungen und Cache zu löschen, löschen Sie `%APPDATA%\ytnative`
und `%LOCALAPPDATA%\ytnative`. Angemeldete Konten entfernen Sie in der App auf
der Kontoseite.

## Wenn etwas schiefgeht

| Was Sie sehen | Was hilft |
|---|---|
| Videos werden nicht abgespielt oder funktionieren eines Tages nicht mehr | Aktualisieren Sie yt-dlp (oben) und prüfen Sie, ob `deno --version` in einem neuen PowerShell-Fenster funktioniert. Starten Sie YTNative danach neu. |
| Das Skript findet keine `libmpv-2.dll` | Geben Sie den Ordner mit `-MpvFolder` an. |
| Das Skript findet keine C++-Buildtools | Installieren Sie sie (Schritt 1) und wählen Sie „Desktopentwicklung mit C++“. |
| Kein Fenster erscheint, oder es heißt, OpenGL fehle | Aktualisieren Sie den Grafiktreiber. Aktivieren Sie in einer virtuellen Maschine die 3D-Beschleunigung. |
| YouTube verlangt eine Überprüfung | Warten Sie den Countdown in der App ab. Siehe das [Benutzerhandbuch](user-guide.md#hilfe). |
