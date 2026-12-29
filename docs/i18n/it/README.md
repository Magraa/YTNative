<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Icona di YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Un'app YouTube nativa e veloce per Windows.</strong></p>
<p align="center">
  <a href="https://github.com/Magraa/YTNative/releases"><img src="https://img.shields.io/github/v/tag/Magraa/YTNative?label=release&color=6d28d9" alt="Release"></a>
  <a href="https://github.com/Magraa/YTNative/actions/workflows/ci.yml"><img src="https://github.com/Magraa/YTNative/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x86__64-0078D4?logo=windows" alt="Platform: Windows x86_64">
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
</p>
<p align="center">
  <a href="user-guide.md">Guida utente</a> ·
  <a href="install.md">Installa</a> ·
  <a href="../../../FEATURES.md">Funzioni</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Piano</a> ·
  <a href="../../../CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/Magraa/YTNative/releases">Rilasci</a>
</p>
<p align="center">
  <a href="../../../README.md">English</a> ·
  <a href="../pt-BR/README.md">Português (Brasil)</a> ·
  <a href="../es/README.md">Español</a> ·
  <a href="../fr/README.md">Français</a> ·
  <a href="../de/README.md">Deutsch</a> ·
  <strong>Italiano</strong>
</p>

*Questa è una traduzione del [documento originale in inglese](../../../README.md); in caso di differenze, prevale la versione inglese.*

La ricerca mostra video e Shorts insieme, come su YouTube. Fai clic su un video
o uno Short e viene riprodotto in una finestra nativa con decodifica video
hardware: niente motore di browser, niente telemetria e nessun account
necessario. Realizzato con **Rust, egui e libmpv**.

<p align="center">
  <img src="../../../assets/screenshots/watch.png" width="880" alt="Vista di riproduzione di YTNative con schede, controlli del lettore, coda e In coda">
</p>

## Anteprima

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/home-shorts.png" alt="Home con sezione Shorts e iscrizioni"><br>
      <sub>Home, sezione Shorts e iscrizioni locali</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/shorts.png" alt="Lettore verticale per Shorts"><br>
      <sub>Lettore verticale continuo per Shorts</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/profiles.png" alt="Profili locali e accesso facoltativo"><br>
      <sub>Profili locali separati senza account</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/miniplayer.png" alt="Miniplayer compatto sopra la Home"><br>
      <sub>Miniplayer compatto e classifica Per te su questo dispositivo</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../../../assets/screenshots/channel-light.png" width="76%" alt="Pagina del canale con tema chiaro e in portoghese"><br>
      <sub>Schede del canale, tema chiaro e sei lingue dell'interfaccia</sub>
    </td>
  </tr>
</table>

*Schermate acquisite tramite la modalità demo offline integrata (`--demo`).*

## Velocità

Dall'apertura all'immagine in movimento, su un PC con Windows 10, prima e dopo
le modifiche di YTNative:

| Cosa | Prima | Ora |
|---|---:|---:|
| Un video aperto da un link | 7–12 s | **3–4 s** |
| Uno Short scelto in un elenco | 8 s | **1 s** |
| Lo Short successivo | 12 s | **1 s** |
| Un video già cercato in anticipo | 7–12 s | **1 s** |

La maggior parte dell'attesa serve a trovare i flussi del video. YTNative usa
una ricerca più veloce e cerca prima del clic i video che probabilmente
aprirai. [Come funziona e come disattivarlo](user-guide.md#avvio).

## Cosa puoi fare

| Area | In YTNative |
|---|---|
| Guardare | Video nella finestra, schermo intero, modalità cinema, modalità Solo audio (per un video o sempre), finestra picture-in-picture separata, Shorts verticali continui e un miniplayer compatto |
| Scoprire | Ricerca combinata di video e Shorts con filtri, schede del canale, playlist e feed paginati |
| Avere il controllo | Sottotitoli (con impostazione globale attiva/disattiva, dimensione e sfondo), capitoli, modifica della coda, velocità per canale, buffer video configurabile, scorciatoie da tastiera, tavolozza dei comandi (`Ctrl+K`) e controlli multimediali del desktop |
| Gestire una raccolta | Profili locali separati senza account, ognuno con i propri consigli, iscrizioni sul dispositivo, Guarda più tardi, playlist locali, cronologia/ripresa, History sync (sincronizzazione della cronologia), importazione da Google Takeout e download facoltativi senza accesso |
| Leggere ed esplorare | Descrizioni, commenti e allegati animati; trascrizioni, anteprime sulla barra di avanzamento, SponsorBlock e DeArrow facoltativi |
| Renderlo tuo | Sei lingue dell'interfaccia (`EN`, `PT-BR`, `ES`, `FR`, `DE`, `IT`), temi chiaro/scuro, tavolozze personalizzate e caratteri di sistema o inclusi |

Gli account sono facoltativi. La sessione del browser resta in Gestione
credenziali di Windows, mai in un file. [Informazioni su account e dati
salvati](user-guide.md#la-tua-raccolta-con-o-senza-account).

## Installazione

Richiede **Windows 10 o 11 a 64 bit**, **OpenGL 2.0+**, **Rust 1.98+**,
**strumenti di compilazione C++ di Visual Studio**, **Deno** e **libmpv 0.42+**
(con Lua). Consulta la pagina dei
[Rilasci](https://github.com/Magraa/YTNative/releases) per le versioni
etichettate, oppure compila direttamente dal sorgente in PowerShell:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

La [guida di installazione](install.md) illustra ogni prerequisito, gli
strumenti facoltativi (`ffmpeg`), gli aggiornamenti e la risoluzione dei
problemi. Il codice per Linux e macOS è mantenuto nel repository, ma YTNative è
compilato e testato su Windows x86_64.

## Architettura e contributi

YTNative è organizzato come un workspace Cargo a livelli (`crates/ytnative-*`)
con l'FFI di libmpv isolata in `ytnative-mpv`, `#![deny(unsafe_code)]` in tutti
gli altri crate e log locali con oscuramento dei dati privati:

- [Panoramica dell'architettura](../../../docs/ARCHITECTURE.md) — livelli dei crate, ciclo dei frame e pipeline di riproduzione
- [Piano di implementazione](../../../IMPLEMENTATION_PLAN.md) e [Roadmap](../../../ROADMAP.md) — note di progetto e attività future
- [Contribuire](../../../CONTRIBUTING.md), [Codice di condotta](../../../CODE_OF_CONDUCT.md) e [Politica di sicurezza](../../../SECURITY.md)

## Licenza

YTNative è software libero sotto **GPL-3.0-only**. I crediti al progetto di
partenza ([YouTFast](https://github.com/bcosta19/youtfast) 0.15.0) e gli avvisi
di terze parti si trovano in [NOTICE.md](../../../NOTICE.md) e
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative non è affiliato a YouTube o Google.
