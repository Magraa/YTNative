<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Icona di YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Un'app YouTube nativa e veloce per Windows.</strong></p>
<p align="center">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
</p>
<p align="center">
  <a href="user-guide.md">Guida utente</a> ·
  <a href="../../../FEATURES.md">Funzioni</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Piano</a> ·
  <a href="../../../CHANGELOG.md">Changelog</a>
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

La ricerca mostra video e Shorts insieme, come su YouTube. Fai clic su uno e
viene riprodotto in una finestra nativa con decodifica video hardware: niente
motore di browser, niente telemetria, nessun account necessario. Realizzato con
**Rust, egui e libmpv**.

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

## Installazione

Installa Rust, gli strumenti di compilazione C++ di Visual Studio e Deno, poi
esegui questi comandi nella cartella del progetto:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

La [guida di installazione](install.md) contiene tutti i passaggi.

## Cosa puoi fare

| Funzionalità | In YTNative |
|---|---|
| Guardare | Video nella finestra, schermo intero, modalità cinema, modalità Solo audio e un miniplayer compatto |
| Scoprire | Filtri di ricerca, schede del canale, playlist, Shorts e feed paginati |
| Avere il controllo | Sottotitoli, capitoli, modifica della coda, buffer video configurabile, scorciatoie da tastiera e controlli multimediali del desktop |
| Gestire una raccolta | Iscrizioni sul dispositivo, Guarda più tardi, cronologia/ripresa, History sync (sincronizzazione della cronologia) e importazione da Google Takeout |
| Leggere ed esplorare | Descrizioni, commenti e allegati; trascrizioni e anteprime sulla barra di avanzamento facoltative |
| Renderlo tuo | Sei lingue dell'interfaccia (EN, PT-BR, ES, FR, DE, IT), temi chiaro/scuro e tavolozze |

Gli account sono facoltativi. La sessione del browser resta in Gestione
credenziali di Windows, mai in un file. [Informazioni su account e dati
salvati](user-guide.md#la-tua-raccolta-con-o-senza-account).

## Licenza

YTNative è software libero sotto GPL-3.0-only. I crediti e gli avvisi sono in
[NOTICE.md](../../../NOTICE.md) e
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative non è affiliato a YouTube o Google.
