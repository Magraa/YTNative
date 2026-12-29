# Guide d'utilisation de YTNative

[Retour à la présentation](README.md) · [Installer YTNative](install.md)

[English](../../user-guide.md) · [Português (Brasil)](../pt-BR/user-guide.md) · [Español](../es/user-guide.md) ·
**Français** · [Deutsch](../de/user-guide.md) · [Italiano](../it/user-guide.md)

*Ceci est une traduction du [document original en anglais](../../user-guide.md) ; en cas de divergence, la version anglaise fait foi.*

## Prérequis

YTNative fonctionne sous Windows 10 et 11. Le script d'installation place
libmpv à côté du programme. **yt-dlp** peut s'y trouver aussi, ou être dans le
`PATH`. **Deno** doit être dans le `PATH`, ainsi que **ffmpeg** pour les
téléchargements au-delà de 360p. Les
étapes sont dans [Installer YTNative](install.md). Linux et macOS n'ont pas été
testés. La connexion avec votre navigateur demande aussi `python3` avec le
module `yt_dlp`.

## Lancement

```powershell
ytnative.exe                                   # ouvre la fenêtre
ytnative.exe "https://youtu.be/dQw4w9WgXcQ"    # ouvre un lien
ytnative.exe "rust egui"                       # ou recherche
```

| Touche | Action |
|---|---|
| Espace, K | Lecture ou pause |
| ←, → | Reculer ou avancer de 5 s |
| J, L | Reculer ou avancer de 10 s |
| Ctrl+← / → (Option sur macOS) | Chapitre précédent / suivant |
| Origine, Fin ; 0–9 | Début / fin ; position par dizaines de pour cent |
| ↑, ↓ ; M | Défilement vertical de la page hors du lecteur ; volume ±5 % dans le lecteur ; couper le son (les Shorts utilisent ↑/↓ pour changer de vidéo) |
| C ; <, > ; virgule, point | Sous-titres ; vitesse ; image précédente / suivante en pause |
| Maj+N, Maj+P | Suivant / précédent dans la source de lecture |
| I ; P ; T ; Maj+A | Mini-lecteur ; fenêtre d'incrustation vidéo ; mode cinéma ; mode audio seul |
| F, double-clic | Plein écran |
| Ctrl/Cmd+K | Palette de commandes (vues, actions du lecteur et de la page, groupes de Paramètres, recherches récentes et historique récent) |
| / ; ? | Activer la recherche ; ouvrir l'aide des raccourcis |
| Alt+← / → ; boutons précédent / suivant de la souris | Naviguer en arrière / en avant (touches Alt sous Linux/Windows) |
| Ctrl/Cmd+R | Actualiser la page actuelle |
| Échap | Fermer un menu, l'aide ou un compte à rebours, quitter le plein écran, quitter la page de la vidéo ou revenir en arrière |
| Ctrl/Cmd+L, Ctrl/Cmd+F, Tab, F1 | Sélectionner la recherche, activer un filtre visible, compléter la suggestion en surbrillance, afficher les raccourcis |
| Cmd+[ / Cmd+] | Retour / suivant sur macOS |
| PageUp / PageDown, Home / End | Défiler par page, atteindre les extrémités sans liste ni lecteur |
| Ctrl/Cmd+T, Ctrl/Cmd+Shift+T, Ctrl/Cmd+1–9, Ctrl/Cmd+W | Nouvel onglet, rouvrir la dernière vidéo, choisir par numéro, fermer |
| J / K, ← / → | Lignes et colonnes. H/L changent d’onglet de chaîne ou de colonne ailleurs |
| Ctrl/Cmd+Enter, Q, W, X | Sur la vidéo ciblée, ouvrir un onglet, ajouter à la file, basculer À regarder plus tard, sélectionner |
| S, =, Enter, Shift+Esc | Passer le segment proposé, rétablir la vitesse, lire pendant le décompte, fermer le mini-lecteur |

La palette trouve aussi les chaînes, onglets et playlists locales. Sans
résultat, utilisez Ctrl/Cmd+Enter pour lancer une recherche sur YouTube. Faites
glisser les onglets pour les réordonner ou faites un clic droit pour les
options. La réouverture restaure uniquement la vidéo dans la même session du
compte avec la reprise habituelle. Les onglets vidéo ouverts (jusqu’à 50) sont
enregistrés sur cet appareil et rouverts en arrière-plan au lancement, sans
lecture automatique ; ils sont exclus des sauvegardes.

Maintenez Espace pendant la lecture pour passer temporairement à 2×. Utilisez
la molette sur le volume ou en plein écran. En PiP, utilisez M, les flèches,
J/L, P pour revenir ou Esc pour fermer. Effacer l’historique, la file, les
vidéos masquées ou les vitesses par chaîne demande confirmation.

Les champs de texte et les menus conservent leurs propres touches. Les boutons
ayant le focus gèrent Espace, et un curseur de volume ayant le focus conserve
ses touches fléchées. Hors du lecteur, ↑/↓ font défiler verticalement la page
active et J/K déplacent la sélection d'élément (`g`/`G` vont en haut ou en
bas). Maintenez le clic sur la vidéo pour la lire temporairement à 2× ;
relâcher rétablit la vitesse précédente sans modifier la vitesse enregistrée. La
vitesse choisie avec `<`/`>` ou dans le menu **Vitesse de lecture** du lecteur
est mémorisée entre les vidéos et les redémarrages ; activez **Mémoriser pour
cette chaîne** dans ce menu pour enregistrer une vitesse pour la chaîne en
cours (la vitesse de la chaîne prévaut sur la vitesse globale, jusqu'à 500
chaînes, et peut être effacée dans **Paramètres → Lecture → Vitesses de lecture
par chaîne**). Les directs au bord du direct restent à 1× ; si un direct est en
retrait par rapport au bord, les commandes de vitesse et l'appui long 2× restent
disponibles pour le rattraper et reviennent à 1× au bord du direct, sans écraser
les vitesses enregistrées. Le menu du lecteur propose aussi la lecture en
boucle, la taille et l'arrière-plan des sous-titres, la copie d'un lien avec le
minutage et l'ouverture de la vidéo dans un navigateur.

