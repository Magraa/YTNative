# Installare YTNative

[Torna alla panoramica](README.md) · [Guida utente](user-guide.md)

[English](../../install.md) · [Português (Brasil)](../pt-BR/install.md) · [Español](../es/install.md) ·
[Français](../fr/install.md) · [Deutsch](../de/install.md) · **Italiano**

*Questa è una traduzione del [documento originale in inglese](../../install.md); in caso di differenze, prevale la versione inglese.*

YTNative si compila dai sorgenti sul tuo PC (controlla la pagina
[GitHub Releases](https://github.com/Magraa/YTNative/releases) per le versioni
etichettate). Richiede Windows 10 o 11 a 64 bit e un driver grafico con OpenGL
2.0 o successivo.

## 1. Installa gli strumenti

In PowerShell, una riga alla volta (salta ciò che hai già):

| Strumento | A cosa serve |
|---|---|
| `winget install Git.Git` | Clona il repository dei sorgenti |
| `winget install Rustlang.Rustup` | Compila il programma |
| `winget install Microsoft.VisualStudio.2022.BuildTools` | Gli strumenti di compilazione C++ di Visual Studio, necessari a Rust |
| `winget install DenoLand.Deno` | Esegue le verifiche di YouTube a cui yt-dlp deve rispondere |
| `winget install Gyan.FFmpeg` | Facoltativo: download oltre 360p |

Serve anche **libmpv 0.42 o successiva**, che riproduce il video. Lo script la
trova da solo se YTNative è già in `dist`, oppure se MSYS2 è installato con il
pacchetto `mingw-w64-ucrt-x86_64-mpv`. Altrimenti aggiungi `-MpvFolder` e la
cartella che contiene `libmpv-2.dll`.

## 2. Compila

Clona il repository, apri PowerShell nella cartella del progetto ed esegui gli
script di configurazione e di yt-dlp:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

`setup-windows.ps1` compila l'app, il che richiede diversi minuti la prima
volta. L'app si trova poi in `dist\YTNative` e `-Shortcut` la aggiunge al menu
Start. `update-yt-dlp.ps1` scarica yt-dlp (24 MB), che trova i flussi dei
video, dalla sua pagina GitHub e lo mette accanto all'app. Fuori dalla
cartella del progetto non cambia nulla, a parte quel collegamento.

Va bene anche un yt-dlp nel `PATH`, come quello di winget, ma trovare un video
richiede circa un secondo in più.

## Aggiornare

Scarica le ultime modifiche (`git pull`) ed esegui di nuovo lo script di
configurazione. Impostazioni e raccolta restano. Tieni aggiornato anche yt-dlp,
perché YouTube cambia spesso:

```powershell
git pull
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

## Rimuovere

Elimina `dist\YTNative` e il collegamento YTNative nel menu Start. Per
eliminare anche raccolta, impostazioni e cache, elimina `%APPDATA%\ytnative` e
`%LOCALAPPDATA%\ytnative`. Gli account collegati si rimuovono nell'app, nella
pagina dell'account.

## Se qualcosa va storto

| Cosa vedi | Cosa fare |
|---|---|
| I video non partono, o un giorno smettono di funzionare | Aggiorna yt-dlp (sopra) e controlla che `deno --version` funzioni in una nuova finestra di PowerShell. Poi riavvia YTNative. |
| Lo script non trova `libmpv-2.dll` | Indica la sua cartella con `-MpvFolder`. |
| Lo script non trova gli strumenti di compilazione C++ | Installali (passaggio 1) scegliendo "Sviluppo di applicazioni desktop con C++". |
| Non appare nessuna finestra, o un messaggio dice che manca OpenGL | Aggiorna il driver grafico. In una macchina virtuale, attiva l'accelerazione 3D. |
| YouTube chiede una verifica | Attendi il conto alla rovescia nell'app. Vedi la [guida utente](user-guide.md#aiuto). |
