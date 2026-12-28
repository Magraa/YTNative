# Installer YTNative

[Retour à la présentation](README.md) · [Guide d'utilisation](user-guide.md)

[English](../../install.md) · [Português (Brasil)](../pt-BR/install.md) · [Español](../es/install.md) ·
**Français** · [Deutsch](../de/install.md) · [Italiano](../it/install.md)

*Ceci est une traduction du [document original en anglais](../../install.md) ; en cas de divergence, la version anglaise fait foi.*

YTNative se compile depuis les sources sur votre propre PC (consultez la page
des [Versions sur GitHub](https://github.com/Magraa/YTNative/releases) pour les
versions étiquetées). Il faut Windows 10 ou 11 en 64 bits et un pilote
graphique avec OpenGL 2.0 ou plus récent.

## 1. Installer les outils

Dans PowerShell, une ligne à la fois (passez ce que vous avez déjà) :

| Outil | Pourquoi |
|---|---|
| `winget install Git.Git` | Clone le dépôt source |
| `winget install Rustlang.Rustup` | Compile le programme |
| `winget install Microsoft.VisualStudio.2022.BuildTools` | Les outils de compilation C++ de Visual Studio, nécessaires à Rust |
| `winget install DenoLand.Deno` | Exécute les vérifications de YouTube auxquelles yt-dlp doit répondre |
| `winget install Gyan.FFmpeg` | Facultatif : téléchargements au-delà de 360p |

Il vous faut aussi **libmpv 0.42 ou plus récent**, qui lit la vidéo. Le script
la trouve tout seul si YTNative est déjà dans `dist`, ou si MSYS2 est installé
avec son paquet `mingw-w64-ucrt-x86_64-mpv`. Sinon, ajoutez `-MpvFolder` et le
dossier qui contient `libmpv-2.dll`.

## 2. Compiler

Clonez le dépôt, ouvrez PowerShell dans le dossier du projet et exécutez les
scripts de configuration et de yt-dlp :

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

`setup-windows.ps1` compile l'application, ce qui prend plusieurs minutes la
première fois. Elle se trouve ensuite dans `dist\YTNative`, et `-Shortcut`
l'ajoute au menu Démarrer. `update-yt-dlp.ps1` télécharge yt-dlp (24 Mo), qui
trouve les flux des vidéos, depuis sa page GitHub et le place à côté de
l'application. Rien n'est modifié hors du dossier du projet, à part ce
raccourci.

Un yt-dlp présent dans le `PATH`, comme celui de winget, convient aussi, mais
trouver une vidéo prend alors environ une seconde de plus.

## Mettre à jour

Récupérez les dernières modifications (`git pull`), puis relancez le script de
configuration. Vos paramètres et votre bibliothèque sont conservés. Gardez
aussi yt-dlp à jour, car YouTube change souvent :

```powershell
git pull
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

## Supprimer

Supprimez `dist\YTNative` et le raccourci YTNative du menu Démarrer. Pour
supprimer aussi la bibliothèque, les paramètres et le cache, supprimez
`%APPDATA%\ytnative` et `%LOCALAPPDATA%\ytnative`. Les comptes connectés se
retirent dans l'application, sur la page du compte.

## En cas de problème

| Ce que vous voyez | Que faire |
|---|---|
| Les vidéos ne se lisent pas, ou cessent un jour de fonctionner | Mettez yt-dlp à jour (ci-dessus) et vérifiez que `deno --version` fonctionne dans une nouvelle fenêtre PowerShell. Redémarrez ensuite YTNative. |
| Le script ne trouve pas `libmpv-2.dll` | Indiquez son dossier avec `-MpvFolder`. |
| Le script ne trouve pas les outils de compilation C++ | Installez-les (étape 1) en choisissant « Développement Desktop en C++ ». |
| Aucune fenêtre n'apparaît, ou un message dit qu'OpenGL manque | Mettez à jour le pilote graphique. Dans une machine virtuelle, activez l'accélération 3D. |
| YouTube demande une vérification | Attendez la fin du compte à rebours dans l'application. Voir le [guide d'utilisation](user-guide.md#aide). |