La recherche utilise directement l'interface InnerTube de YouTube. **Tout**
affiche les vidéos et les Shorts ensemble, comme sur YouTube ; **Vidéos** et
**Shorts** n'affichent qu'un type, et **Chaînes** et **Playlists** ont leurs
propres résultats. Les filtres vidéo portent sur la date, la durée, le direct
et le tri. Précédent/suivant restaure la page, la requête, les filtres, la
sélection et la position de défilement. Chaque vidéo ouverte depuis la page de
la vidéo (une vidéo similaire, la suivante ou la précédente, ou la lecture
automatique) est une page à part entière : Précédent revient à la vidéo
précédente, dans le même onglet. Échap et le mini-lecteur quittent la page de
la vidéo pour la page d'où elle a été ouverte. Les vignettes comportent des
liens vers la chaîne, un menu et des actions rapides À regarder plus tard/file
d'attente. La file d'attente peut être réordonnée ou réduite ; le mini-lecteur
est une petite fenêtre vidéo 16:9 sans bordure dans le coin inférieur droit
(cliquez pour revenir à la page de la vidéo, ou survolez-la pour afficher les
commandes lecture/pause et fermer), tandis que la fenêtre flottante
d'incrustation vidéo (`P` ou le bouton du lecteur) ouvre une fenêtre séparée
avec des commandes de lecture/pause, de fermeture et **Renvoyer la vidéo vers
la fenêtre principale**. Cette commande renvoie la lecture sans la mettre en
pause ; si la fenêtre principale reste réduite, restaurez-la manuellement. Sous
Wayland, l'application ne peut ni maintenir l'incrustation au-dessus des autres
fenêtres ni remettre au premier plan ou restaurer la fenêtre principale. Si
votre compositeur accepte les règles de fenêtres, utilisez l'identifiant
`ytnative-pip` pour garder l'incrustation au-dessus des autres fenêtres. La
lecture d'une playlist continue au-delà de la page chargée initialement.
L'historique de l'appareil permet de filtrer et de supprimer des entrées
individuelles.

Dans une fenêtre large, Paramètres affiche ses groupes dans un index à côté
d'eux : cliquez sur un groupe pour y faire défiler la page. Une ligne avec un
interrupteur peut être cliquée n'importe où, pas seulement sur l'interrupteur.

Paramètres → Volet latéral choisit quels boutons du volet latéral sont affichés
et leur ordre (l'interrupteur pour masquer, les flèches pour déplacer, Rétablir
les valeurs par défaut pour annuler). Compte et Paramètres ne peuvent pas être
masqués. Vidéos « J'aime » n'apparaît toujours que lorsque vous êtes connecté ;
Playlists est disponible aussi bien hors connexion (affichant les playlists de
l'appareil) que connecté. Les touches numériques 1 à 9 ouvrent les boutons dans
l'ordre où le volet latéral les affiche.

Paramètres → Lecture → Mini-lecteur pendant le défilement garde une vidéo
visible dans le mini-lecteur en coin lorsque vous la dépassez en faisant
défiler la page pour lire les commentaires. Cette option est désactivée par
défaut. Revenir en haut fait réapparaître le lecteur intégré ; cliquer sur le
mini-lecteur ramène à la vidéo en haut de la page. Fermer le mini-lecteur met la
lecture en pause.

Paramètres → Lecture → **Titres de la communauté (DeArrow)** et **Miniatures de
la communauté (DeArrow — envoie l'ID de la vidéo)** sont désactivés par défaut.
Les titres de la communauté interrogent `sponsor.ajay.app` uniquement avec un
préfixe de quatre chiffres hexadécimaux du SHA-256 de l'ID vidéo et affichent le
titre YouTube d'origine au survol d'un titre remplacé. Les miniatures de la
communauté envoient l'ID de chaque vidéo directement à
`dearrow-thumb.ajay.app` et reviennent à la miniature YouTube lorsqu'aucune
n'est disponible. Toutes les réponses et miniatures DeArrow restent uniquement
dans un cache borné en mémoire et ne sont jamais enregistrées sur le disque.

Paramètres → Lecture → Tampon vidéo permet de choisir entre deux budgets de
cache de démultiplexage : **Grand — jusqu'à 60 s (150 / 50 Mio)** (par défaut,
qui met jusqu'à 60 secondes d'avance en tampon pour les connexions instables et
les sauts proches rapides) et **Petit — jusqu'à 30 s (50 / 20 Mio)** (pour
consommer moins de RAM et de données en changeant vite de vidéo).
Ces valeurs sont des plafonds. Le lecteur adapte la mémoire tampon à la résolution
et au débit, et revient aux limites choisies pendant une minute chaque fois que
la lecture se bloque. Jusqu'à deux vidéos inactives restent chargées cinq
minutes. Si la mémoire manque, elles sont libérées plus tôt, avec les miniatures
hors écran ; revenir à une vidéo libérée prend plus de temps.
Le mode audio seul (`Shift+A` ou le bouton casque dans les commandes du
lecteur) diffuse et décode uniquement la piste audio (`ba/b` et `vid=no`) de
la vidéo actuelle, et revient à la vidéo standard à l'ouverture d'une autre
vidéo ou au redémarrage de l'application. Paramètres → Lecture → **Toujours
lire uniquement l'audio** (désactivé par défaut) ouvre ainsi toutes les vidéos
et tous les Shorts ; `Shift+A` ou le bouton rétablit alors l'image pour la
vidéo en cours seulement. Un onglet vidéo que vous retrouvez reste tel que
vous l'avez laissé, et chaque profil retient son propre choix.

Paramètres → Lecture → **Préparer les vidéos suivantes** (activé par défaut)
recherche les vidéos avant que vous ne les ouvriez, car trouver leurs flux
représente l'essentiel de l'attente : les deux Shorts suivants, la vidéo
suivante d'une liste en cours de lecture, les deux premières vidéos et le
premier Short d'une recherche, et la vignette sous le pointeur. Ces requêtes
se font sans votre compte, deux à la fois au maximum, et s'arrêtent après 30
en dix minutes que vous n'avez pas ouvertes. Elles font une pause d'une
demi-heure si YouTube demande une vérification. Les sous-titres se chargent à
part une fois la lecture commencée, et ne la retardent donc pas.

