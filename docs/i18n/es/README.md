<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Icono de YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Una aplicación nativa y rápida de YouTube para Windows.</strong></p>
<p align="center">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
</p>
<p align="center">
  <a href="user-guide.md">Guía de usuario</a> ·
  <a href="../../../FEATURES.md">Funciones</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plan</a> ·
  <a href="../../../CHANGELOG.md">Registro de cambios</a>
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

La búsqueda muestra vídeos y Shorts juntos, como en YouTube. Haz clic en uno y
se reproduce en una ventana nativa con decodificación de vídeo por hardware:
sin motor de navegador, sin telemetría y sin necesidad de cuenta. Hecho con
**Rust, egui y libmpv**.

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

## Instalación

Instala Rust, las herramientas de compilación de C++ de Visual Studio y Deno, y
ejecuta estos comandos en la carpeta del proyecto:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

La [guía de instalación](install.md) tiene todos los pasos.

## Qué puedes hacer

| Función | En YTNative |
|---|---|
| Mirar | Vídeo dentro de la ventana, pantalla completa, modo cine, modo solo audio y un minirreproductor compacto |
| Descubrir | Filtros de búsqueda, pestañas de canal, listas de reproducción, Shorts y feeds paginados |
| Mantener el control | Subtítulos, capítulos, edición de la cola, búfer de vídeo configurable, atajos de teclado y controles multimedia del escritorio |
| Conservar una biblioteca | Suscripciones en el dispositivo, Ver más tarde, historial/reanudación, History sync (sincronización del historial) e importación desde Google Takeout |
| Leer y explorar | Descripciones, comentarios y adjuntos; transcripciones y vistas previas en la línea de tiempo opcionales |
| Hacerlo tuyo | Seis idiomas de interfaz (EN, PT-BR, ES, FR, DE, IT), temas claro/oscuro y paletas |

Las cuentas son opcionales. La sesión del navegador se guarda en el
Administrador de credenciales de Windows, nunca en un archivo. [Lee sobre las
cuentas y los datos guardados](user-guide.md#tu-biblioteca-con-o-sin-cuenta).

## Licencia

YTNative es software libre con licencia GPL-3.0-only. Los créditos y avisos
están en [NOTICE.md](../../../NOTICE.md) y
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

YTNative no tiene relación con YouTube ni con Google.
