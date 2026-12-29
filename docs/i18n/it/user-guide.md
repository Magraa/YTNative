# Guida utente di YTNative

[Torna alla panoramica](README.md) · [Installare YTNative](install.md)

[English](../../user-guide.md) · [Português (Brasil)](../pt-BR/user-guide.md) · [Español](../es/user-guide.md) ·
[Français](../fr/user-guide.md) · [Deutsch](../de/user-guide.md) · **Italiano**

*Questa è una traduzione del [documento originale in inglese](../../user-guide.md); in caso di differenze, prevale la versione inglese.*

## Requisiti

YTNative funziona su Windows 10 e 11. Lo script di installazione mette libmpv
accanto al programma. **yt-dlp** può stare lì o nel `PATH`. **Deno** deve essere
nel `PATH`, e anche **ffmpeg** per i download oltre 360p. I passaggi sono in [Installare
YTNative](install.md). Linux e macOS non sono stati provati. L'accesso tramite
il browser richiede anche `python3` con il modulo `yt_dlp`.

## Avvio

```powershell
ytnative.exe                                   # apre la finestra
ytnative.exe "https://youtu.be/dQw4w9WgXcQ"    # apre un link
ytnative.exe "rust egui"                       # oppure cerca
```

| Tasto | Azione |
|---|---|
| Spazio, K | Riproduci o metti in pausa |
| ←, → | Indietro o avanti di 5 s |
| J, L | Indietro o avanti di 10 s |
| Ctrl+← / → (Option su macOS) | Capitolo precedente / successivo |
| Home, Fine; 0–9 | Inizio / fine; posizione in decine di percentuale |
| ↑, ↓; M | Scorrimento verticale della pagina fuori dal player; volume ±5% nel player; disattiva l'audio (negli Shorts ↑/↓ cambiano video) |
| C; <, >; virgola, punto | Sottotitoli; velocità; fotogramma precedente / successivo in pausa |
| Shift+N, Shift+P | Successivo / precedente nella sorgente di riproduzione |
| I; P; T; Shift+A | Miniplayer; finestra picture-in-picture; modalità cinema; modalità Solo audio |
| F, doppio clic | Schermo intero |
| Ctrl/Cmd+K | Tavolozza dei comandi (viste, azioni del player e della pagina, gruppi di Impostazioni, ricerche recenti e cronologia recente) |
| /; ? | Attiva la ricerca; apri l'aiuto delle scorciatoie |
| Alt+← / →; pulsanti indietro / avanti del mouse | Naviga indietro / avanti (tasti Alt su Linux/Windows) |
| Ctrl/Cmd+R | Aggiorna la pagina corrente |
| Esc | Chiudi un menu/l'aiuto/un conto alla rovescia, esci dallo schermo intero, esci dalla pagina del video o torna indietro |
| Ctrl/Cmd+L, Ctrl/Cmd+F, Tab, F1 | Seleziona la ricerca, attiva un filtro visibile, completa il suggerimento evidenziato, mostra le scorciatoie |
| Cmd+[ / Cmd+] | Indietro / avanti su macOS |
| PageUp / PageDown, Home / End | Scorri per pagina, vai agli estremi senza elenco o lettore |
| Ctrl/Cmd+T, Ctrl/Cmd+Shift+T, Ctrl/Cmd+1–9, Ctrl/Cmd+W | Nuova scheda, riapri ultimo video, scegli per numero, chiudi |
| J / K, ← / → | Righe e colonne. H/L cambiano scheda del canale o colonna nelle altre griglie |
| Ctrl/Cmd+Enter, Q, W, X | Sul video attivo apri scheda, accoda, alterna Guarda più tardi, seleziona |
| S, =, Enter, Shift+Esc | Salta segmento proposto, ripristina velocità, riproduci durante il conto alla rovescia, chiudi miniplayer |

La tavolozza trova anche canali, schede e playlist locali. Senza risultati usa
Ctrl/Cmd+Enter per avviare una ricerca su YouTube. Trascina le schede per
riordinarle o fai clic destro per le opzioni. La riapertura recupera solo il
video nella stessa sessione dell’account con la normale ripresa. Le schede
video aperte (fino a 50) vengono salvate su questo dispositivo e riaperte in
background all’avvio senza riproduzione automatica; sono escluse dai backup.

Tieni premuto Spazio durante la riproduzione per passare temporaneamente a 2×.
Usa la rotella sul volume o a schermo intero. In PiP usa M, frecce, J/L, P per
tornare o Esc per chiudere. Per cancellare cronologia, coda, video nascosti o
velocità per canale serve conferma.

