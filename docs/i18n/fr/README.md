<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Icône de YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Une application YouTube native et rapide pour Windows.</strong></p>
<p align="center">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
</p>
<p align="center">
  <a href="user-guide.md">Guide d'utilisation</a> ·
  <a href="../../../FEATURES.md">Fonctionnalités</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="../../../CHANGELOG.md">Journal des modifications</a>
</p>
<p align="center">
  <a href="../../../README.md">English</a> ·
  <a href="../pt-BR/README.md">Português (Brasil)</a> ·
  <a href="../es/README.md">Español</a> ·
  <strong>Français</strong> ·
  <a href="../de/README.md">Deutsch</a> ·
  <a href="../it/README.md">Italiano</a>
</p>

*Ceci est une traduction du [document original en anglais](../../../README.md) ; en cas de divergence, la version anglaise fait foi.*

La recherche affiche les vidéos et les Shorts ensemble, comme sur YouTube.
Cliquez sur l'un d'eux : il est lu dans une fenêtre native avec décodage vidéo
matériel, sans moteur de navigateur, sans télémétrie et sans compte
obligatoire. Conçu avec **Rust, egui et libmpv**.

## Vitesse

De l'ouverture à l'image en mouvement, sur un PC Windows 10, avant et après les
changements de YTNative :

| Quoi | Avant | Maintenant |
|---|---:|---:|
| Une vidéo ouverte par lien | 7–12 s | **3–4 s** |
| Un Short choisi dans une liste | 8 s | **1 s** |
| Le Short suivant | 12 s | **1 s** |
| Une vidéo déjà recherchée | 7–12 s | **1 s** |

L'essentiel de l'attente consiste à trouver les flux de la vidéo. YTNative
utilise une recherche plus rapide et prépare avant le clic les vidéos que vous
ouvrirez probablement. [Fonctionnement et
désactivation](user-guide.md#lancement).

## Installation

Installez Rust, les outils de compilation C++ de Visual Studio et Deno, puis
exécutez ces commandes dans le dossier du projet :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

Le [guide d'installation](install.md) détaille chaque étape.

## Ce que vous pouvez faire

| Fonctionnalité | Dans YTNative |
|---|---|
| Regarder | Vidéo dans la fenêtre, plein écran, mode cinéma, mode audio seul et mini-lecteur compact |
| Découvrir | Filtres de recherche, onglets de chaîne, playlists, Shorts et flux paginés |
| Garder le contrôle | Sous-titres, chapitres, modification de la file d'attente, tampon vidéo configurable, raccourcis clavier et contrôles multimédias du bureau |
| Gérer une bibliothèque | Abonnements sur l'appareil, À regarder plus tard, historique/reprise, History sync (synchronisation de l'historique) et import depuis Google Takeout |
| Lire et explorer | Descriptions, commentaires et pièces jointes ; transcriptions et aperçus sur la barre de progression en option |
| Personnaliser | Six langues d'interface (EN, PT-BR, ES, FR, DE, IT), thèmes clair/sombre et palettes |

Les comptes sont facultatifs. La session du navigateur est conservée dans le
Gestionnaire d'identification de Windows, jamais dans un fichier. [En savoir
plus sur les comptes et les
données](user-guide.md#votre-bibliothèque-avec-ou-sans-compte).

## Licence

YTNative est un logiciel libre sous GPL-3.0-only. Les crédits et les mentions
sont dans [NOTICE.md](../../../NOTICE.md) et
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative n'est lié ni à YouTube ni à Google.
