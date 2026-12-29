<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Icône de YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Une application YouTube native et rapide pour Windows.</strong></p>
<p align="center">
  <a href="https://github.com/Magraa/YTNative/releases"><img src="https://img.shields.io/github/v/tag/Magraa/YTNative?label=release&color=6d28d9" alt="Release"></a>
  <a href="https://github.com/Magraa/YTNative/actions/workflows/ci.yml"><img src="https://github.com/Magraa/YTNative/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x86__64-0078D4?logo=windows" alt="Platform: Windows x86_64">
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
</p>
<p align="center">
  <a href="user-guide.md">Guide d'utilisation</a> ·
  <a href="install.md">Installer</a> ·
  <a href="../../../FEATURES.md">Fonctionnalités</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="../../../CHANGELOG.md">Journal des modifications</a> ·
  <a href="https://github.com/Magraa/YTNative/releases">Versions</a>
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
Cliquez sur une vidéo ou un Short : la lecture démarre dans une fenêtre native
avec décodage vidéo matériel, sans moteur de navigateur, sans télémétrie et
sans compte obligatoire. Conçu avec **Rust, egui et libmpv**.

<p align="center">
  <img src="../../../assets/screenshots/watch.png" width="880" alt="Vue de lecture YTNative avec onglets, contrôles du lecteur, file d'attente et À suivre">
</p>

## Aperçu

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/home-shorts.png" alt="Page d'accueil avec rayon Shorts et abonnements"><br>
      <sub>Accueil, rayon Shorts et abonnements locaux</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/shorts.png" alt="Lecteur vertical de Shorts"><br>
      <sub>Lecteur vertical continu de Shorts</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/profiles.png" alt="Profils locaux et connexion facultative"><br>
      <sub>Profils locaux séparés sans compte</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/miniplayer.png" alt="Mini-lecteur compact sur l'accueil"><br>
      <sub>Mini-lecteur compact et classement Pour vous sur cet appareil</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../../../assets/screenshots/channel-light.png" width="76%" alt="Page de chaîne en thème clair et en portugais"><br>
      <sub>Onglets de chaîne, thème clair et six langues d'interface</sub>
    </td>
  </tr>
</table>

*Captures réalisées avec le mode de démonstration hors ligne intégré (`--demo`).*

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

## Ce que vous pouvez faire

| Domaine | Dans YTNative |
|---|---|
| Regarder | Vidéo dans la fenêtre, plein écran, mode cinéma, mode audio seul (pour une vidéo ou toujours), fenêtre incrustée (PiP), Shorts verticaux en continu et mini-lecteur compact |
| Découvrir | Recherche combinée vidéos et Shorts avec filtres, onglets de chaîne, playlists et flux paginés |
| Garder le contrôle | Sous-titres (option globale activer/désactiver, taille et arrière-plan), chapitres, édition de la file d'attente, vitesse par chaîne, tampon vidéo configurable, raccourcis clavier, palette de commandes (`Ctrl+K`) et contrôles multimédias du bureau |
| Gérer une bibliothèque | Profils locaux séparés sans compte, chacun avec ses propres recommandations, abonnements sur l'appareil, À regarder plus tard, playlists locales, historique/reprise, History sync (synchronisation de l'historique), import depuis Google Takeout et téléchargements facultatifs hors connexion |
| Lire et explorer | Descriptions, commentaires et pièces jointes animées ; transcriptions, aperçus sur la barre de progression, SponsorBlock et DeArrow en option |
| Personnaliser | Six langues d'interface (`EN`, `PT-BR`, `ES`, `FR`, `DE`, `IT`), thèmes clair/sombre, palettes personnalisées et polices du système ou embarquées |

Les comptes sont facultatifs. La session du navigateur est conservée dans le
Gestionnaire d'identification de Windows, jamais dans un fichier. [En savoir
plus sur les comptes et les
données](user-guide.md#votre-bibliothèque-avec-ou-sans-compte).

## Installation

Nécessite **Windows 10 ou 11 (64 bits)**, **OpenGL 2.0+**, **Rust 1.98+**,
**les outils de compilation C++ de Visual Studio**, **Deno** et **libmpv 0.42+**
(avec Lua). Consultez la page
[Versions](https://github.com/Magraa/YTNative/releases) pour les versions
étiquetées, ou compilez directement depuis les sources dans PowerShell :

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

Le [guide d'installation](install.md) détaille chaque prérequis, les outils
facultatifs (`ffmpeg`), les mises à jour et le dépannage. Le code pour Linux et
macOS est conservé dans le dépôt, mais YTNative est compilé et testé sur
Windows x86_64.

## Architecture et contribution

YTNative est structuré en espace de travail Cargo en couches (`crates/ytnative-*`)
avec la FFI libmpv isolée dans `ytnative-mpv`, `#![deny(unsafe_code)]` dans tous
les autres crates et des journaux locaux expurgés des données privées :

- [Vue d'ensemble de l'architecture](../../../docs/ARCHITECTURE.md) — couches de crates, boucle d'image et pipeline de lecture
- [Plan d'implémentation](../../../IMPLEMENTATION_PLAN.md) et [Feuille de route](../../../ROADMAP.md) — notes de conception et travaux à venir
- [Contribuer](../../../CONTRIBUTING.md), [Code de conduite](../../../CODE_OF_CONDUCT.md) et [Politique de sécurité](../../../SECURITY.md)

## Licence

YTNative est un logiciel libre sous **GPL-3.0-only**. L'attribution d'origine
([YouTFast](https://github.com/bcosta19/youtfast) 0.15.0) et les mentions de
tiers figurent dans [NOTICE.md](../../../NOTICE.md) et
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative n'est lié ni à YouTube ni à Google.