I campi di testo e i menu mantengono i propri tasti. I pulsanti con il focus
gestiscono lo Spazio e un cursore del volume con il focus mantiene i tasti freccia.
Fuori dal player, ↑/↓ scorrono verticalmente la pagina attiva e J/K spostano la
selezione degli elementi (`g`/`G` saltano all'inizio o alla fine). Tieni premuto
sul video per riprodurlo temporaneamente a 2×; al rilascio torna la velocità
precedente senza modificare la velocità salvata. La velocità scelta tramite
`<`/`>` o nel menu **Velocità di riproduzione** del player viene ricordata tra
un video e l'altro e dopo il riavvio; attiva **Ricorda per questo canale** in
quel menu per salvare una velocità per il canale attuale (la velocità del canale
prevale su quella globale, fino a 500 canali, e può essere cancellata in
**Impostazioni → Riproduzione → Velocità di riproduzione per canale**). Le
dirette restano a 1× al bordo dal vivo; se una diretta è indietro rispetto al
bordo, i controlli della velocità e la pressione prolungata 2× restano
disponibili per recuperare e tornano a 1× raggiunto il bordo, senza sovrascrivere
le velocità salvate. Il menu del player offre anche la ripetizione,
dimensione/sfondo dei sottotitoli, la copia di un link con il minutaggio e
l'apertura del video nel browser.

La ricerca usa direttamente l'interfaccia InnerTube di YouTube. **Tutti**
mostra video e Shorts insieme, come su YouTube; **Video** e **Shorts** mostrano
un solo tipo, e **Canali** e **Playlist** hanno i propri risultati. I filtri
dei video includono data, durata, stato della diretta e ordinamento.
Indietro/avanti ripristina pagina, query, filtri, selezione e posizione di
scorrimento. Ogni video aperto dalla pagina del video (un video correlato, il
successivo o il precedente, o la riproduzione automatica) è una pagina a sé:
Indietro torna al video precedente, nella stessa scheda. Esc e il miniplayer
escono dalla pagina del video verso la pagina da cui è stata aperta. Le schede
hanno link al canale, un menu e azioni rapide per Guarda più tardi e per la
coda. La coda si può riordinare o accorciare; il miniplayer è un riquadro video
compatto 16:9 senza bordi nell'angolo in basso a destra (fai clic per tornare
alla pagina del video, o passaci sopra con il mouse per i controlli di
riproduzione/pausa e chiusura), mentre la finestra mobile picture-in-picture
(`P` o il controllo del player) apre una finestra separata con i controlli di
riproduzione/pausa, chiusura e **Riporta il video nella finestra principale**.
Questo comando sposta la riproduzione senza metterla in pausa; se la finestra
principale rimane ridotta a icona, ripristinala manualmente. Su Wayland, l'app
non può tenere la finestra picture-in-picture sopra le altre né portare in
primo piano o ripristinare la finestra principale. Se il compositore supporta
regole per le finestre, usa l'ID `ytnative-pip` per tenerla sopra le altre. La
riproduzione delle playlist continua oltre la pagina caricata inizialmente. La
cronologia del dispositivo permette di filtrare e rimuovere singole voci.

In una finestra larga, Impostazioni elenca i suoi gruppi in un indice accanto a
essi: fai clic su un gruppo per scorrere fino a esso. Una riga con un interruttore
si può cliccare in qualsiasi punto, non solo sull'interruttore.

Impostazioni → Barra laterale sceglie quali pulsanti della barra laterale mostrare e
in che ordine (l'interruttore per nascondere, le frecce per spostare, Ripristina
predefiniti per annullare). Account e Impostazioni non si possono nascondere. Video
a cui hai messo Mi piace compare comunque solo dopo l'accesso; Playlist è disponibile
sia da disconnesso (mostrando le playlist del dispositivo) sia dopo l'accesso.
I tasti numerici da 1 a 9 aprono i pulsanti nell'ordine mostrato dalla barra laterale.

Impostazioni → Riproduzione → Miniplayer durante lo scorrimento mantiene un video
visibile nel miniplayer d'angolo quando scorri oltre per leggere i commenti. È
disattivato per impostazione predefinita. Tornando su riappare il player nella
pagina; un clic sul miniplayer riporta al video in cima alla pagina. Chiudere il
miniplayer mette in pausa la riproduzione.

