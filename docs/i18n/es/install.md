# Instalar YTNative

[Volver a la presentación](README.md) · [Guía de usuario](user-guide.md)

[English](../../install.md) · [Português (Brasil)](../pt-BR/install.md) · **Español** ·
[Français](../fr/install.md) · [Deutsch](../de/install.md) · [Italiano](../it/install.md)

*Esta es una traducción del [documento original en inglés](../../install.md). Si
difieren, prevalece la versión en inglés.*

YTNative se compila desde el código fuente en tu propio PC (consulta la página
de [Versiones en GitHub](https://github.com/Magraa/YTNative/releases) para ver
las publicaciones con etiqueta). Necesita Windows 10 u 11 de 64 bits y un
controlador gráfico con OpenGL 2.0 o posterior.

## 1. Instala las herramientas

En PowerShell, una línea cada vez (omite lo que ya tengas):

| Herramenta | Para qué |
|---|---|
| `winget install Git.Git` | Clona el repositorio de código fuente |
| `winget install Rustlang.Rustup` | Compila el programa |
| `winget install Microsoft.VisualStudio.2022.BuildTools` | Las herramientas de compilación de C++ de Visual Studio, que Rust necesita |
| `winget install DenoLand.Deno` | Ejecuta las comprobaciones de YouTube que yt-dlp debe responder |
| `winget install Gyan.FFmpeg` | Opcional: descargas de más de 360p |

También necesitas **libmpv 0.42 o posterior**, que reproduce el vídeo. El
script la encuentra solo si YTNative ya está en `dist`, o si MSYS2 está
instalado con su paquete `mingw-w64-ucrt-x86_64-mpv`. Si no, añade `-MpvFolder`
y la carpeta que contiene `libmpv-2.dll`.

## 2. Compílalo

Clona el repositorio, abre PowerShell en la carpeta del proyecto y ejecuta los
scripts de configuración y de yt-dlp:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

`setup-windows.ps1` compila la aplicación, lo que tarda varios minutos la
primera vez. Queda en `dist\YTNative`, y `-Shortcut` la añade al menú Inicio.
`update-yt-dlp.ps1` descarga yt-dlp (24 MB), que encuentra los streams de los
vídeos, de su página de GitHub y lo pone junto a la aplicación. Nada cambia
fuera de la carpeta del proyecto salvo ese acceso directo.

Un yt-dlp en el `PATH`, como el de winget, también sirve, pero encontrar un
vídeo tarda alrededor de un segundo más.

## Actualizar

Descarga los últimos cambios (`git pull`) y ejecuta de nuevo el script de
configuración. La configuración y la biblioteca se conservan. Mantén también
yt-dlp al día, porque YouTube cambia a menudo:

```powershell
git pull
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

## Quitar

Elimina `dist\YTNative` y el acceso directo de YTNative en el menú Inicio. Para
eliminar también la biblioteca, la configuración y la caché, elimina
`%APPDATA%\ytnative` y `%LOCALAPPDATA%\ytnative`. Las cuentas conectadas se
quitan en la aplicación, en la página de la cuenta.

## Si algo sale mal

| Lo que ves | Qué hacer |
|---|---|
| Los vídeos no se reproducen, o un día dejan de funcionar | Actualiza yt-dlp (arriba) y comprueba que `deno --version` funciona en una ventana nueva de PowerShell. Después, reinicia YTNative. |
| El script no encuentra `libmpv-2.dll` | Indica su carpeta con `-MpvFolder`. |
| El script no encuentra las herramientas de compilación de C++ | Instálalas (paso 1) y elige "Desarrollo para el escritorio con C++". |
| No aparece ninguna ventana, o dice que falta OpenGL | Actualiza el controlador gráfico. En una máquina virtual, activa la aceleración 3D. |
| YouTube pide una verificación | Espera la cuenta atrás de la aplicación. Consulta la [guía de usuario](user-guide.md#ayuda). |