Paramètres → Lecture → **Sous-titres** (désactivé par défaut) affiche les
sous-titres de chaque vidéo qui en a dans votre langue. Désactivé, aucune
vidéo ne démarre avec des sous-titres. Le bouton des sous-titres et `C`
changent le même réglage, et désactiver puis réactiver les sous-titres ne
rouvre pas la vidéo.

Paramètres → Lecture → **Ignorer les sponsors (SponsorBlock)** est désactivé par
défaut et interroge SponsorBlock (`sponsor.ajay.app`) en n'envoyant que les quatre
premiers chiffres hexadécimaux du hachage SHA-256 de l'identifiant vidéo. Une fois
activé, choisissez un comportement pour chacune des huit catégories (**Sponsor**,
**Auto-promotion**, **Rappel d'interaction**, **Introduction**, **Outro**,
**Aperçu**, **Section non musicale**, **Digression**) : **Ignorer automatiquement**
(par défaut pour les sponsors, l'auto-promotion et les rappels d'interaction),
**Afficher le bouton pour ignorer** (par défaut pour les autres catégories),
**Marquer uniquement sur la barre de progression** ou **Ne rien faire**. Les
segments de mise en sourdine des catégories réglées sur **Ignorer automatiquement**
coupent automatiquement le son pendant le segment (s'il n'était pas déjà coupé) et
le réactivent à la sortie, à l'arrêt, à l'ouverture d'une autre vidéo ou lors d'un
basculement manuel du son.

La page de la vidéo affiche aussi la description (les horodatages permettent de
se déplacer), les chapitres et les commentaires, chargés via InnerTube. Les
chapitres se trouvent à droite de la vidéo, au-dessus de **À suivre**, et la
liste suit la lecture ; en mode cinéma et dans une fenêtre étroite, ils sont
sous la description. Les commentaires et les réponses affichent aussi les pièces
jointes images et GIF/WebP animés. Les pièces jointes utilisent le cache de
vignettes à taille limitée, sont décodées en arrière-plan et ne s'animent que
lorsqu'elles sont visibles. Les pages de chaîne ont des onglets — vidéos,
Shorts, direct, playlists et à propos — ainsi qu'une recherche dans les vidéos
de la chaîne.

Les pages de chaîne incluent une bannière et le tri des vidéos. Les playlists
affichent leur couverture, leurs métadonnées et l'élément en cours de lecture.
Les Shorts utilisent un affichage en portrait avec des commandes
suivant/précédent et la navigation à la molette ; le suivant glisse vers le haut
et le précédent vers le bas. Quand la liste de Shorts est
épuisée, ceux que propose YouTube prennent la suite. Les vidéos réservées aux
membres affichent un badge **Réservé aux membres** sur les vignettes des vidéos
classiques (une étoile dorée sur les vignettes compactes) et sous le titre sur
la page de la vidéo lorsque YouTube fournit le badge ; les cartes Shorts et le
rayon Shorts ne l'affichent pas. L'interface démarre en anglais. Choisissez
English, Português (Brasil), Español, Français, Deutsch ou Italiano dans
Paramètres → Apparence → Langue ; le changement s'applique immédiatement et est
conservé d'une session à l'autre, y compris pour les notifications sur le
bureau. Les anciens paramètres utilisent aussi l'anglais par défaut. Les titres
des vidéos, les commentaires et les préférences de sous-titres conservent leurs
propres langues.

La page de la vidéo peut afficher une transcription synchronisée dans laquelle
on peut chercher, ainsi que des aperçus en vignettes sur la barre de
progression, lorsque YouTube fournit les métadonnées publiques nécessaires. Ces
requêtes facultatives démarrent à la demande, fonctionnent sans compte et
utilisent des téléchargements limités. L'absence de sous-titres ou de
storyboards, ou une restriction en amont, peut rendre la fonctionnalité
indisponible ; la lecture continue de passer par libmpv.

Pour des aperçus synthétiques de l'interface, compilez avec `--features demo` et lancez :

```sh
cargo run --locked --features demo -- --demo --demo-view watch --demo-size 1280x800
cargo run --locked --features demo -- --demo --demo-view home --demo-light
cargo run --locked --features demo -- --demo --demo-view settings --demo-language pt-BR
cargo run --locked --features demo -- --demo --demo-view theater --demo-maximized
```