Impostazioni → Riproduzione → **Titoli della community (DeArrow)** e **Miniature
della community (DeArrow — invia l'ID del video)** sono disattivati per
impostazione predefinita. I titoli della community interrogano `sponsor.ajay.app`
usando solo un prefisso di quattro cifre esadecimali dello SHA-256 dell'ID del
video e mostrano il titolo originale di YouTube passando il puntatore su un
titolo sostituito. Le miniature della community inviano l'ID di ciascun video
direttamente a `dearrow-thumb.ajay.app` e tornano alla miniatura di YouTube se
non disponibili. Tutte le risposte e le miniature DeArrow restano solo in una
cache limitata in memoria e non vengono mai salvate su disco.

Impostazioni → Riproduzione → Buffer video sceglie tra due limiti della cache del
demuxer: **Grande — fino a 60 s (150 / 50 MiB)** (il valore predefinito, che
precarica fino a 60 secondi in anticipo per le connessioni instabili e le ricerche
vicine rapide) e **Piccolo — fino a 30 s (50 / 20 MiB)** (per ridurre l'uso di RAM
e dati quando salti presto i video).
Sono limiti massimi. Il lettore adatta il buffer alla risoluzione e al bitrate
e torna ai limiti scelti per un minuto ogni volta che la riproduzione si blocca.
Fino a due video inattivi restano caricati per cinque minuti. Se la memoria
scarseggia, vengono liberati prima, insieme alle miniature fuori schermo;
tornare a un video liberato richiede più tempo.
La modalità Solo audio (`Shift+A` o il pulsante delle cuffie nei controlli del
player) scarica e decodifica solo la traccia audio (`ba/b` e `vid=no`) del
video corrente e torna al video standard quando apri un altro video o riavvii
l'app. Impostazioni → Riproduzione → **Riproduci sempre solo l'audio**
(disattivato per impostazione predefinita) apre così ogni video e ogni Short;
`Shift+A` o il pulsante riportano allora l'immagine solo per il video
corrente. Una scheda video a cui torni resta come l'hai lasciata, e ogni
profilo ricorda la propria scelta.

Impostazioni → Riproduzione → **Prepara i prossimi video** (attivo per
impostazione predefinita) cerca i video prima che tu li apra, perché trovare i
flussi è la parte più lunga dell'attesa: i prossimi due Shorts, il video
successivo di un elenco in riproduzione, i primi due video e il primo Short di
una ricerca e la scheda sotto il puntatore. Queste richieste avvengono senza
il tuo account, al massimo due alla volta, e si fermano dopo 30 in dieci
minuti che non hai aperto. Si fermano per mezz'ora se YouTube chiede una
verifica. I sottotitoli si caricano a parte quando il video è già in
riproduzione, quindi non lo rallentano.

Impostazioni → Riproduzione → **Sottotitoli** (disattivato per impostazione
predefinita) mostra i sottotitoli in ogni video che li ha nella tua lingua. Se
è disattivato, nessun video parte con i sottotitoli. Il pulsante dei
sottotitoli e `C` cambiano la stessa opzione, e disattivare e riattivare i
sottotitoli non riapre il video.

Impostazioni → Riproduzione → **Salta sponsor (SponsorBlock)** è disattivato per
impostazione predefinita e interroga SponsorBlock (`sponsor.ajay.app`) usando solo le
prime quattro cifre esadecimali dell'hash SHA-256 dell'ID del video. Quando è
attivo, scegli un comportamento per ciascuna delle otto categorie (**Sponsor**,
**Autopromozione**, **Promemoria di interazione**, **Intro**, **Outro**,
**Anteprima**, **Sezione non musicale**, **Riempitivo**): **Salta automaticamente**
(predefinito per sponsor, autopromozione e promemoria di interazione), **Mostra
pulsante per saltare** (predefinito per le altre categorie), **Segna solo sulla
barra di avanzamento** o **Ignora**. I segmenti di silenziamento nelle categorie
impostate su **Salta automaticamente** silenziano automaticamente la riproduzione
all'interno del segmento (se non era già silenziata) e riattivano l'audio all'uscita,
all'arresto, all'apertura di un altro video o al cambio manuale dell'audio.

La pagina del video mostra anche la descrizione (i minutaggi spostano la
riproduzione), i capitoli e i commenti, caricati tramite InnerTube. I capitoli
sono a destra del video, sopra **A seguire**, e l'elenco segue la riproduzione;
in modalità cinema e in una finestra stretta sono sotto la descrizione. Commenti
e risposte mostrano anche gli allegati di immagini e di GIF/WebP animate. Gli
allegati usano la cache limitata delle miniature, vengono decodificati in
background e si animano solo quando sono visibili. Le pagine dei canali hanno
delle schede — video, shorts, dirette, playlist e informazioni — e una ricerca
tra i video del canale stesso.

Le pagine dei canali includono un banner e l'ordinamento dei video. Le playlist
mostrano la copertina, i metadati e l'elemento in riproduzione. Gli Shorts usano
uno spazio verticale con controlli successivo/precedente e navigazione con la
rotella; il successivo entra scorrendo verso l'alto e il precedente verso il
basso. Quando gli Shorts dell'elenco finiscono, seguono quelli proposti da
YouTube, così puoi continuare. I video riservati ai membri mostrano il badge
**Solo per membri** sulle miniature dei video normali (una stella dorata sulle
miniature compatte) e sotto il titolo nella pagina del video quando YouTube
fornisce il badge; le schede degli Shorts e lo scaffale degli Shorts non lo
mostrano. L'interfaccia parte in inglese. Scegli English, Português (Brasil),
Español, Français, Deutsch o Italiano in Impostazioni → Aspetto → Lingua; la
modifica si applica subito e viene mantenuta tra un avvio e l'altro, anche per
le notifiche desktop. Anche le impostazioni più vecchie partono in inglese.
Titoli dei video, commenti e preferenze dei sottotitoli mantengono le proprie
lingue.

La pagina del video può mostrare una trascrizione sincronizzata e ricercabile e le
anteprime delle miniature sulla barra di avanzamento quando YouTube fornisce i
metadati pubblici necessari. Queste richieste facoltative partono su richiesta,
funzionano senza account e usano download limitati. Sottotitoli/storyboard
mancanti o una restrizione a monte possono rendere la funzione non disponibile; la
riproduzione resta affidata a libmpv.

Per anteprime sintetiche dell'interfaccia, compila con `--features demo` ed esegui:

```sh
cargo run --locked --features demo -- --demo --demo-view watch --demo-size 1280x800
cargo run --locked --features demo -- --demo --demo-view home --demo-light
cargo run --locked --features demo -- --demo --demo-view settings --demo-language pt-BR
cargo run --locked --features demo -- --demo --demo-view theater --demo-maximized
```

La modalità demo apre una finestra isolata senza account, file dell'utente, rete,
riproduzione o registrazione multimediale nel desktop. Mostra stati predefiniti,
non ogni interazione con il backend. `--demo-capture target/example.png` cattura
quella finestra e la chiude. `--demo-maximized` avvia l'anteprima a finestra
massimizzata. Nella vista del video, `--demo-aspect 4:3` (anche `16:9` o `21:9`)
adatta l'immagine sintetica a un'altra proporzione; `9:16` usa la variante
verticale. Le viste `watch`, `theater` e `fullscreen` mostrano quei layout. I tasti
di riproduzione seguono le
[scorciatoie pubblicate da YouTube](https://support.google.com/youtube/answer/7631406),
con gli adattamenti per gli elenchi e gli Shorts descritti sopra.

I tasti multimediali e i pannelli del desktop (MPRIS, quindi funziona anche `playerctl`)
controllano la riproduzione, e un secondo avvio passa un link o una ricerca alla
finestra già aperta invece di aprirne un'altra.

## La tua raccolta, con o senza account

**Home** mostra le novità più recenti delle tue iscrizioni — il feed dell'account o
i canali RSS del dispositivo — raggruppate per giorno e paginate: scorri fino in
fondo e ne arrivano altre. Gli Shorts stanno su uno scaffale sopra l'elenco: quelli
dell'account sono indicati da YouTube, quelli dei canali del dispositivo provengono
dalle loro schede Shorts.

Il **filtro del feed** in **Home** e **Iscrizioni** viene eseguito localmente su
questo dispositivo: il pulsante persistente **Nascondi visti** nasconde i video
visti nella Home (incluso lo scaffale Shorts) e dall'attività e dalle anteprime
delle schede in Iscrizioni; i menu delle schede offrono anche **Non mi
interessa** (nasconde fino a 5.000 video, rimuovendo i più vecchi) e **Non
consigliare il canale** (blocca fino a 1.000 canali, rimuovendo i più vecchi),
escludendoli da Home, Iscrizioni e consigli locali. I risultati di ricerca e la
pagina del singolo canale non vengono mai filtrati. Controlla o annulla i video
nascosti (**Cancella**) e i canali bloccati (**Sblocca**) in **Impostazioni →
Cronologia**.

**Senza un account**, YTNative conserva iscrizioni, cronologia delle visualizzazioni
(con il punto in cui hai lasciato ogni video, per riprenderlo), Guarda più tardi e
le playlist locali su questo computer, in `%APPDATA%\ytnative\data\library.json`, e
le sue impostazioni (qualità video, volume, velocità di riproduzione) in
`%APPDATA%\ytnative\config\settings.json`. Crea, rinomina, elimina e riordina le playlist
del dispositivo da **Playlist** (contrassegnate come **Su questo dispositivo** anche
quando hai effettuato l'accesso) e aggiungi o rimuovi video dal menu **Salva**
della pagina di riproduzione o dal menu delle schede video. Il feed della Home
proviene dall'RSS di ogni canale seguito. Porta qui una raccolta esistente da
[Google Takeout](https://takeout.google.com): scegli YouTube e YouTube Music, con
JSON come formato della cronologia, e importa `subscriptions.csv` e
`watch-history.json`. Niente di tutto questo tocca un account Google. Le
importazioni accettano file fino a 64 MiB e 20.000 iscrizioni uniche, e conservano
le 1.000 voci di cronologia uniche più recenti. Analisi e unione avvengono in
background. Se la raccolta cambia durante l'unione, ripeti l'importazione; quelle
modifiche più recenti non vengono mai sostituite da un'istantanea d'importazione
più vecchia.

In **Impostazioni → Cronologia**, **Backup della raccolta** esporta le iscrizioni
del dispositivo, la cronologia delle visualizzazioni (comprese le posizioni di
ripresa) e Guarda più tardi come file JSON versionato (`ytnative-library.json`)
tramite **Esporta raccolta (JSON)**, oppure unisce un backup tramite **Importa
backup** con le stesse regole di unione in background (limite di 64 MiB, fino a
20.000 iscrizioni uniche, le 1.000 voci di cronologia più recenti e 5.000 video
di Guarda più tardi). Account e sessioni non vengono mai esportati. **Esporta
iscrizioni** salva le iscrizioni del dispositivo come file OPML 2.0
(`ytnative-subscriptions.opml`) con l'URL del feed RSS YouTube di ogni canale
tramite **Esporta OPML**.

**History sync** (sincronizzazione della cronologia) in Impostazioni → Cronologia si
applica quando hai effettuato l'accesso:

- **Separate** (separata, il valore predefinito) mantiene separati gli elenchi
  Account e Questo dispositivo.
- **Merged in YTNative** (unita in YTNative) apre Cronologia su **Tutti**, combinando
  entrambi gli elenchi senza video duplicati. **Account** e **Questo dispositivo**
  restano disponibili come filtri. La ricerca filtra l'elenco combinato; le note
  locali di visione continuano a provenire da questo dispositivo. Niente viene
  inviato a YouTube.
- **Merged and sent to YouTube** (unita e inviata a YouTube) segnala inoltre i video
  che iniziano davvero a essere riprodotti qui, dopo due secondi di riproduzione
  attiva, all'account attivo all'inizio della riproduzione. Gli Shorts scorsi
  rapidamente non vengono segnalati. Questo invia a Google rapporti di riproduzione
  dal tuo account; Google può considerarlo un accesso automatizzato. Le segnalazioni
  non riuscite non interrompono la riproduzione. L'elenco dell'account si aggiorna
  alla successiva apertura di Cronologia dopo una segnalazione riuscita.

L'elenco unito mantiene le intestazioni per giorno di YouTube. Poiché la cronologia
dell'account ha etichette per giorno anziché orari di visione esatti, l'ordine tra
le due fonti è un'approssimazione; le etichette di giorno non riconosciute mantengono
l'ordine dell'account. Il pulsante di rimozione è disponibile solo per i video
conservati su questo dispositivo ed elimina solo quella voce locale. La cronologia
dell'account resta in sola lettura per l'eliminazione. Quando hai effettuato
l'accesso e la cronologia dell'account è attiva, la ripresa della riproduzione
e le barre di avanzamento delle schede uniscono l'avanzamento dell'account e
del dispositivo — privilegiando il giorno di visione più recente o, nello
stesso giorno, il completamento e l'avanzamento maggiore — aggiornando la
cronologia dell'account al caricamento delle viste al massimo ogni 5 minuti
senza interrompere la riproduzione. L'impostazione non ha effetto senza accesso.

Un file della raccolta o delle impostazioni illeggibile viene copiato come backup
prima che si possano salvare i valori predefiniti. Un errore di lettura o di backup
interrompe l'avvio invece di sovrascrivere l'originale. I salvataggi alla chiusura
attendono quelli in corso e impediscono che istantanee più vecchie in coda
sostituiscano lo stato finale.

**I profili** tengono separate cose diverse senza alcun account, per esempio
un profilo per studiare e uno per la musica. Creali e rinominali nella pagina
dell'account; passa dall'uno all'altro da lì, dal pulsante rotondo nella barra
superiore o dalla tavolozza dei comandi. Ogni profilo ha le proprie
iscrizioni, cronologia, Guarda più tardi, playlist, video nascosti, canali
bloccati, schede aperte e argomenti di **Per te**. Senza accesso, il suo **Per
te** viene dai video che YouTube indica come correlati a ciò che hai guardato
in quel profilo e dagli argomenti che scegli; più guardi in quel profilo,
meglio si adatta. Anche le scelte **Consigli** e **Riproduci sempre solo
l'audio** appartengono al profilo; le altre impostazioni e i download sono
condivisi. L'account con cui accedi appartiene al profilo in uso, quindi un
profilo può avere anche un proprio account. Un profilo creato dopo l'accesso
continua a usare lo stesso account Google, a meno che tu non lo disattivi
accanto al suo nome; il suo **Per te** parte allora da **Questo profilo
YTNative**. Il backup della raccolta contiene il profilo in uso. Ci possono
essere dieci profili, e rimuoverne uno elimina i suoi elenchi.

**Consigli**, sotto i profili nella pagina dell'account, sceglie da dove viene
il **Per te** del profilo. **Account Google** mostra i consigli di YouTube per
l'account con cui hai effettuato l'accesso; se YouTube non ne ha, YTNative lo
segnala e non mostra un altro elenco al loro posto. **Questo profilo
YTNative** usa solo ciò che hai guardato in questo profilo e i suoi argomenti,
anche dopo l'accesso. Una modifica ricarica subito **Per te** e svuota gli
elenchi **A seguire** che venivano dall'altra scelta. Conta tutto ciò che è
stato guardato nel profilo, anche i video aperti mentre usava **Account
Google**: per ricominciare da zero, crea un nuovo profilo, che può mantenere
lo stesso account. Senza accesso funziona solo **Questo profilo YTNative**. I
Mi piace, le playlist dell'account e la riproduzione con accesso usano
l'account Google con entrambe le scelte.

**Con i tuoi account YouTube**, ogni account ha un nome ed è conservato nel
portachiavi in una voce propria: aggiungine diversi, passa dall'uno all'altro dalla
pagina dell'account o con `a`, e indirizza un accesso tramite browser a un profilo
(`Profile 1`, `Default`, …). Feed, iscrizioni, cronologia, Guarda più tardi, video
a cui hai messo Mi piace e playlist provengono dall'account. YouTube non offre un
accesso per app come questa, quindi YTNative usa la sessione che un browser ha già:

- **Il login del tuo browser**: YTNative legge i cookie di YouTube del browser
  tramite yt-dlp, e li rilegge ogni volta che scadono. Su Windows, Chrome,
  Edge e i browser simili non permettono ad altre app di leggerli. YTNative
  apre allora una finestra separata di quel browser: accedi lì a YouTube,
  attendi che la pagina iniziale di YouTube sia caricata e chiudila. Il
  profilo temporaneo della finestra viene poi eliminato, e le tue finestre del
  browser restano come sono.
- **Un file cookies.txt**: esportato da una finestra anonima, il che tiene fuori la
  sessione del browser stesso.

La sessione vive solo nel portachiavi di sistema (Secret Service, Portachiavi,
Credential Manager), mai in un file o nel log. **Usare un account in questo modo
può essere considerato da Google un accesso automatizzato**: all'account potrebbe
essere chiesto di verificarsi, potrebbe essere disconnesso o sospeso. Un account
secondario è la scelta sicura. L'iscrizione e il Guarda più tardi del dispositivo
agiscono in locale. Valutare un video o modificare una playlist dell'account dalla
pagina del video modifica l'account selezionato, con annullamento se YouTube rifiuta
l'operazione. La sincronizzazione della cronologia può inoltre segnalare a
quell'account le riproduzioni avviate quando scegli esplicitamente **Merged and
sent to YouTube**; il valore predefinito non invia rapporti di riproduzione.

I cambi di account svuotano subito gli elenchi privati e le cache e chiudono i menu
aperti. Le scritture in sospeso terminano nella sessione da cui sono partite prima
del cambio, e le risposte tardive non possono aggiornare l'interfaccia del nuovo
account. Una sessione scaduta o un accesso non riuscito scartano anche le risposte
private dello stesso lotto in sospeso. Nessuna cache del client viene scritta su
disco; solo la voce nel portachiavi dell'account selezionato può ripristinarne la
sessione.

**Rimuovi** disconnette subito l’account attivo e lo mantiene nell’elenco
finché il portachiavi non conferma l’eliminazione della sessione. Se il
portachiavi restituisce un errore, l’account rimane nell’elenco e puoi
selezionare **Rimuovi** di nuovo.

I log usano categorie diagnostiche fisse anziché nomi di account, ID di video,
profili del browser, URL o testi di errore esterni. Questo oscuramento si applica
anche alle dipendenze e a `--verbose` / `RUST_LOG`; un logging più dettagliato non
disattiva la protezione della privacy. I download delle miniature sono condivisi tra
la visualizzazione e la cache su disco, limitati a 4 MiB e quattro milioni di pixel
ciascuno, con al massimo tre tentativi automatici per gli errori temporanei. HTTP 429
rispetta `Retry-After` (secondi o data HTTP); gli errori di accesso rinnovano una volta
per commento la pagina originale dei commenti senza allegare i cookie dell'account
ai download delle immagini. Immagini rimosse, link invariati/scaduti, dati non
supportati e limiti esauriti mostrano un controllo per riprovare. Un elemento della
cache danneggiato può essere sostituito indipendentemente dalle altre immagini.
La cache su disco viene ridotta durante l'uso a 2.000 file e 128 MiB; le risposte
`no-store` vengono conservate solo per la visualizzazione corrente.

Il log è `ytnative.log`, in `%LOCALAPPDATA%\ytnative\data\logs`. `ytnative.log`
ruota in `ytnative.log.1`; ciascuno è limitato a 2 MiB. Questi file coprono
l'intera applicazione, comprese le categorie di errore del download delle
immagini e dei decoder. Non vengono caricati online. Lo stesso oscuramento per
la privacy viene applicato prima di stderr e dei file, anche per la diagnostica
delle dipendenze. `--verbose` aggiunge le categorie della modalità di
animazione in cache/in streaming; non ci sono record di log per singolo
fotogramma. Il logging inizia quando questo binario gestisce la successiva
istanza in esecuzione; ricompilare non aggiorna un processo esistente.

La riproduzione di GIF/WebP nei commenti usa un worker di decodifica e una texture
riutilizzata per ogni allegato visibile, con al massimo due allegati attivi. I
fotogrammi vengono ridotti per rientrare in 320×200 mantenendo le proporzioni. Le
animazioni brevi vengono messe in cache fino a circa 8 MiB; quelle più lunghe
proseguono in sequenza invece di conservare ogni fotogramma alle dimensioni
originali o di rifiutare l'intera clip oltre una soglia di numero di fotogrammi.
Le riserve controllate per fotogrammi, canvas e texture condividono un budget di
64 MiB; la gestione interna di decoder/librerie/driver e la normale cache delle
miniature sono memoria aggiuntiva del processo.
Un fotogramma che richiede più di 200 ms per la decodifica ferma l'ulteriore
decodifica automatica e mantiene un'anteprima; si tratta di un limite di lavoro
osservato, non dell'interruzione di un decoder nativo a metà fotogramma. Le
animazioni fuori dallo schermo vengono liberate, i controlli di pausa fermano le
richieste di fotogrammi e
i conteggi di ripetizione finiti della sorgente vengono rispettati. Gli errori di
decodifica dopo un fotogramma riuscito mantengono quel fotogramma come anteprima.
Blocchi esterni, contenuti rimossi o una sorgente inutilizzabile possono comunque
impedire un'anteprima o la riproduzione.

## Consigli locali

In **Home → Per te**, apri **Impostazioni dei consigli locali**. Fai clic su
qualsiasi chip di **Argomenti** oppure cambia durata, preferenza per i canali o
priorità della classifica per salvare subito e ricaricare automaticamente dopo
una breve pausa. Gli
argomenti selezionati recuperano candidati pubblici da YouTube tramite una
ricerca separata senza accesso — inoltrando a YouTube i filtri di durata e
recentezza scelti — e li alternano alla tua cronologia, così che un solo canale
seguito non oscuri gli argomenti scelti. Solo i primi quattro argomenti predefiniti
selezionati avviano ricerche; gli altri favoriscono solo i titoli o i nomi dei
canali corrispondenti nella classifica locale. Apri **Interessi personalizzati e
termini silenziati** per inserire interessi o termini silenziati separati da
virgole (fino a 300 caratteri per campo) e premi Invio o seleziona **Applica**.
Maiuscole e minuscole sono equivalenti: argomenti selezionati e interessi
personalizzati favoriscono i titoli o i nomi dei canali corrispondenti, e i
termini silenziati nascondono i titoli corrispondenti. Il filtro per durata
esclude i video di durata sconosciuta. La durata filtra solo i video già suggeriti
in base alla cronologia. Scegli un argomento (o attiva la ricerca di interessi
personalizzati) per trovare nuovi video della durata selezionata.

Dopo l’accesso, i consigli di YouTube rimangono la scelta predefinita, e
queste impostazioni sono disattivate perché YouTube sceglie i video. Attiva
**Usa la classifica locale invece dei consigli di YouTube** per applicarle al
feed. È la stessa impostazione di **Consigli** nella pagina dell'account:
cambiandone una cambia anche l'altra. Attiva **Cerca interessi personalizzati
su YouTube senza cronologia di visualizzazione (senza accesso)** per cercare
interessi personalizzati in assenza di una cronologia di visualizzazione
utilizzabile. Attiva separatamente **Cerca interessi personalizzati su YouTube
con cronologia di visualizzazione (senza accesso)** per cercarli quando la
cronologia è utilizzabile. Entrambe le opzioni consentono fino a tre termini
personalizzati entro il limite di cinque ricerche di argomenti per
aggiornamento. I termini silenziati non lasciano mai il dispositivo.

## Avvisi di nuovi caricamenti

Le notifiche di YouTube non hanno un'API, quindi YTNative controlla invece le tue
iscrizioni a intervalli regolari (ogni 15 minuti per impostazione predefinita; 5, 15,
30 o 60 in Impostazioni). La campanella nella barra superiore apre un elenco
scorrevole senza lasciare la pagina corrente; lì puoi controllare di nuovo o
svuotarlo. Aprire la campanella segna gli avvisi correnti come visti, ma li mantiene
visibili durante quella visita.
I video trovati da un controllo mentre l'elenco è aperto vi compaiono e vengono
anch'essi segnati come visti.
La voce Notifiche della barra laterale apre comunque la pagina completa. I nuovi
caricamenti possono anche comparire come notifiche desktop. Sia i controlli sia le
notifiche desktop si possono disattivare in Impostazioni; il primo avvio fa solo
partire il conteggio, così una nuova installazione non ti sommerge di avvisi.

## Carattere dell'interfaccia

Impostazioni → Aspetto → Carattere dell'interfaccia. **Sistema** (il valore
predefinito) disegna YTNative con il carattere dell'interfaccia del tuo desktop:
San Francisco su macOS, Segoe UI su Windows e, su Linux, il carattere che il tuo
desktop è impostato a usare (il carattere dell'interfaccia di GNOME, l'impostazione
di GTK o di KDE), altrimenti quello indicato da `system-ui` di fontconfig.
**Inter** è il carattere incluso in YTNative, uguale su ogni computer. La modifica
si applica subito. Gli altri sistemi di scrittura (arabo, cinese, devanagari, ...)
vengono comunque disegnati con i caratteri installati sul computer.

Su Linux il menu elenca poi i caratteri installati sul computer (quelli che secondo
fontconfig possono disegnare testo in inglese): digita nel campo del menu per
restringere l'elenco e scegline uno per disegnare l'interfaccia con esso. Il testo
in grassetto e medio usa i pesi propri della famiglia, se li ha. Se un carattere
scelto viene poi rimosso, YTNative disegna con Inter e indica quale carattere manca;
scegline un altro nello stesso menu. Windows e macOS offrono solo Sistema e Inter.

Se il carattere di sistema non può essere trovato o letto, YTNative disegna con
Inter e il gruppo Aspetto lo segnala. **Copia i dettagli** copia la versione di
YTNative, il sistema operativo e il carattere che il desktop è impostato a
usare, da incollare dove chiedi aiuto. YTNative non invia nulla da solo. Il
tempo del player mantiene le cifre a larghezza fissa di Inter con entrambe le
scelte, così non tremola durante il conteggio.

## Temi

Impostazioni → Aspetto. **Stile dell'interfaccia** consente di scegliere in
tempo reale tra dodici stili visivi: **Cupertino Quiet** (predefinito),
**Liquid Glass**, **Cinema Minimal**, **Warm Studio**, **Adwaita (GNOME)**,
**Fluent Mica**, **Industrial (Braun)**, **Technical (Tiling)**, **Tactile
Modern**, **Material Tonal**, **Paper** e **Classico** (l'aspetto e i tempi
originali). I temi scuro e chiaro integrati adattano i colori allo stile
scelto, mentre le tavolozze personalizzate mantengono i propri colori e
adottano superfici, elevazione tonale, angoli, bordi, barra fluttuante del
lettore e transizioni dello stile.

**Automatico** è scuro. **Scuro** e **Chiaro** sono i colori propri di
YTNative. Le otto tavolozze condivise (Catppuccin, Nord, Rosé Pine, Tokyo Night
e altre) vengono installate in `%APPDATA%\ytnative\config\themes` al primo avvio come
semplici file JSON che puoi modificare, copiare o eliminare; aggiungi lì le tue
nello stesso formato (una `base` più colori con nome, vedi
[fastframe-theme](https://github.com/crmne/fastframe)).

## Informazioni

Impostazioni → Informazioni mostra la versione di YTNative installata, la
licenza e il changelog incluso. YTNative non si aggiorna da solo: per una
versione più recente, aggiorna questa cartella ed esegui di nuovo lo script di
installazione.

## Download

I download sono disattivati per impostazione predefinita. Apri **Impostazioni →
Download** e attiva **Attiva download**; la prima volta YTNative mostra un
avviso una tantum che ricorda di scaricare solo contenuti che hai il diritto di
conservare (i tuoi caricamenti, video Creative Commons o di pubblico dominio) e
che i termini di YouTube non consentono di scaricare altri contenuti. Facendo
clic su **Ho capito** si attiva la funzione. Disattivarla in seguito mette in
pausa i trasferimenti attivi e in coda senza eliminare i record o i file
salvati.

I download vengono sempre eseguiti senza accesso tramite `yt-dlp` con
`--ignore-config`, quindi i cookie dell’account e le configurazioni esterne di
`yt-dlp` non vengono mai utilizzati.

- **Avviare un download**: fai clic su **Scarica** accanto a **Salva** nella
  pagina di riproduzione per scegliere un formato (**Migliore fino a 1080p**,
  **Migliore fino a 720p**, **Migliore fino a 480p**, **360p (file singolo)** o
  **Solo audio**), oppure scegli **Scarica** dal menu contestuale di una scheda
  video (usa la **Qualità predefinita**). Puoi anche eseguire **Scarica questo
  video** dalla tavolozza dei comandi.
- **Download in blocco**: le playlist, **Guarda più tardi** e la scheda
  **Video** di un canale mostrano **Scarica tutto (N)** quando i download sono
  attivi; vengono saltati i video già scaricati o in coda e ogni blocco è
  limitato a 200 video previa conferma.
- **Selezione multipla negli elenchi di video**: gli elenchi di video (risultati
  di ricerca, playlist, scheda **Video** di un canale, **Guarda più tardi**,
  **Mi piace**, **Cronologia**, **Home** e **Iscrizioni**) offrono il pulsante
  **Seleziona**. In modalità selezione le schede mostrano caselle di controllo
  invece di aprire il video: un clic alterna una scheda, Maiusc+clic seleziona
  un intervallo, `Ctrl+A` (`Cmd+A` su macOS) seleziona tutte le righe caricate ed
  `Esc` esce dalla modalità selezione. La barra superiore di selezione offre
  **Scarica** (quando i download sono attivi, con la stessa finestra di conferma
  fino a 200 video), **Aggiungi alla coda**, **Guarda più tardi** e **Cancella**.
- **ffmpeg**: l’unione di flussi video e audio separati (480p, 720p e 1080p,
  salvati in MP4 quando i flussi lo consentono o altrimenti in MKV) richiede
  `ffmpeg` nel `PATH`. YTNative verifica `yt-dlp` e `ffmpeg` in **Impostazioni →
  Download → Strumenti richiesti**. Se manca `ffmpeg`, sono disponibili solo
  **360p (file singolo)** e **Solo audio**.
- **Sottotitoli e capitoli**: quando `ffmpeg` è disponibile, YTNative incorpora
  automaticamente i capitoli del video. Attivare **Salva sottotitoli**
  (disattivato per impostazione predefinita in **Impostazioni → Download**)
  scarica anche i sottotitoli nelle lingue del lettore e nella traccia
  originale: con `ffmpeg` vengono incorporati nel file video; senza `ffmpeg`
  vengono salvati accanto al video come file `.vtt`, caricati automaticamente
  durante la riproduzione offline ed eliminati insieme al video scegliendo
  **Elimina file**.
- **Coda e limiti**: YTNative gestisce i **Download simultanei** (1 predefinito,
  configurabile 1–3), distanzia gli avvii consecutivi di 2–6 secondi e condivide
  la pausa delle richieste YouTube. **Limite di velocità** (**Disattivato** per
  impostazione predefinita, oppure **1 MB/s**, **2 MB/s**, **5 MB/s**, **10
  MB/s** in **Impostazioni → Download**) limita la banda totale divisa tra i
  download simultanei e si applica ai download avviati in seguito. Se YouTube
  limita le richieste, i trasferimenti entrano in **In attesa di YouTube** e
  riprendono appena il circuito è pronto (oppure fai clic su **Riprova ora**
  dopo l’attesa). I download in coda riprendono automaticamente al riavvio;
  quelli in pausa mantengono i file parziali fino alla ripresa, mentre
  l’annullamento elimina i file parziali. **Notifica al termine** (attivo per
  impostazione predefinita) mostra una notifica desktop al completamento di ogni
  download.
- **Indicatore e pagina Download**: la barra superiore mostra un indicatore con
  anello di avanzamento, contatore attivo, stato di avviso in attesa di YouTube
  e punto di completamento. Facendo clic si apre un menu compatto (fino a 5
  elementi) con **Metti tutto in pausa** / **Riprendi tutto** e **Vedi tutti i
  download**. La pagina **Download** (presente anche nella barra laterale quando
  attiva e nella tavolozza dei comandi) raggruppa gli elementi in **In
  scaricamento**, **In coda**, **In pausa**, **Completati**, **Non riusciti** ed
  **Eliminazione dei file…**, con azioni per **Pausa**, **Riprendi**, **Rimuovi**, **Riprova**, **Guarda**,
  **Mostra nella cartella**, **Rimuovi dall’elenco** o **Elimina file**. Gli
  elementi in coda possono essere riordinati con **Sposta su**, **Sposta giù**,
  **Sposta in cima** o tramite trascinamento, senza influire sui trasferimenti
  attivi.
  **Rimuovi dall’elenco** conserva i file di un download completato.
  **Elimina file** elimina il video o l’audio, i sottotitoli salvati e la
  miniatura. **Rimuovi** su un download incompleto lo interrompe ed elimina
  i file parziali e quelli già salvati. **Pulisci completati** chiede di
  confermare il numero di download da eliminare. Ogni elemento resta
  nell’elenco finché i suoi file non vengono eliminati. Se l’eliminazione
  fallisce, puoi riprovare dallo stesso elemento.
- **Riproduzione offline**: aprire un video scaricato da qualsiasi punto
  dell’app riproduce direttamente il file locale senza `yt-dlp` né richieste di
  rete (il menu qualità del lettore viene nascosto per i file locali). Offline,
  la pagina di riproduzione mostra i metadati salvati (descrizione, capitoli,
  data e visualizzazioni) con la nota **Offline: visualizzazione dei dettagli
  salvati**, e le miniature usano la copia locale salvata.
- **Dove vanno i file**: i file multimediali vengono salvati per impostazione
  predefinita nella cartella Video del sistema sotto `YTNative` (modificabile in
  **Impostazioni → Download → Cartella download**). I record della coda (fino a
  500 voci) sono salvati in `downloads.json`, le miniature in
  `<data>/downloads/thumbnails/` e i file parziali in corso in
  `<cache>/downloads/partial/<id>/`.

## Aiuto

Se YouTube limita le richieste o ti chiede di dimostrare che non sei un bot,
YTNative mette in pausa le nuove richieste a YouTube per evitare un blocco più
lungo. L'avviso mostra quanto tempo manca. **Riprova** e **Carica altro** sono
disattivati se richiedono di contattare YouTube, ma puoi visualizzare le righe
già caricate. Al termine del conto alla rovescia, riprova la riproduzione o il
caricamento di un elenco, apri un video o invia una ricerca: una sola richiesta
verificherà se YouTube è tornato ad accettarle. Le richieste in background
riprendono solo dopo una verifica riuscita. L'attesa inizia da due minuti e si
allunga se YouTube continua a rifiutare la verifica.

Aspettare dà a YouTube il tempo di rimuovere il limite temporaneo. Se anche il
tentativo successivo viene bloccato, usare un'altra rete può aiutare: il limite
può riguardare un indirizzo IP pubblico condiviso. Cambiare rete non salta il
conto alla rovescia dell'app.

Quando hai effettuato l'accesso e YouTube richiede una verifica anti-bot
durante la riproduzione da disconnesso, YTNative riprova quel video una volta
con la tua sessione senza mettere in pausa l'app e continua a usarla per la
riproduzione per 30 minuti prima di riprovare da disconnesso. Per questo, le
dirette richiedono un account letto dal browser. Se non hai effettuato
l'accesso, l'errore offre **Accedi**. L'uso da disconnesso e i download non
leggono mai i cookie del browser.

Se anche la riproduzione con il tuo account non riesce, il player dice perché.
Quando il tuo accesso è incompleto o scaduto, offre **Accedi**, e un account
aggiunto da una finestra di accesso offre **Accedi di nuovo** nella pagina
degli account. Se YouTube richiede una verifica anti-bot anche per l'account,
attendi prima di riprovare: ogni nuovo tentativo interroga di nuovo YouTube.

YouTube rifiuta i flussi di un video per qualche secondo dopo averli forniti
(fino al loro orario `available_at`). libmpv 0.42+ (con Lua) attende
quell'orario; con una libmpv precedente, YTNative riprova ad aprire il flusso
rifiutato dopo 0, 1, 3 e 7 secondi, quindi un video può partire qualche secondo
più tardi che con la 0.42.

Se la riproduzione mostra **"Impossibile riprodurre questo video. Il player non
ha identificato la causa. Prova a riaprire il video."**, il flusso era ancora
rifiutato dopo circa 11 secondi di tentativi, oppure qualcos'altro non ha
funzionato: segui i
[passaggi di risoluzione dei problemi dell'installazione](install.md#se-qualcosa-va-storto).

Leggi [CONTRIBUTING.md](../../../CONTRIBUTING.md) per le segnalazioni di bug e
[SECURITY.md](../../../SECURITY.md) per i problemi privati di account/sicurezza.
