<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Icono de YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Una aplicación nativa y rápida de YouTube para Windows.</strong></p>
<p align="center">
  <a href="https://github.com/Magraa/YTNative/releases"><img src="https://img.shields.io/github/v/tag/Magraa/YTNative?label=release&color=6d28d9" alt="Release"></a>
  <a href="https://github.com/Magraa/YTNative/actions/workflows/ci.yml"><img src="https://github.com/Magraa/YTNative/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x86__64-0078D4?logo=windows" alt="Platform: Windows x86_64">
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
</p>
<p align="center">
  <a href="user-guide.md">Guía de usuario</a> ·
  <a href="install.md">Instalar</a> ·
  <a href="../../../FEATURES.md">Funciones</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="../../../CHANGELOG.md">Registro de cambios</a> ·
  <a href="https://github.com/Magraa/YTNative/releases">Versiones</a>
</p>
<p align="center">
  <a href="../../../README.md">English</a> ·
  <a href="../pt-BR/README.md">Português (Brasil)</a> ·
  <strong>Español</strong> ·
  <a href="../fr/README.md">Français</a> ·
  <a href="../de/README.md">Deutsch</a> ·
  <a href="../it/README.md">Italiano</a>
</p>

*Esta es una traducción del [documento original en inglés](../../../README.md). Si
difieren, prevalece la versión en inglés.*

La búsqueda muestra vídeos y Shorts juntos, como en YouTube. Haz clic en un
vídeo o Short y se reproduce en una ventana nativa con decodificación de vídeo
por hardware: sin motor de navegador, sin telemetría y sin necesidad de cuenta.
Hecho con **Rust, egui y libmpv**.

<p align="center">
  <img src="../../../assets/screenshots/watch.png" width="880" alt="Vista de reproducción de YTNative con pestañas, controles del reproductor, cola y A continuación">
</p>

## Vista previa

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/home-shorts.png" alt="Inicio con estantería de Shorts y suscripciones"><br>
      <sub>Inicio, estantería de Shorts y suscripciones locales</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/shorts.png" alt="Reproductor vertical de Shorts"><br>
      <sub>Reproductor vertical continuo de Shorts</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/profiles.png" alt="Perfiles locales e inicio de sesión opcional"><br>
      <sub>Perfiles locales separados sin necesidad de cuenta</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/miniplayer.png" alt="Minirreproductor compacto sobre la página de inicio"><br>
      <sub>Minirreproductor compacto y clasificación Para ti en este dispositivo</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../../../assets/screenshots/channel-light.png" width="76%" alt="Vista de canal en tema claro y en portugués"><br>
      <sub>Pestañas de canal, tema claro y seis idiomas de interfaz</sub>
    </td>
  </tr>
</table>

*Capturas obtenidas con el modo de demostración sin conexión integrado (`--demo`).*

## Velocidad

Desde la apertura hasta la imagen en movimiento, en un PC con Windows 10, antes
y después de los cambios de YTNative:

| Qué | Antes | Ahora |
|---|---:|---:|
| Un vídeo abierto por enlace | 7–12 s | **3–4 s** |
| Un Short pulsado en una lista | 8 s | **1 s** |
| El siguiente Short | 12 s | **1 s** |
| Un vídeo ya consultado | 7–12 s | **1 s** |

La mayor parte de la espera es encontrar los streams del vídeo. YTNative usa
una consulta más rápida y consulta los vídeos que probablemente abrirás antes
del clic. [Cómo funciona y cómo desactivarlo](user-guide.md#ejecución).

## Qué puedes hacer

| Área | En YTNative |
|---|---|
| Mirar | Vídeo dentro de la ventana, pantalla completa, modo cine, modo solo audio (para un vídeo o siempre), ventana picture-in-picture separada, Shorts verticales continuos y un minirreproductor compacto |
| Descubrir | Búsqueda combinada de vídeos y Shorts con filtros, pestañas de canal, listas de reproducción y feeds paginados |
| Mantener el control | Subtítulos (con ajuste global para activar/desactivar, tamaño y fondo), capítulos, edición de la cola, velocidad por canal, búfer de vídeo configurable, atajos de teclado, paleta de comandos (`Ctrl+K`) y controles multimedia del escritorio |
| Conservar una biblioteca | Perfiles locales separados sin cuenta, cada uno con sus propias recomendaciones, suscripciones en el dispositivo, Ver más tarde, listas locales, historial/reanudación, History sync (sincronización del historial), importación desde Google Takeout y descargas opcionales sin sesión |
| Leer y explorar | Descripciones, comentarios y adjuntos animados; transcripciones, vistas previas en la línea de tiempo, SponsorBlock y DeArrow opcionales |
| Hacerlo tuyo | Seis idiomas de interfaz (`EN`, `PT-BR`, `ES`, `FR`, `DE`, `IT`), temas claro/oscuro, paletas personalizadas y fuentes del sistema o incluidas |

Las cuentas son opcionales. La sesión del navegador se guarda en el
Administrador de credenciales de Windows, nunca en un archivo. [Lee sobre las
cuentas y los datos guardados](user-guide.md#tu-biblioteca-con-o-sin-cuenta).

## Instalación

Requiere **Windows 10 u 11 de 64 bits**, **OpenGL 2.0+**, **Rust 1.98+**,
**herramientas de compilación de C++ de Visual Studio**, **Deno** y
**libmpv 0.42+** (con Lua). Consulta la página de
[Versiones](https://github.com/Magraa/YTNative/releases) para ver las
etiquetas publicadas o compila directamente desde el código fuente en PowerShell:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

La [guía de instalación](install.md) detalla cada requisito, las herramientas
opcionales (`ffmpeg`), las actualizaciones y la solución de problemas. El código
para Linux y macOS se conserva en el árbol, pero YTNative se compila y prueba
en Windows x86_64.

## Arquitectura y contribución

YTNative está estructurado como un espacio de trabajo de Cargo por capas
(`crates/ytnative-*`) con la FFI de libmpv aislada en `ytnative-mpv`,
`#![deny(unsafe_code)]` en el resto de los crates y registros locales con
ocultación de datos privados:

- [Resumen de arquitectura](../../../docs/ARCHITECTURE.md) — capas de crates, ciclo de fotogramas y flujo de reproducción
- [Plan de implementación](../../../IMPLEMENTATION_PLAN.md) y [Hoja de ruta](../../../ROADMAP.md) — notas de diseño y trabajo pendiente
- [Cómo contribuir](../../../CONTRIBUTING.md), [Código de conducta](../../../CODE_OF_CONDUCT.md) y [Política de seguridad](../../../SECURITY.md)

## Licencia

YTNative es software libre bajo **GPL-3.0-only**. La atribución de origen
([YouTFast](https://github.com/bcosta19/youtfast) 0.15.0) y los avisos de
terceros están en [NOTICE.md](../../../NOTICE.md) y
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative no tiene relación con YouTube ni con Google.