Le mode démo ouvre une fenêtre isolée sans comptes, fichiers utilisateur,
réseau, lecture ni enregistrement auprès des contrôles multimédias du bureau. Il
affiche des états prédéfinis, pas chaque interaction avec le backend.
`--demo-capture target/example.png` capture cette fenêtre puis la ferme.
`--demo-maximized` démarre l'aperçu en fenêtre agrandie. Dans la vue de
lecture, `--demo-aspect 4:3` (ou `16:9` ou `21:9`) étire l'image synthétique
vers un autre format ; `9:16` utilise l'affichage de repli en portrait. Les vues
`watch`, `theater` et `fullscreen` montrent ces dispositions. Les raccourcis de
lecture suivent
[les raccourcis publiés par YouTube](https://support.google.com/youtube/answer/7631406),
avec les adaptations pour les listes et les Shorts décrites ci-dessus.

Les touches et panneaux multimédias du bureau (MPRIS, donc `playerctl` fonctionne
aussi) contrôlent la lecture, et un second lancement transmet un lien ou une
recherche à la fenêtre déjà ouverte au lieu d'en ouvrir une autre.

## Votre bibliothèque, avec ou sans compte

**Accueil** affiche les nouveautés de vos abonnements — le flux du compte ou les
chaînes RSS de l'appareil — regroupées par jour et paginées : faites défiler
jusqu'à la fin pour en charger davantage. Les Shorts se trouvent sur une étagère
au-dessus de la liste : ceux du compte sont marqués par YouTube, ceux des
chaînes de l'appareil proviennent de leurs onglets Shorts.

Le **filtrage du flux** dans **Accueil** et **Abonnements** s'exécute
localement sur cet appareil : une puce persistante **Masquer les vidéos vues**
masque les vidéos vues dans Accueil (y compris l'étagère Shorts) ainsi que dans
l'activité et les aperçus des cartes d'Abonnements ; les menus des cartes
proposent aussi **Pas intéressé** (masque jusqu'à 5 000 vidéos en retirant les
plus anciennes) et **Ne pas recommander cette chaîne** (bloque jusqu'à 1 000
chaînes en retirant les plus anciennes), les excluant d'Accueil, d'Abonnements et
des recommandations locales. Les résultats de recherche et la page propre d'une
chaîne ne sont jamais filtrés. Consultez ou annulez les vidéos masquées
(**Effacer**) et les chaînes bloquées (**Débloquer**) dans **Paramètres →
Historique**.

**Sans compte**, YTNative conserve les abonnements, l'historique de visionnage
(avec l'endroit où chaque vidéo a été laissée, pour la reprendre), À regarder
plus tard et les playlists locales sur cet ordinateur, dans
`%APPDATA%\ytnative\data\library.json`, et ses paramètres (qualité vidéo, volume,
vitesse de lecture) dans `%APPDATA%\ytnative\config\settings.json`. Créez, renommez,
supprimez et réordonnez les playlists de l'appareil depuis **Playlists** (marquées
**Sur cet appareil** même lorsque vous êtes connecté), et ajoutez ou retirez des
vidéos depuis le menu **Enregistrer** de la page de la vidéo ou le menu des
cartes vidéo. Le flux d'accueil provient du RSS de chaque chaîne suivie. Importez une
bibliothèque existante depuis
[Google Takeout](https://takeout.google.com) : choisissez YouTube et YouTube
Music, avec JSON comme format d'historique, et importez `subscriptions.csv` et
`watch-history.json`. Rien de tout cela ne touche à un compte Google. Les
imports acceptent des fichiers jusqu'à 64 Mio et 20 000 abonnements uniques, et
conservent les 1 000 entrées d'historique uniques les plus récentes. L'analyse
et la fusion s'effectuent en arrière-plan.
Si la bibliothèque change pendant la fusion, relancez l'import ; ces
modifications plus récentes ne sont jamais remplacées par un instantané
d'import plus ancien.

Dans **Paramètres → Historique**, **Sauvegarder la bibliothèque** exporte vos
abonnements de l'appareil, l'historique de visionnage (avec les positions de
reprise) et À regarder plus tard dans un fichier JSON versionné
(`ytnative-library.json`) via **Exporter la bibliothèque (JSON)**, ou fusionne
une sauvegarde via **Importer une sauvegarde** selon les mêmes règles de fusion
en arrière-plan (limite de 64 Mio, jusqu'à 20 000 abonnements uniques, les
1 000 entrées d'historique les plus récentes et 5 000 vidéos À regarder plus
tard). Les comptes et sessions ne sont jamais exportés. **Exporter les
abonnements** enregistre vos abonnements de l'appareil au format OPML 2.0
(`ytnative-subscriptions.opml`) avec l'URL du flux RSS YouTube de chaque chaîne
via **Exporter en OPML**.

**History sync** (synchronisation de l'historique) dans Paramètres → Historique
s'applique lorsque vous êtes connecté :

- **Separate** (séparé, par défaut) garde séparées les listes Compte et Cet
  appareil.
- **Merged in YTNative** (fusionné dans YTNative) ouvre Historique sur **Tout**,
  en combinant les deux listes sans vidéos en double. **Compte** et **Cet
  appareil** restent disponibles comme filtres.
  La recherche filtre la liste combinée ; les mentions locales de visionnage
  proviennent toujours de cet appareil. Rien n'est envoyé à YouTube.
- **Merged and sent to YouTube** (fusionné et envoyé à YouTube) signale aussi
  les vidéos dont la lecture démarre réellement ici, après deux secondes de
  lecture active, au compte actif au début de la lecture. Les Shorts passés
  rapidement ne sont pas signalés. Cela envoie des rapports de lecture à Google
  depuis votre compte ; Google peut considérer cela comme un accès automatisé.
  Les rapports en échec n'interrompent pas la lecture. La liste du compte est
  actualisée la prochaine fois que Historique est ouvert après un rapport réussi.

La liste fusionnée conserve les en-têtes de jour de YouTube. Comme l'historique
du compte comporte des libellés de jour plutôt que des heures de visionnage
exactes, l'ordre entre les deux sources est approximatif ; les libellés de jour
non reconnus conservent l'ordre du compte. Le bouton de suppression n'est
disponible que pour les vidéos conservées sur cet appareil et ne supprime que
cette entrée locale.
L'historique du compte reste en lecture seule pour la suppression. Lorsque
vous êtes connecté et que l'historique du compte est actif, la reprise de
lecture et les barres de progression des cartes fusionnent la progression du
compte et de l'appareil — en privilégiant le jour de visionnage le plus récent
ou, le même jour, la fin de lecture et la progression la plus avancée — et
actualisent l'historique du compte au chargement des vues au plus toutes les
5 minutes sans interrompre la lecture. Ce paramètre n'a aucun effet lorsque vous
n'êtes pas connecté.

Un fichier de bibliothèque ou de paramètres illisible est sauvegardé avant que
les valeurs par défaut puissent être enregistrées. Un échec de lecture ou de
sauvegarde arrête le démarrage plutôt que d'écraser l'original. Les
enregistrements à la fermeture attendent ceux en cours et empêchent des
instantanés plus anciens en attente de remplacer l'état final.

**Les profils** séparent vos usages sans aucun compte, par exemple un profil
pour étudier et un autre pour la musique. Créez-les et renommez-les sur la
page du compte ; changez de profil depuis cette page, avec le bouton rond de
la barre supérieure ou depuis la palette de commandes. Chaque profil a ses
propres abonnements, historique, À regarder plus tard, playlists, vidéos
masquées, chaînes bloquées, onglets ouverts et sujets de **Pour vous**. Sans
compte, son **Pour vous** vient des vidéos que YouTube indique comme liées à
ce que vous avez regardé dans ce profil, et des sujets que vous choisissez ;
plus vous y regardez de vidéos, mieux il vous correspond. Les choix
**Recommandations** et **Toujours lire uniquement l'audio** appartiennent
aussi au profil ; les autres paramètres et les téléchargements sont partagés.
Le compte auquel vous vous connectez appartient au profil utilisé : un profil
peut donc aussi avoir son propre compte. Un profil créé alors que vous êtes
connecté continue d'utiliser le même compte Google, sauf si vous désactivez
cette option à côté de son nom ; son **Pour vous** commence alors sur **Ce
profil YTNative**. Une sauvegarde de la bibliothèque contient le profil
utilisé. Il peut y avoir dix profils, et en supprimer un efface ses listes.

**Recommandations**, sous les profils sur la page du compte, définit d'où
vient le **Pour vous** du profil. **Compte Google** affiche les
recommandations de YouTube pour le compte connecté ; si YouTube n'en a aucune,
YTNative l'indique et n'affiche pas d'autre liste à la place. **Ce profil
YTNative** utilise uniquement ce que vous avez regardé dans ce profil et ses
sujets, même lorsque vous êtes connecté. Un changement recharge **Pour vous**
aussitôt et vide les listes **À suivre** issues de l'autre choix. Tout ce qui
a été regardé dans le profil compte, y compris les vidéos ouvertes lorsqu'il
utilisait **Compte Google** : pour repartir de zéro, créez un nouveau profil,
qui peut garder le même compte. Sans compte, seul **Ce profil YTNative**
fonctionne. Les « J'aime », les playlists du compte et la lecture connectée
utilisent le compte Google dans les deux cas.

**Avec vos comptes YouTube**, chaque compte est nommé et conservé dans le
trousseau sous sa propre entrée : ajoutez-en plusieurs, passez de l'un à
l'autre depuis la page du compte ou avec `a`, et associez une connexion par
navigateur à un profil (`Profile 1`, `Default`, …). Le flux, les abonnements,
l'historique, À regarder plus tard, les vidéos « J'aime » et les playlists
proviennent du compte. YouTube ne propose pas de connexion pour les
applications comme celle-ci, donc YTNative utilise la session qu'un navigateur
possède déjà :

- **La session de votre navigateur** : YTNative lit les cookies YouTube du
  navigateur via yt-dlp, et les relit chaque fois qu'ils expirent. Sous
  Windows, Chrome, Edge et les navigateurs similaires ne laissent pas les
  autres applications les lire. YTNative ouvre alors une fenêtre séparée de ce
  navigateur : connectez-vous-y à YouTube, attendez que la page d'accueil de
  YouTube soit chargée, puis fermez-la. Le profil temporaire de la fenêtre est
  ensuite supprimé, et vos propres fenêtres de navigateur restent telles
  quelles.
- **Un fichier cookies.txt** : exporté depuis une fenêtre de navigation privée,
  ce qui laisse la session propre du navigateur en dehors.

La session est conservée uniquement dans le trousseau du système (Secret
Service, Trousseau d'accès,
Gestionnaire d'identifiants), jamais dans un fichier ni dans le journal.
**Utiliser un compte de cette façon peut être considéré par Google comme un
accès automatisé** : le compte pourrait devoir se vérifier, être déconnecté ou
suspendu. Un compte secondaire est le choix le plus sûr. S'abonner et la liste
À regarder plus tard de l'appareil agissent localement. Évaluer une vidéo ou
modifier une playlist du compte depuis la page de la vidéo modifie le compte
sélectionné, avec annulation si YouTube refuse. La synchronisation de
l'historique peut en plus signaler les lectures démarrées à ce compte lorsque
vous choisissez explicitement **Merged and sent to YouTube** ; par défaut,
aucun rapport de lecture n'est envoyé.

Les changements de compte vident immédiatement les listes privées et les caches
et ferment les menus ouverts. Les écritures en attente se terminent sur leur
session d'origine avant le changement, et les réponses tardives ne peuvent pas
mettre à jour l'interface du nouveau compte. Une expiration de session ou un
échec de connexion écarte aussi les réponses privées du même lot en attente.
Aucun cache client n'est écrit sur le disque ; seule l'entrée du trousseau du
compte sélectionné peut restaurer sa session.

**Supprimer** déconnecte immédiatement le compte actif. Le compte reste dans
la liste jusqu’à ce que le trousseau confirme la suppression de sa session.
Si le trousseau échoue, le compte reste dans la liste et vous pouvez réessayer.

Les journaux utilisent des catégories de diagnostic fixes plutôt que des noms
de compte, des identifiants de vidéo, des profils de navigateur, des URL ou du
texte d'erreur externe. Ce masquage s'applique aussi aux dépendances et à
`--verbose` / `RUST_LOG` ; une journalisation plus détaillée ne désactive pas la
protection de la vie privée. Les téléchargements de vignettes sont partagés
entre l'affichage et le cache disque, limités à 4 Mio et quatre millions de
pixels chacun, avec au plus trois tentatives automatiques en cas d'échec
temporaire. Une réponse HTTP 429 respecte
`Retry-After` (secondes ou date HTTP) ; les échecs d'accès renouvellent la page
de commentaires d'origine une fois par commentaire sans joindre les cookies du
compte aux téléchargements d'images. Les images supprimées, les liens inchangés
ou expirés, les données non prises en charge et les limites atteintes affichent
une commande pour réessayer. Un élément de cache corrompu peut être remplacé
indépendamment des autres images.
Le cache disque est réduit en cours d'utilisation à 2 000 fichiers et 128 Mio ;
les réponses `no-store` ne sont conservées que pour l'affichage en cours.

Le journal est `ytnative.log`, dans `%LOCALAPPDATA%\ytnative\data\logs`.
`ytnative.log` est renouvelé vers `ytnative.log.1` ; chacun est limité à 2 Mio.
Ces fichiers couvrent toute l'application, y compris les catégories d'échec de
téléchargement et de décodage d'images. Ils ne sont pas envoyés. Le même filtre
de confidentialité s'applique avant stderr et les fichiers, y compris pour les
diagnostics des dépendances. `--verbose` ajoute les catégories de mode
d'animation (en cache/en flux) ; il n'y a pas d'enregistrement par image. La
journalisation démarre lorsque ce binaire possède la prochaine instance en
cours d'exécution ; recompiler ne met pas à jour un processus existant.

La lecture des GIF/WebP des commentaires utilise un processus de décodage et une
texture réutilisée par pièce jointe visible, avec au plus deux pièces jointes
actives. Les images sont réduites pour tenir dans 320×200 en conservant leurs
proportions. Les petites animations sont mises en cache jusqu'à environ 8 Mio ;
les plus longues continuent séquentiellement au lieu de conserver chaque image à
la taille source ou de rejeter tout le clip au-delà d'un seuil de nombre
d'images. Les réservations contrôlées pour les images, le canevas et les
textures partagent un budget de 64 Mio ; la gestion interne du décodeur, des
bibliothèques et du pilote ainsi que le cache de vignettes ordinaire constituent
de la mémoire de processus supplémentaire.
Une image dont le décodage prend plus de 200 ms arrête le décodage automatique
suivant et conserve un aperçu ; il s'agit d'une limite de travail observée, pas
d'une interruption d'un décodeur natif au milieu d'une image. Les animations
hors écran sont libérées, les commandes de pause arrêtent les demandes d'images,
et
les nombres de boucles finis de la source sont respectés. Les échecs de décodage
après une image réussie conservent cette image comme aperçu. Des blocages
externes, des médias supprimés ou une source inutilisable peuvent tout de même
empêcher un aperçu ou la lecture.

## Recommandations locales

Dans **Accueil → Pour vous**, ouvrez **Réglages des recommandations locales**.
Cliquez sur n’importe quelle pastille **Sujets** ou modifiez la durée, le choix
de chaînes ou la priorité de classement pour enregistrer aussitôt les réglages
et recharger automatiquement après une courte pause. Les sujets sélectionnés récupèrent des vidéos publiques sur
YouTube via une recherche séparée sans compte — en transmettant vos filtres de
durée et de fraîcheur à YouTube — et les alternent avec votre historique de
visionnage afin qu’une seule chaîne suivie n’écrase pas vos sujets choisis. Seuls les quatre premiers sujets prédéfinis
sélectionnés déclenchent des recherches. Les suivants favorisent uniquement les
titres ou noms de chaînes correspondants dans le classement local.
Ouvrez **Centres d’intérêt personnalisés et termes masqués** pour saisir des
centres d’intérêt ou des termes masqués séparés par des virgules (jusqu’à
300 caractères par champ), puis appuyez sur Entrée ou cliquez sur **Appliquer**.
La casse est ignorée : les sujets choisis et les centres d’intérêt
personnalisés favorisent les titres ou noms de chaînes correspondants, et les
termes masqués cachent les titres correspondants. Le filtre de durée exclut
les vidéos dont la durée est inconnue. La durée ne fait que filtrer les vidéos
déjà proposées à partir de l’historique. Choisissez un sujet (ou activez la
recherche de centres d’intérêt personnalisés) pour obtenir de nouvelles vidéos
correspondant à la durée choisie.

Lorsque vous êtes connecté, les recommandations YouTube restent la valeur par
défaut, et ces réglages sont grisés, car YouTube choisit les vidéos. Activez
**Utiliser le classement local au lieu des recommandations YouTube** pour les
appliquer au flux. C'est le même réglage que **Recommandations** sur la page
du compte : modifier l'un modifie l'autre. Activez **Rechercher des centres
d’intérêt personnalisés sur YouTube sans historique de visionnage (sans
compte)** pour rechercher vos centres d’intérêt si aucun historique de
visionnage n’est exploitable. Activez séparément **Rechercher des centres
d’intérêt personnalisés sur YouTube avec un historique de visionnage (sans
compte)** pour les rechercher quand un historique est exploitable. Chaque
option permet jusqu’à trois termes personnalisés dans la limite de cinq
recherches de sujets par actualisation. Les termes masqués ne quittent jamais
l’appareil.

## Alertes de nouvelles vidéos

Les notifications de YouTube n'ont pas d'API, donc YTNative vérifie plutôt vos
abonnements à intervalles réguliers (toutes les 15 minutes par défaut ; 5, 15,
30 ou 60 dans Paramètres). La cloche de la barre supérieure ouvre une liste
déroulante sans quitter la page actuelle ; vous pouvez y lancer une nouvelle
vérification ou la vider. Ouvrir la cloche marque les alertes actuelles comme
vues, mais les garde visibles pendant cette consultation.
Les vidéos trouvées par une vérification pendant que la liste est ouverte y
apparaissent et sont aussi marquées comme vues.
L'entrée Notifications du volet latéral ouvre toujours la page complète. Les
nouvelles vidéos peuvent aussi apparaître sous forme de notifications sur le
bureau. Les vérifications comme les notifications sur le bureau peuvent être
désactivées dans Paramètres ; le premier lancement ne fait que démarrer le
minuteur, pour qu'une nouvelle installation ne vous submerge pas.

## Police de l'interface

Paramètres → Apparence → Police de l'interface. **Système** (par défaut) affiche
YTNative avec la police d'interface de votre bureau : San Francisco sur macOS,
Segoe UI sur Windows et, sous Linux, la police définie par votre bureau (la
police d'interface de GNOME, le réglage de GTK ou de KDE), sinon celle que
désigne `system-ui` dans fontconfig.
**Inter** est la police fournie avec YTNative, identique sur tous les
ordinateurs. Le changement s'applique immédiatement. Les autres écritures
(arabe, chinois, devanagari, ...) sont affichées dans tous les cas avec les
polices installées sur l'ordinateur.

Sous Linux, le menu liste ensuite les polices installées sur l'ordinateur
(celles qui, selon fontconfig, peuvent afficher du texte anglais) : tapez dans
le champ du menu pour réduire la liste, et choisissez-en une pour afficher
l'interface avec. Le texte en gras et en graisse moyenne utilise les graisses
propres à la famille lorsqu'elle en dispose. Si une police choisie est
supprimée par la suite, YTNative utilise Inter et indique quelle police
manque ; choisissez-en une autre dans le même menu. Windows et macOS ne
proposent que Système et Inter.

Si la police du système est introuvable ou illisible, YTNative utilise Inter et
le groupe Apparence le signale. **Copier les détails** copie la version de
YTNative, votre système d'exploitation et la police définie par votre bureau, à
coller là où vous demandez de l'aide. YTNative n'envoie rien de lui-même. Le
temps du lecteur conserve les chiffres à chasse fixe d'Inter quel que soit le
choix, pour qu'il ne tremble pas pendant le décompte.

## Thèmes

Paramètres → Apparence. **Style de l'interface** choisit en direct parmi douze
styles visuels : **Cupertino Quiet** (par défaut), **Liquid Glass**, **Cinema
Minimal**, **Warm Studio**, **Adwaita (GNOME)**, **Fluent Mica**, **Industrial
(Braun)**, **Technical (Tiling)**, **Tactile Modern**, **Material Tonal**,
**Paper** et **Classique** (l'apparence et le rythme d'origine). Les thèmes
sombre et clair intégrés adaptent leurs couleurs au style choisi, tandis que
les palettes personnalisées conservent leurs propres couleurs et adoptent les
surfaces, l'élévation tonale, les coins, les bordures, la barre flottante du
lecteur et les transitions du style.

**Automatique** est sombre. **Sombre** et **Clair** sont les couleurs propres à
YTNative. Les huit palettes partagées (Catppuccin, Nord, Rosé Pine, Tokyo
Night, et d'autres) sont installées dans `%APPDATA%\ytnative\config\themes` au premier
lancement sous forme de simples fichiers JSON que vous pouvez modifier, copier
ou supprimer ; ajoutez-y les vôtres dans le même format (une `base` plus des
couleurs nommées, voir [fastframe-theme](https://github.com/crmne/fastframe)).

## À propos

Paramètres → À propos affiche la version installée de YTNative, sa licence et
le journal des modifications inclus. YTNative ne se met pas à jour tout seul :
pour une version plus récente, mettez ce dossier à jour et relancez le script
d'installation.

## Téléchargements

Les téléchargements sont désactivés par défaut. Ouvrez **Paramètres →
Téléchargements** et activez **Activer les téléchargements** ; la première fois,
YTNative affiche un avis unique rappelant de ne télécharger que les contenus que
vous avez le droit de conserver (vos propres vidéos, des contenus Creative
Commons ou du domaine public) et que les conditions de YouTube n’autorisent pas
le téléchargement d’autres contenus. Cliquer sur **J’ai compris** active la
fonction. La désactiver plus tard met en pause les transferts actifs et en file
d’attente sans supprimer vos entrées ni vos fichiers enregistrés.

Les téléchargements s’exécutent toujours sans compte via `yt-dlp` avec
`--ignore-config`, de sorte que les cookies du compte et les configurations
externes de `yt-dlp` ne sont jamais utilisés.

- **Lancer un téléchargement** : cliquez sur **Télécharger** à côté de
  **Enregistrer** sur une page de lecture pour choisir un format (**Meilleure
  jusqu’à 1080p**, **Meilleure jusqu’à 720p**, **Meilleure jusqu’à 480p**,
  **360p (fichier unique)** ou **Audio uniquement**), ou choisissez
  **Télécharger** dans le menu contextuel d’une carte vidéo (utilise la
  **Qualité par défaut**). Vous pouvez aussi lancer **Télécharger cette vidéo**
  depuis la palette de commandes.
- **Téléchargements groupés** : les playlists, **À regarder plus tard** et
  l’onglet **Vidéos** d’une chaîne affichent **Tout télécharger (N)** lorsque
  les téléchargements sont activés ; les vidéos déjà téléchargées ou en file
  d’attente sont ignorées et chaque lot est limité à 200 vidéos avec
  confirmation.
- **Sélection multiple dans les listes de vidéos** : les listes de vidéos
  (résultats de recherche, playlists, onglet **Vidéos** d’une chaîne, **À
  regarder plus tard**, **J'aime**, **Historique**, **Accueil** et
  **Abonnements**) proposent le bouton **Sélectionner**. En mode sélection, les
  cartes affichent des cases à cocher au lieu d’ouvrir la vidéo : un clic coche
  ou décoche une carte, Maj+clic sélectionne une plage, `Ctrl+A` (`Cmd+A` sur
  macOS) sélectionne toutes les lignes chargées et `Échap` quitte le mode
  sélection. La barre de sélection supérieure propose **Télécharger** (lorsque
  les téléchargements sont activés, avec la même confirmation limitée à 200
  vidéos), **Ajouter à la file d'attente**, **À regarder plus tard** et
  **Effacer**.
- **ffmpeg** : fusionner des flux vidéo et audio séparés (480p, 720p et 1080p,
  enregistrés en MP4 si les flux le permettent, sinon en MKV) nécessite `ffmpeg`
  dans le `PATH`. YTNative vérifie `yt-dlp` et `ffmpeg` dans **Paramètres →
  Téléchargements → Outils requis**. Lorsque `ffmpeg` est absent, seuls **360p
  (fichier unique)** et **Audio uniquement** sont proposés.
- **Sous-titres et chapitres** : lorsque `ffmpeg` est disponible, YTNative
  intègre automatiquement les chapitres de la vidéo. Activer **Enregistrer les
  sous-titres** (désactivé par défaut dans **Paramètres → Téléchargements**)
  télécharge aussi les sous-titres dans les langues du lecteur et la piste
  d’origine : avec `ffmpeg`, ils sont intégrés au fichier vidéo ; sans `ffmpeg`,
  ils sont enregistrés à côté de la vidéo en fichiers `.vtt`, chargés
  automatiquement en lecture hors ligne et supprimés avec la vidéo lorsque vous
  choisissez **Supprimer le fichier**.
- **File d’attente et limites** : YTNative gère les **Téléchargements
  simultanés** (1 par défaut, réglable de 1 à 3), espace les démarrages
  consécutifs de 2 à 6 secondes et partage la pause des requêtes YouTube.
  **Limite de vitesse** (**Désactivé** par défaut, ou **1 Mo/s**, **2 Mo/s**,
  **5 Mo/s**, **10 Mo/s** dans **Paramètres → Téléchargements**) plafonne la
  bande passante totale répartie entre les téléchargements simultanés et
  s’applique aux téléchargements démarrés ensuite. Si YouTube limite les
  requêtes, les transferts passent en **En attente de YouTube** et reprennent
  dès que le circuit est prêt (ou cliquez sur **Essayer maintenant** après le
  délai). Les téléchargements en file d’attente reprennent automatiquement au
  redémarrage ; ceux en pause conservent leurs fichiers partiels jusqu’à la
  reprise, tandis que l’annulation supprime les fichiers partiels. **Notifier à
  la fin** (activé par défaut) affiche une notification système à la fin de
  chaque téléchargement.
- **Indicateur et page Téléchargements** : la barre supérieure affiche un
  indicateur avec anneau de progression, compteur actif, état d’avertissement en
  attente de YouTube et point de fin. Un clic ouvre une fenêtre compacte
  (jusqu’à 5 éléments) avec **Tout mettre en pause** / **Tout reprendre** et
  **Voir tous les téléchargements**. La page **Téléchargements** (aussi dans la
  barre latérale lorsqu’elle est activée et dans la palette de commandes)
  regroupe les éléments en **En cours**, **En file d’attente**, **En pause**,
  **Terminés**, **Échecs** et **Suppression des fichiers…**, avec les actions
  **Pause**, **Reprendre**, **Supprimer**, **Réessayer**, **Regarder**, **Afficher dans le dossier**,
  **Retirer de la liste** ou **Supprimer le fichier**. Les éléments en file
  d’attente peuvent être réordonnés avec **Monter**, **Descendre**, **Déplacer
  en haut** ou par glisser-déposer, sans affecter les transferts en cours.
  **Retirer de la liste** conserve les fichiers d’un téléchargement terminé.
  **Supprimer le fichier** efface le fichier vidéo ou audio, les sous-titres
  enregistrés et la miniature. Pour un téléchargement inachevé, **Supprimer**
  l’arrête et efface ses fichiers partiels et les fichiers déjà enregistrés.
  **Effacer les terminés** demande de confirmer le nombre de téléchargements à
  supprimer. Chaque ligne reste dans la liste jusqu’à la suppression de ses
  fichiers. En cas d’échec, vous pouvez réessayer depuis la même ligne.
- **Lecture hors ligne** : ouvrir une vidéo téléchargée n’importe où dans
  l’application lit directement le fichier local sans `yt-dlp` ni requête réseau
  (le menu de qualité du lecteur est masqué pour les fichiers locaux). Hors
  ligne, la page de lecture affiche les métadonnées enregistrées (description,
  chapitres, date et vues) avec la mention **Hors ligne : affichage des détails
  enregistrés**, et les miniatures utilisent la copie locale enregistrée.
- **Emplacement des fichiers** : les fichiers multimédias sont enregistrés par
  défaut dans le dossier Vidéos du système sous `YTNative` (modifiable dans
  **Paramètres → Téléchargements → Dossier de téléchargements**). Les entrées de
  la file (jusqu’à 500) sont stockées dans `downloads.json`, les miniatures dans
  `<data>/downloads/thumbnails/` et les fichiers partiels en cours dans
  `<cache>/downloads/partial/<id>/`.

## Aide

Si YouTube limite les requêtes ou vous demande de confirmer que vous n'êtes pas
un robot, YTNative suspend les nouvelles requêtes à YouTube pour éviter un
blocage plus long. L'avis indique le temps restant. **Réessayer** et **Charger
plus** sont désactivés s'ils nécessitent une requête à YouTube, mais les lignes
déjà chargées restent accessibles. À la fin du compte à rebours, relancez la
lecture ou le chargement d'une liste, ouvrez une vidéo ou lancez une recherche pour
qu'une requête vérifie si YouTube les accepte de nouveau. Les requêtes en
arrière-plan ne reprennent qu'après une vérification réussie. L'attente dure
d'abord deux minutes et s'allonge si YouTube refuse encore la vérification.

Attendre laisse à YouTube le temps de lever la limite temporaire. Si l'essai
suivant échoue encore, utiliser un autre réseau peut aider : la limite peut
s'appliquer à une adresse IP publique partagée. Changer de réseau ne permet
pas d'ignorer le compte à rebours de l'application.

Lorsque vous êtes connecté et que YouTube demande une vérification anti-robot
lors d'une lecture déconnectée, YTNative réessaie cette vidéo une fois avec
votre session sans mettre l'application en pause et continue de l'utiliser
pour la lecture pendant 30 minutes avant de réessayer déconnecté. Pour cela,
les directs demandent un compte lu dans le navigateur. Lorsque vous êtes
déconnecté, l'erreur propose **Se connecter**. L'utilisation déconnectée et
les téléchargements ne lisent jamais les cookies du navigateur.

Si la lecture avec votre compte échoue aussi, le lecteur dit pourquoi. Lorsque
votre connexion est incomplète ou a expiré, il propose **Se connecter**, et un
compte issu d'une fenêtre de connexion propose **Se reconnecter** sur la page
des comptes. Si YouTube demande aussi une vérification anti-robot pour le
compte, attendez avant de réessayer : chaque nouvel essai interroge de nouveau
YouTube.

YouTube refuse les flux d'une vidéo pendant quelques secondes après les avoir
fournis (jusqu'à leur heure `available_at`). libmpv 0.42+ (avec Lua) attend
cette heure ; avec une libmpv plus ancienne, YTNative réessaie d'ouvrir le flux
refusé après 0, 1, 3 et 7 secondes, si bien qu'une vidéo peut démarrer quelques
secondes plus tard qu'avec la 0.42.

Si la lecture affiche **« Impossible de lire cette vidéo. Le lecteur n'a pas pu
identifier la cause. Essayez de rouvrir la vidéo. »**, le flux était encore
refusé après environ 11 secondes de tentatives, ou autre chose a échoué :
suivez les [étapes de dépannage de l'installation](install.md#en-cas-de-problème).

Lisez [CONTRIBUTING.md](../../../CONTRIBUTING.md) pour les rapports de bug et
[SECURITY.md](../../../SECURITY.md) pour les problèmes privés de compte ou de
sécurité.
