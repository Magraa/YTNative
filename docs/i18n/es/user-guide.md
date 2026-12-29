# Guía de usuario de YTNative

[Volver a la presentación](README.md) · [Instalar YTNative](install.md)

[English](../../user-guide.md) · [Português (Brasil)](../pt-BR/user-guide.md) · **Español** ·
[Français](../fr/user-guide.md) · [Deutsch](../de/user-guide.md) · [Italiano](../it/user-guide.md)

*Esta es una traducción del [documento original en inglés](../../user-guide.md). Si
difieren, prevalece la versión en inglés.*

## Requisitos

YTNative funciona en Windows 10 y 11. El script de instalación coloca libmpv
junto al programa. **yt-dlp** puede estar ahí también o en el `PATH`. **Deno**
debe estar en el `PATH`, y también **ffmpeg** para descargas de más de 360p. Los pasos están en [Instalar
YTNative](install.md). Linux y macOS no se han probado. Iniciar sesión con el
navegador también requiere `python3` con el módulo `yt_dlp`.

## Ejecución

```powershell
ytnative.exe                                   # abre la ventana
ytnative.exe "https://youtu.be/dQw4w9WgXcQ"    # abre un enlace
ytnative.exe "rust egui"                       # o busca
```

| Tecla | Acción |
|---|---|
| Espacio, K | Reproducir o pausar |
| ←, → | Retroceder o avanzar 5 s |
| J, L | Retroceder o avanzar 10 s |
| Ctrl+← / → (Option en macOS) | Capítulo anterior / siguiente |
| Inicio, Fin; 0–9 | Principio / final; posición en decenas de porcentaje |
| ↑, ↓; M | Desplazar la página verticalmente fuera del reproductor; volumen ±5% dentro del reproductor; silenciar (los Shorts usan ↑/↓ para cambiar de vídeo) |
| C; <, >; coma, punto | Subtítulos; velocidad; fotograma anterior / siguiente en pausa |
| Shift+N, Shift+P | Siguiente / anterior en el origen de reproducción |
| I; P; T; Shift+A | Minirreproductor; ventana de imagen en imagen; modo cine; modo solo audio |
| F, doble clic | Pantalla completa |
| Ctrl/Cmd+K | Paleta de comandos (vistas, acciones del reproductor y de la página, grupos de Configuración, búsquedas recientes e historial reciente) |
| /; ? | Enfocar la búsqueda; abrir la ayuda de atajos |
| Alt+← / →; botones atrás / adelante del ratón | Navegar atrás / adelante (teclas Alt en Linux/Windows) |
| Ctrl/Cmd+R | Actualizar la página actual |
| Esc | Cerrar un menú/la ayuda/una cuenta atrás, salir de pantalla completa, salir de la página del vídeo o volver atrás |
| Ctrl/Cmd+L, Ctrl/Cmd+F, Tab, F1 | Seleccionar la búsqueda, enfocar un filtro visible, completar la sugerencia resaltada, mostrar atajos |
| Cmd+[ / Cmd+] | Atrás / adelante en macOS |
| PageUp / PageDown, Home / End | Desplazarse por página, ir a los extremos en páginas sin lista ni reproductor |
| Ctrl/Cmd+T, Ctrl/Cmd+Shift+T, Ctrl/Cmd+1–9, Ctrl/Cmd+W | Nueva pestaña, reabrir el último vídeo, elegir por número, cerrar |
| J / K, ← / → | Filas y columnas. H/L cambian pestañas del canal o se mueven horizontalmente en otras cuadrículas |
| Ctrl/Cmd+Enter, Q, W, X | En el vídeo enfocado, abrir pestaña, añadir a la cola, alternar Ver más tarde, seleccionar |
| S, =, Enter, Shift+Esc | Saltar segmento disponible, restablecer velocidad, reproducir durante la cuenta atrás, cerrar minirreproductor |

La paleta también encuentra canales, pestañas y listas locales. Sin resultados,
usa Ctrl/Cmd+Enter para buscar explícitamente en YouTube. Arrastra las pestañas
para ordenarlas o haz clic derecho para ver opciones. Reabrir recupera solo el
vídeo en la misma sesión de cuenta, con la reanudación habitual. Las pestañas
de vídeo abiertas (hasta 50) se guardan en este dispositivo y se vuelven a
abrir en segundo plano al iniciar, sin reproducción automática; quedan
excluidas de las copias de seguridad.

Mantén Espacio durante la reproducción para 2× temporal. Usa la rueda sobre el
volumen o en pantalla completa. En PiP usa M, flechas, J/L, P para volver o Esc
para cerrar. Borrar el historial, la cola, los vídeos ocultos o las velocidades
por canal requiere confirmación.

Los campos de texto y los menús conservan sus propias teclas. Los botones enfocados
se quedan con el Espacio, y un control de volumen enfocado conserva sus teclas de
flecha. Fuera del reproductor, ↑/↓ desplazan verticalmente la página activa y J/K
mueven la selección de elementos (`g`/`G` saltan al principio o al final). Mantén
pulsado el vídeo para reproducirlo temporalmente a 2×; al soltarlo se restablece la
velocidad anterior sin cambiar la velocidad guardada. La velocidad elegida con
`<`/`>` o en el menú **Velocidad de reproducción** del reproductor se recuerda
entre vídeos y reinicios; activa **Recordar para este canal** en ese menú para
guardar una velocidad para el canal actual (la velocidad del canal tiene
prioridad sobre la global, hasta 500 canales, y se puede borrar en
**Configuración → Reproducción → Velocidades de reproducción por canal**). Los
directos en el borde en vivo se mantienen a 1×; si un directo se ha rebobinado
por detrás del borde, los controles de velocidad y la pulsación larga de 2×
siguen disponibles para alcanzar el directo y vuelven a 1× al llegar al borde,
sin sobrescribir las velocidades guardadas. El menú del reproductor también
ofrece repetición, tamaño/fondo de los subtítulos, copiar un enlace con marca de
tiempo y abrir el vídeo en un navegador.

La búsqueda usa directamente la interfaz InnerTube de YouTube. **Todos**
muestra vídeos y Shorts juntos, como en YouTube; **Vídeos** y **Shorts**
muestran un solo tipo, y **Canales** y **Listas de reproducción** tienen sus
propios resultados. Los filtros de vídeo incluyen fecha, duración, estado en
directo y orden. Atrás/adelante restaura la página, la consulta, los filtros,
la selección y la posición de desplazamiento. Cada vídeo abierto desde la
página del vídeo (un vídeo relacionado, el siguiente o el anterior, o la
reproducción automática) es una página propia: Atrás vuelve al vídeo anterior,
en la misma pestaña. Esc y el minirreproductor salen de la página del vídeo a
la página desde la que se abrió. Las tarjetas tienen enlaces al canal, un menú
y acciones rápidas de Ver más tarde/cola. La cola se puede reordenar o
recortar; el minirreproductor es un recuadro de vídeo 16:9 compacto y sin marco
en la esquina inferior derecha (haz clic para volver a la página del vídeo, o
pasa el ratón por encima para ver los controles de reproducir/pausar y cerrar),
y la ventana flotante de imagen en imagen (`P` o el control del reproductor)
abre una ventana separada con controles de reproducir/pausar, cerrar y
**Devolver el vídeo a la ventana principal**. Esto devuelve la reproducción sin
pausarla; si la ventana principal sigue minimizada, restáurala manualmente. En
Wayland, la aplicación no puede mantener esa ventana encima ni traer al frente
o restaurar la ventana principal. Si tu compositor permite reglas de ventanas,
usa el ID `ytnative-pip` para mantenerla encima. La reproducción de listas
continúa más allá de la página cargada inicialmente. El historial del
dispositivo permite filtrar y quitar entradas individuales.

En una ventana ancha, Configuración muestra sus grupos en un índice a su lado: haz
clic en un grupo para desplazarte hasta él. Una fila con un interruptor se puede
pulsar en cualquier parte, no solo sobre el interruptor.

Configuración → Barra lateral elige qué botones de la barra lateral se muestran y en
qué orden (el interruptor los oculta, las flechas los mueven y Restaurar valores
predeterminados lo deshace). Cuenta y Configuración no se pueden ocultar. Vídeos que
me gustan solo aparece con la sesión iniciada; Listas de reproducción está disponible
tanto sin sesión (mostrando listas del dispositivo) como con sesión iniciada.
Las teclas numéricas del 1 al 9 abren los botones en el orden en que los muestra la
barra lateral.

Configuración → Reproducción → Minirreproductor al desplazarse mantiene un vídeo
visible en el minirreproductor de la esquina cuando te desplazas más allá de él para
leer los comentarios. Está desactivado por defecto.
Al volver a desplazarte aparece de nuevo el reproductor integrado; al hacer clic en
el minirreproductor vuelves al vídeo en la parte superior de la página. Cerrar el
minirreproductor pausa la reproducción.

Configuración → Reproducción → **Títulos de la comunidad (DeArrow)** y
**Miniaturas de la comunidad (DeArrow — envía el ID del vídeo)** están
desactivados por defecto. Los títulos de la comunidad consultan `sponsor.ajay.app`
usando solo un prefijo de cuatro dígitos hexadecimales del SHA-256 del ID del
vídeo y muestran el título original de YouTube al pasar el cursor sobre un título
reemplazado. Las miniaturas de la comunidad envían el ID de cada vídeo
directamente a `dearrow-thumb.ajay.app` y vuelven a la miniatura de YouTube cuando
no están disponibles. Todas las respuestas y miniaturas de DeArrow permanecen
solo en una caché limitada en memoria y nunca se guardan en el disco.

Configuración → Reproducción → Búfer de vídeo elige entre dos límites de caché del
demuxer: **Grande — hasta 60 s (150 / 50 MiB)** (la predeterminada, que almacena
hasta 60 segundos por adelantado para conexiones inestables y saltos cercanos
rápidos) y **Pequeño — hasta 30 s (50 / 20 MiB)** (para reducir el uso de RAM y
datos al saltar vídeos pronto).
Estos valores son máximos. El reproductor adapta el búfer a la resolución y a
la tasa de bits, y vuelve a los límites elegidos durante un minuto cada vez que
se interrumpe la reproducción. Hasta dos vídeos inactivos permanecen cargados
durante cinco minutos. Si queda poca memoria, se liberan antes, junto con las
miniaturas fuera de la vista; volver a un vídeo liberado tarda más.
El modo solo audio (`Shift+A` o el botón de los auriculares en los controles
del reproductor) transmite y decodifica solo la pista de audio (`ba/b` y
`vid=no`) del vídeo actual, y vuelve al vídeo estándar al abrir otro vídeo o
reiniciar la app. Configuración → Reproducción → **Reproducir siempre solo el
audio** (desactivado de forma predeterminada) abre así todos los vídeos y
Shorts; `Shift+A` o el botón recuperan entonces la imagen solo en el vídeo
actual. Una pestaña de vídeo a la que vuelves sigue como la dejaste, y cada
perfil recuerda su propia elección.

Configuración → Reproducción → **Preparar los próximos vídeos** (activado de
forma predeterminada) consulta los vídeos antes de que los abras, porque
encontrar los streams es la mayor parte de la espera: los dos próximos Shorts,
el siguiente vídeo de una lista en reproducción, los dos primeros vídeos y el
primer Short de una búsqueda y la tarjeta bajo el puntero. Estas consultas se
hacen sin tu cuenta, como máximo dos a la vez, y se detienen tras 30 en diez
minutos que no hayas abierto. Descansan media hora si YouTube pide una
verificación. Los subtítulos se cargan aparte cuando el vídeo ya se reproduce,
así que no lo retrasan.

Configuración → Reproducción → **Subtítulos** (desactivado de forma
predeterminada) muestra subtítulos en todos los vídeos que los tengan en tu
idioma. Si está desactivado, ningún vídeo empieza con subtítulos. El botón de
subtítulos y `C` cambian la misma opción, y quitar y poner los subtítulos no
vuelve a abrir el vídeo.

Configuración → Reproducción → **Saltar patrocinios (SponsorBlock)** está
desactivado por defecto y consulta SponsorBlock (`sponsor.ajay.app`) usando solo los
cuatro primeros dígitos hexadecimales del hash SHA-256 del ID del vídeo. Cuando está
activado, elige un comportamiento para cada una de las ocho categorías
(**Patrocinio**, **Autopromoción**, **Recordatorio de interacción**, **Intro**,
**Outro**, **Vista previa**, **Sección sin música**, **Relleno**): **Saltar
automáticamente** (predeterminado para patrocinios, autopromoción y recordatorios de
interacción), **Mostrar botón para saltar** (predeterminado para el resto de
categorías), **Solo marcar en la barra de progreso** o **Ignorar**. Los segmentos de
silenciamiento en categorías configuradas como **Saltar automáticamente** silencian
la reproducción de forma automática dentro del segmento (si no estaba silenciada
antes) y reactivan el sonido al salir, detener, abrir otro vídeo o cambiar el
silencio manualmente.

La página del vídeo también muestra la descripción (las marcas de tiempo saltan
a esa posición), los capítulos y los comentarios, cargados mediante InnerTube.
Los capítulos aparecen a la derecha del vídeo, encima de **A continuación**, y
la lista sigue la reproducción; en modo cine y en una ventana estrecha están
debajo de la descripción. Los comentarios y las respuestas también muestran
adjuntos de imagen y GIF/WebP animados. Los adjuntos usan la caché acotada de
miniaturas, se decodifican en segundo plano y solo se animan mientras están
visibles. Las páginas de canal tienen pestañas — vídeos, shorts, en directo,
listas de reproducción e información — y una búsqueda entre los vídeos del
propio canal.

Las páginas de canal incluyen un banner y el orden de los vídeos. Las listas de
reproducción muestran su portada, sus metadatos y el elemento que se está
reproduciendo. Los Shorts usan un escenario vertical con controles de
siguiente/anterior y navegación con la rueda; el siguiente entra deslizándose
hacia arriba y el anterior hacia abajo. Cuando se acaban los Shorts de la
lista, siguen los que propone YouTube, así que puedes continuar. Los vídeos
exclusivos para miembros muestran la insignia **Solo para miembros** en las
miniaturas de vídeos normales (una estrella dorada en miniaturas compactas) y
debajo del título en la página del vídeo cuando YouTube incluye la insignia; las
tarjetas de Shorts y el estante de Shorts no la muestran. La interfaz empieza en
inglés. Elige English, Português (Brasil), Español, Français, Deutsch o Italiano
en Configuración → Aspecto → Idioma; el cambio se aplica de inmediato y se
conserva entre ejecuciones, también para las notificaciones de escritorio. Las
configuraciones antiguas también usan el inglés por defecto. Los títulos de los
vídeos, los comentarios y las preferencias de subtítulos conservan sus propios
idiomas.

La página del vídeo puede mostrar una transcripción sincronizada con búsqueda y
vistas previas en miniatura en la línea de tiempo cuando YouTube proporciona los
metadatos públicos necesarios. Estas solicitudes opcionales se inician a demanda,
funcionan sin cuenta y usan descargas acotadas. La falta de subtítulos/storyboards o
una restricción de origen pueden dejar la función no disponible; la reproducción
sigue funcionando mediante libmpv.

Para vistas previas sintéticas de la interfaz, compila con `--features demo` y ejecuta:

```sh
cargo run --locked --features demo -- --demo --demo-view watch --demo-size 1280x800
cargo run --locked --features demo -- --demo --demo-view home --demo-light
cargo run --locked --features demo -- --demo --demo-view settings --demo-language pt-BR
cargo run --locked --features demo -- --demo --demo-view theater --demo-maximized
```

El modo de demostración abre una ventana aislada sin cuentas, archivos del usuario,
red, reproducción ni registro multimedia en el escritorio. Muestra estados de
ejemplo, no todas las interacciones con el backend.
`--demo-capture target/example.png` captura esa ventana y la cierra.
`--demo-maximized` inicia la vista previa maximizada. En la vista `watch`,
`--demo-aspect 4:3` (también `16:9` o `21:9`) estira la imagen sintética a otra
forma; `9:16` usa la alternativa vertical. Las vistas `watch`,
`theater` y `fullscreen` muestran esas disposiciones. Los atajos de reproducción siguen
[los atajos publicados por YouTube](https://support.google.com/youtube/answer/7631406),
con las adaptaciones para listas y Shorts descritas arriba.

Las teclas multimedia y los paneles del escritorio (MPRIS, así que `playerctl`
también funciona) controlan la reproducción, y un segundo inicio pasa un enlace o una
búsqueda a la ventana ya abierta en lugar de abrir otra.

## Tu biblioteca, con o sin cuenta

**Inicio** muestra lo más reciente de tus suscripciones — el feed de la cuenta o los
canales RSS del dispositivo — agrupado por días y paginado: desplázate hasta el final
y llega más. Los Shorts están en un estante encima de la lista: los de la cuenta los
marca YouTube, los de los canales del dispositivo vienen de sus pestañas de Shorts.

El **filtrado del feed** en **Inicio** y **Suscripciones** se ejecuta
localmente en este dispositivo: el botón persistente **Ocultar vistos** oculta
los vídeos vistos en Inicio (incluido el estante de Shorts) y de la actividad y
vistas previas de las tarjetas en Suscripciones; los menús de las tarjetas
también ofrecen **No me interesa** (oculta hasta 5.000 vídeos, descartando los
más antiguos) y **No recomendar este canal** (bloquea hasta 1.000 canales,
descartando los más antiguos), excluyéndolos de Inicio, Suscripciones y las
recomendaciones locales. Los resultados de búsqueda y la página propia de un
canal nunca se filtran. Revisa o deshaz vídeos ocultos (**Borrar**) y canales
bloqueados (**Desbloquear**) en **Configuración → Historial**.

**Sin cuenta**, YTNative guarda las suscripciones, el historial de reproducciones
(con el punto donde se dejó cada vídeo, para reanudarlo), Ver más tarde y las
listas de reproducción locales en este equipo, en `%APPDATA%\ytnative\data\library.json`,
y su configuración (calidad de vídeo, volumen, velocidad de reproducción) en
`%APPDATA%\ytnative\config\settings.json`. Crea, renombra, elimina y reordena listas del
dispositivo desde **Listas de reproducción** (marcadas como **En este dispositivo**
también con sesión iniciada), y añade o quita vídeos desde el menú **Guardar**
de la página del vídeo o el menú de las tarjetas de vídeo. El feed de inicio viene del RSS
de cada canal suscrito. Trae una biblioteca existente desde
[Google Takeout](https://takeout.google.com): selecciona YouTube y YouTube
Music, con JSON como formato del historial, e importa `subscriptions.csv` y
`watch-history.json`. Nada de esto toca una cuenta de Google. Las importaciones
aceptan archivos de hasta 64 MiB y 20,000 suscripciones únicas, y conservan las
1,000 entradas únicas más recientes del historial. El análisis y la fusión se
ejecutan en segundo plano.
Si la biblioteca cambia durante la fusión, reintenta la importación; esos cambios
más recientes nunca se sustituyen por una instantánea de importación más antigua.

En **Configuración → Historial**, **Respaldar biblioteca** exporta tus
suscripciones del dispositivo, el historial de reproducciones (incluidas las
posiciones de reanudación) y Ver más tarde como un archivo JSON versionado
(`ytnative-library.json`) mediante **Exportar biblioteca (JSON)**, o combina un
respaldo de nuevo mediante **Importar respaldo** con las mismas reglas de fusión
en segundo plano (límite de 64 MiB, hasta 20.000 suscripciones únicas, las 1.000
entradas más recientes del historial y 5.000 vídeos de Ver más tarde). Las
cuentas y sesiones nunca se exportan. **Exportar suscripciones** guarda tus
suscripciones del dispositivo como un archivo OPML 2.0
(`ytnative-subscriptions.opml`) con la URL del feed RSS de cada canal en YouTube
mediante **Exportar OPML**.

**History sync** (sincronización del historial), en Configuración → Historial, se aplica con la sesión iniciada:

- **Separate** (separado; la opción predeterminada) mantiene separadas las listas de Cuenta y Este dispositivo.
- **Merged in YTNative** (combinado en YTNative) abre el Historial en **Todos**, combinando ambas listas sin
  vídeos duplicados. **Cuenta** y **Este dispositivo** siguen disponibles como filtros.
  La búsqueda filtra la lista combinada; las notas locales de vídeo visto
  siguen viniendo de este dispositivo. No se envía nada a YouTube.
- **Merged and sent to YouTube** (combinado y enviado a YouTube) además informa de los vídeos que realmente
  empiezan a reproducirse aquí, tras dos segundos de reproducción activa, a la cuenta
  activa cuando empieza la reproducción. Los Shorts que se pasan rápidamente no se
  informan. Esto envía informes de reproducción a Google desde tu cuenta; Google
  puede tratarlo como acceso automatizado. Los informes fallidos no interrumpen la
  reproducción. La lista de la cuenta se actualiza la próxima vez que se abre el
  Historial tras un informe correcto.

La lista combinada conserva los encabezados por día de YouTube. Como el historial de
la cuenta tiene etiquetas de día en lugar de horas de reproducción exactas, el orden
entre ambas fuentes es aproximado; las etiquetas de día desconocidas conservan el
orden de la cuenta. El botón de quitar solo está disponible para los vídeos guardados
en este dispositivo y solo elimina esa entrada local.
El historial de la cuenta sigue siendo de solo lectura para las eliminaciones.
Con la sesión iniciada y el historial de la cuenta activado, la reanudación de
la reproducción y las barras de progreso de las tarjetas combinan el progreso de
la cuenta y del dispositivo — dando prioridad al día de visualización más
reciente o, en el mismo día, a la finalización y al progreso más avanzado — y
actualizan el historial de la cuenta al cargar vistas como máximo cada 5 minutos
sin interrumpir la reproducción. La opción no tiene efecto sin la sesión iniciada.

Si un archivo de biblioteca o de configuración no se puede leer, se hace una copia de
seguridad antes de poder guardar los valores predeterminados. Un fallo de lectura o
de copia de seguridad detiene el inicio en lugar de sobrescribir el original. Los
guardados al salir esperan a que terminen los guardados en curso e impiden que
instantáneas más antiguas en cola sustituyan el estado final.

**Los perfiles** mantienen separadas cosas distintas sin ninguna cuenta, por
ejemplo un perfil para estudiar y otro para la música. Créalos y renómbralos
en la página de la cuenta; cambia de uno a otro allí, con el botón redondo de
la barra superior o desde la paleta de comandos. Cada perfil tiene sus propias
suscripciones, historial, Ver más tarde, listas de reproducción, vídeos
ocultos, canales bloqueados, pestañas abiertas y temas de **Para ti**. Sin
cuenta, su **Para ti** sale de los vídeos que YouTube muestra como
relacionados con lo que viste en ese perfil y de los temas que elijas; cuanto
más ves en él, mejor se ajusta. Las opciones **Recomendaciones** y
**Reproducir siempre solo el audio** también pertenecen al perfil; el resto de
la configuración y las descargas se comparten. La cuenta en la que inicias
sesión pertenece al perfil en uso, así que un perfil también puede tener su
propia cuenta. Un perfil creado con la sesión iniciada sigue usando la misma
cuenta de Google, salvo que lo desactives junto a su nombre; su **Para ti**
empieza entonces en **Este perfil de YTNative**. La copia de seguridad de la
biblioteca contiene el perfil en uso. Puede haber diez perfiles, y al quitar
uno se borran sus listas.

**Recomendaciones**, debajo de los perfiles en la página de la cuenta, elige
de dónde sale el **Para ti** del perfil. **Cuenta de Google** muestra las
recomendaciones de YouTube para la cuenta con la sesión iniciada; si YouTube
no tiene ninguna, YTNative lo indica y no muestra otra lista en su lugar.
**Este perfil de YTNative** usa solo lo que viste en este perfil y sus temas,
incluso con la sesión iniciada. Un cambio recarga **Para ti** al instante y
vacía las listas **A continuación** que venían de la otra opción. Todo lo
visto en el perfil cuenta, también los vídeos que abriste mientras usaba
**Cuenta de Google**: para empezar de cero, crea un perfil nuevo, que puede
conservar la misma cuenta. Sin sesión, solo funciona **Este perfil de
YTNative**. Los «Me gusta», las listas de reproducción de la cuenta y la
reproducción con sesión usan la cuenta de Google con cualquiera de las dos
opciones.

**Con tus cuentas de YouTube**, cada cuenta tiene un nombre y se guarda en el
depósito de claves con su propia entrada: añade varias, cambia de una a otra desde la
página de la cuenta o con `a`, y asocia un inicio de sesión del navegador a un perfil
(`Profile 1`, `Default`, …). El feed, las suscripciones, el historial, Ver más tarde,
los vídeos que me gustan y las listas de reproducción vienen de la cuenta. YouTube no
ofrece inicio de sesión para apps como esta, así que YTNative usa la sesión que ya
tiene un navegador:

- **El login de tu navegador**: YTNative lee las cookies de YouTube del
  navegador mediante yt-dlp, y vuelve a leerlas cada vez que caducan. En
  Windows, Chrome, Edge y navegadores similares no permiten que otras apps las
  lean. En ese caso, YTNative abre una ventana aparte de ese navegador: inicia
  sesión en YouTube allí, espera a que cargue la página principal de YouTube y
  ciérrala. El perfil temporal de la ventana se borra después, y tus propias
  ventanas del navegador quedan como están.
- **Un archivo cookies.txt**: exportado desde una ventana de incógnito, lo que
  mantiene fuera la propia sesión del navegador.

La sesión vive solo en el depósito de claves del sistema (Secret Service, Keychain,
Credential Manager), nunca en un archivo ni en el registro. **Google puede tratar el
uso de una cuenta de esta forma como acceso automatizado**: se le podría pedir a la
cuenta que se verifique, cerrarle la sesión o suspenderla. Una cuenta secundaria es
la opción segura. Suscribirse y Ver más tarde del dispositivo actúan en local.
Valorar un vídeo o editar una lista de reproducción de la cuenta desde la página del
vídeo modifica esa cuenta seleccionada, y se deshace si YouTube lo rechaza. La
sincronización del historial puede además informar a esa cuenta de las
reproducciones iniciadas cuando eliges explícitamente **Merged and
sent to YouTube**; la opción predeterminada no envía informes de reproducción.

Los cambios de cuenta borran de inmediato las listas privadas y las cachés, y cierran
los menús abiertos. Las escrituras pendientes terminan en su sesión de origen antes
del cambio, y las respuestas tardías no pueden actualizar la interfaz de la nueva
cuenta. Una caducidad de sesión o un fallo de inicio de sesión también descarta las
respuestas privadas del mismo lote pendiente. No se escribe ninguna caché del
cliente en disco; solo la entrada del depósito de claves de la cuenta seleccionada
puede restaurar su sesión.

**Quitar** cierra inmediatamente la sesión de la cuenta actual y la
mantiene en la lista hasta que el gestor de credenciales confirme que se ha
eliminado su sesión. Si el gestor falla, la cuenta sigue en la lista y puedes
volver a pulsar **Quitar**.

Los registros usan categorías de diagnóstico fijas en lugar de nombres de cuenta, IDs
de vídeo, perfiles del navegador, URL o texto de errores externos. Esta ocultación
también se aplica a las dependencias y a `--verbose` / `RUST_LOG`; un registro más
detallado no desactiva la protección de la privacidad. Las descargas de miniaturas se
comparten entre la visualización y la caché en disco, con un límite de 4 MiB y cuatro
millones de píxeles cada una, y como máximo tres intentos automáticos ante fallos
transitorios. HTTP 429 respeta
`Retry-After` (segundos o fecha HTTP); los fallos de acceso renuevan la página de
comentarios original una vez por comentario sin adjuntar las cookies de la cuenta a
las descargas de imágenes. Las imágenes eliminadas,
los enlaces sin cambios/caducados, los datos no compatibles y los límites agotados
muestran un control para reintentar. Un elemento de caché dañado se puede sustituir
con independencia de las demás imágenes.
La caché en disco se recorta durante el uso a 2,000 archivos y 128 MiB; las
respuestas `no-store` solo se conservan para la visualización actual.

El registro es `ytnative.log`, en `%LOCALAPPDATA%\ytnative\data\logs`.
`ytnative.log` rota a `ytnative.log.1`; cada uno está limitado a 2 MiB. Estos
archivos cubren toda la aplicación, incluidas las categorías de fallos de
descarga de imágenes y de los decodificadores. No se suben a ningún sitio. El
mismo filtro de privacidad se ejecuta antes de stderr y de los archivos,
también para los diagnósticos de las dependencias. `--verbose` añade categorías
del modo de animación en caché/en streaming; no hay registros por fotograma. El
registro empieza cuando este binario vuelve a ser dueño de una instancia en
ejecución; recompilar no actualiza un proceso existente.

La reproducción de GIF/WebP en los comentarios usa un hilo decodificador y una
textura reutilizada por cada adjunto visible, con un máximo de dos adjuntos activos.
Los fotogramas se reducen para caber en 320×200 conservando la relación de aspecto.
Las animaciones pequeñas se guardan en caché hasta unos
8 MiB; las más largas continúan de forma secuencial en lugar de retener todos los
fotogramas a tamaño original o rechazar el clip entero al llegar a un umbral de
número de fotogramas. Las reservas controladas de fotogramas, lienzo y texturas
comparten un presupuesto de 64 MiB; la contabilidad del decodificador, las
bibliotecas y el controlador, así como la caché normal de miniaturas, son memoria
adicional del proceso.
Un fotograma que tarda más de 200 ms en decodificarse detiene la decodificación
automática posterior y conserva una vista previa; es un límite de trabajo observado,
no la interrupción de un decodificador nativo en mitad de un fotograma. Las
animaciones fuera de la pantalla se liberan, los controles de pausa detienen las
peticiones de fotogramas, y
se respetan los recuentos de bucles finitos del origen. Los fallos de decodificación
tras un fotograma correcto conservan ese fotograma como vista previa. Bloqueos
externos, contenido eliminado o un origen inutilizable pueden seguir impidiendo una
vista previa o la reproducción.

## Recomendaciones locales

En **Inicio → Para ti**, abre **Ajustes de recomendaciones locales**. Haz clic
en cualquier ficha de **Temas** o cambia la duración, la preferencia de canales
o la prioridad de clasificación para guardar al instante y recargar automáticamente
tras una breve pausa. Los
temas seleccionados buscan candidatos públicos en YouTube mediante una búsqueda
separada sin sesión — enviando a YouTube tus filtros de duración y de vídeos
recientes — y los intercalan con tu historial para que un solo canal seguido no
eclipse los temas elegidos. Solo los primeros cuatro temas predefinidos que
elijas activan búsquedas; los demás solo favorecen títulos o nombres de canales
coincidentes en la clasificación local. Abre **Intereses personalizados y términos
silenciados** para escribir intereses o términos silenciados separados por
comas (hasta 300 caracteres por campo) y pulsa Intro o selecciona **Aplicar**.
No se distingue entre mayúsculas y minúsculas: los temas seleccionados y los
intereses personalizados favorecen títulos o nombres de canales coincidentes, y
los términos silenciados ocultan los títulos coincidentes. El filtro de
duración excluye los vídeos cuya duración se desconoce. La duración solo filtra
los vídeos existentes basados en el historial. Elige un tema (o activa la
búsqueda de intereses personalizados) para obtener vídeos nuevos con la
duración elegida.

Con una sesión iniciada, las recomendaciones de YouTube siguen siendo la
opción predeterminada, y estos ajustes aparecen atenuados porque YouTube elige
los vídeos. Activa **Usar la clasificación local en vez de las recomendaciones
de YouTube** para aplicarlos al feed. Es la misma opción que
**Recomendaciones** en la página de la cuenta: al cambiar una, cambia la otra.
Activa **Buscar intereses personalizados en YouTube sin historial de
reproducción (sin sesión)** para buscar intereses personalizados si no hay un
historial de reproducción apto. Activa **Buscar intereses personalizados en
YouTube con historial de reproducción (sin sesión)** por separado para
buscarlos cuando sí lo haya. Ambas opciones permiten hasta tres términos
propios dentro del límite de cinco búsquedas de temas por actualización. Los
términos silenciados nunca salen del dispositivo.

## Avisos de nuevas subidas

Las notificaciones propias de YouTube no tienen API, así que YTNative comprueba tus
suscripciones periódicamente (cada 15 minutos por defecto; 5, 15, 30
o 60 en Configuración). La campana de la barra superior abre una lista desplazable
sin salir de la página actual; desde ahí puedes volver a comprobar o borrarla. Abrir
la campana marca los avisos actuales como vistos, pero los mantiene visibles durante
esa visita.
Los vídeos encontrados por una comprobación mientras la lista está abierta aparecen
en ella y también se marcan como vistos.
La entrada Notificaciones de la barra lateral sigue abriendo la página completa. Las
nuevas subidas también pueden aparecer como notificaciones de escritorio. Tanto las
comprobaciones como las notificaciones de escritorio se pueden desactivar en
Configuración; la primera ejecución solo pone en marcha el reloj, para que una
instalación nueva no te inunde de avisos.

## Fuente de la interfaz

Configuración → Aspecto → Fuente de la interfaz. **Sistema** (la predeterminada)
dibuja YTNative con la fuente de interfaz de tu escritorio: San Francisco en macOS,
Segoe UI en Windows y, en Linux, la fuente que tu escritorio tenga configurada
(la fuente de interfaz de GNOME, o la configuración de GTK o de KDE) o, si no, la que
indique `system-ui` de fontconfig.
**Inter** es la fuente que incluye YTNative, igual en todos los ordenadores. El
cambio se aplica al instante. Otros sistemas de escritura (árabe, chino, devanagari,
...) se dibujan con las fuentes instaladas en el ordenador en ambos casos.

En Linux, el menú muestra además las fuentes instaladas en el ordenador (las que,
según fontconfig, pueden dibujar texto en inglés): escribe en el campo del menú para
acotar la lista y elige una para dibujar la interfaz con ella. El texto en negrita y
en peso medio usa los pesos propios de la familia cuando los tiene. Si una fuente
elegida se elimina más tarde, YTNative dibuja con Inter e indica qué fuente falta;
elige otra en el mismo menú. Windows y macOS solo ofrecen Sistema e Inter.

Si la fuente del sistema no se puede encontrar o leer, YTNative dibuja con
Inter y el grupo Aspecto lo indica. **Copiar detalles** copia la versión de
YTNative, tu sistema operativo y la fuente que tu escritorio tiene configurada,
para pegarlos donde pidas ayuda. YTNative no envía nada por sí solo. El tiempo
del reproductor conserva los dígitos de ancho fijo de Inter con cualquiera de
las dos opciones, para que no baile mientras cuenta.

## Temas

Configuración → Aspecto. **Estilo de la interfaz** permite elegir en directo
entre doce estilos visuales: **Cupertino Quiet** (predeterminado), **Liquid
Glass**, **Cinema Minimal**, **Warm Studio**, **Adwaita (GNOME)**, **Fluent
Mica**, **Industrial (Braun)**, **Technical (Tiling)**, **Tactile Modern**,
**Material Tonal**, **Paper** y **Clásico** (la apariencia y el ritmo
originales). Los temas oscuro y claro integrados adaptan sus colores al estilo
elegido, mientras que las paletas personalizadas conservan sus propios colores
y adoptan las superficies, elevación tonal, esquinas, bordes, barra flotante
del reproductor y transiciones del estilo.

**Automático** es oscuro. **Oscuro** y **Claro** son los colores propios de
YTNative. Las ocho paletas compartidas (Catppuccin, Nord, Rosé Pine, Tokyo
Night y más) se instalan en `%APPDATA%\ytnative\config\themes` en la primera ejecución
como archivos JSON sencillos que puedes editar, copiar o eliminar; añade los
tuyos ahí con el mismo formato (una `base` más colores con nombre, consulta
[fastframe-theme](https://github.com/crmne/fastframe)).

## Información

Configuración → Información muestra la versión instalada de YTNative, su
licencia y el registro de cambios incluido. YTNative no se actualiza solo: para
tener una versión más nueva, actualiza esta carpeta y ejecuta de nuevo el
script de instalación.

## Descargas

Las descargas están desactivadas de forma predeterminada. Abre **Configuración
→ Descargas** y activa **Activar descargas**; la primera vez, YTNative muestra
un aviso único que recuerda descargar solo contenido que tengas derecho a
conservar (tus propios vídeos, contenido Creative Commons o de dominio público)
y que los términos de YouTube no permiten descargar otro contenido. Al pulsar
**Entiendo** se activa la función. Desactivarla más adelante pausa las
transferencias activas y en cola sin eliminar los registros ni los archivos
guardados.

Las descargas siempre se ejecutan sin iniciar sesión mediante `yt-dlp` con
`--ignore-config`, de modo que nunca se usan cookies de cuenta ni archivos
externos de configuración de `yt-dlp`.

- **Iniciar una descarga**: pulsa **Descargar** junto a **Guardar** en una
  página de reproducción para elegir un formato (**Mejor hasta 1080p**, **Mejor
  hasta 720p**, **Mejor hasta 480p**, **360p (archivo único)** o **Solo
  audio**), o elige **Descargar** en el menú contextual de una tarjeta de vídeo
  (usa la **Calidad predeterminada**). También puedes ejecutar **Descargar este
  vídeo** desde la paleta de comandos.
- **Descargas por lotes**: las listas de reproducción, **Ver más tarde** y la
  pestaña **Vídeos** de un canal muestran **Descargar todo (N)** cuando las
  descargas están activadas; omite vídeos ya descargados o en cola y limita cada
  lote a 200 vídeos con un diálogo de confirmación.
- **Selección múltiple en listas de vídeos**: las listas de vídeos (resultados
  de búsqueda, listas de reproducción, pestaña **Vídeos** de un canal, **Ver más
  tarde**, **Me gusta**, **Historial**, **Inicio** y **Suscripciones**) ofrecen
  el botón **Seleccionar**. En modo de selección, las tarjetas muestran casillas
  en lugar de abrir el vídeo: un clic alterna una tarjeta, Mayús+clic selecciona
  un rango, `Ctrl+A` (`Cmd+A` en macOS) selecciona todas las filas cargadas y
  `Esc` sale del modo de selección. La barra superior de selección ofrece
  **Descargar** (cuando las descargas están activadas, usando el mismo diálogo
  de confirmación de 200 vídeos), **Añadir a la cola**, **Ver más tarde** y
  **Borrar**.
- **ffmpeg**: combinar flujos separados de vídeo y audio (480p, 720p y 1080p,
  guardados como MP4 cuando los flujos lo permiten o MKV en caso contrario)
  requiere `ffmpeg` en `PATH`. YTNative comprueba `yt-dlp` y `ffmpeg` en
  **Configuración → Descargas → Herramientas necesarias**. Cuando falta
  `ffmpeg`, solo se ofrecen **360p (archivo único)** y **Solo audio**.
- **Subtítulos y capítulos**: cuando `ffmpeg` está disponible, YTNative incrusta
  los capítulos del vídeo automáticamente. Activar **Guardar subtítulos**
  (desactivado por defecto en **Configuración → Descargas**) también descarga
  subtítulos en los idiomas del reproductor y la pista original: con `ffmpeg` se
  incrustan en el archivo de vídeo; sin `ffmpeg` se guardan junto al vídeo como
  archivos `.vtt`, se cargan automáticamente en la reproducción sin conexión y
  se eliminan junto con el vídeo al elegir **Eliminar archivo**.
- **Cola y límites**: YTNative ejecuta **Descargas simultáneas** (1 por
  defecto, configurable de 1 a 3), espacia los inicios consecutivos entre 2 y 6
  segundos y comparte la pausa de solicitudes de YouTube. **Límite de
  velocidad** (**Desactivado** por defecto, o **1 MB/s**, **2 MB/s**, **5
  MB/s**, **10 MB/s** en **Configuración → Descargas**) limita el ancho de banda
  total dividido entre descargas simultáneas y se aplica a las descargas
  iniciadas después. Si YouTube limita las solicitudes, las transferencias pasan
  a **Esperando a YouTube** y se reanudan cuando el circuito está listo (o pulsa
  **Intentar ahora** tras la espera). Las descargas en cola se reanudan
  automáticamente tras reiniciar; las pausadas conservan sus archivos parciales
  hasta reanudarlas, mientras que cancelar elimina los archivos parciales.
  **Notificar al finalizar** (activado por defecto) muestra una notificación de
  escritorio al terminar cada descarga.
- **Indicador y página Descargas**: la barra superior muestra un indicador con
  anillo de progreso, contador activo, estado de advertencia al esperar a
  YouTube y punto de finalización. Al pulsarlo se abre un menú emergente
  compacto (hasta 5 elementos) con **Pausar todo** / **Reanudar todo** y **Ver
  todas las descargas**. La página **Descargas** (también en la barra lateral
  cuando está activada y en la paleta de comandos) agrupa los elementos en
  **Descargando**, **En cola**, **En pausa**, **Completados**, **Fallidos** y
  **Eliminando…**, con acciones para **Pausar**, **Reanudar**, **Quitar**, **Reintentar**,
  **Ver**, **Mostrar en la carpeta**, **Quitar de la lista** o **Eliminar
  archivo**. Los elementos en cola pueden reordenarse con **Subir**, **Bajar**,
  **Mover al principio** o arrastrando y soltando, sin afectar a las
  transferencias activas.
  **Quitar de la lista** conserva los archivos de una descarga completada.
  **Eliminar archivo** borra el vídeo o audio, los subtítulos guardados y la
  miniatura. **Quitar** en una descarga sin completar la detiene y elimina sus
  archivos parciales y los que ya se hayan guardado. **Limpiar completados**
  pide confirmar el número de descargas que se van a eliminar. Cada elemento
  sigue en la lista hasta que se borren sus archivos. Si falla el borrado, el
  elemento sigue disponible para volver a intentarlo.
- **Reproducción sin conexión**: abrir un vídeo descargado en cualquier parte de
  la aplicación reproduce el archivo local directamente sin `yt-dlp` ni
  solicitudes de red (el menú de calidad del reproductor se oculta para archivos
  locales). Sin conexión, la página de reproducción muestra los metadados
  guardados (descripción, capítulos, fecha y visualizaciones) con la nota **Sin
  conexión: mostrando detalles guardados**, y las miniaturas recurren a la copia
  local guardada.
- **Dónde se guardan los archivos**: los archivos multimedia se guardan por
  defecto en la carpeta Vídeos del sistema dentro de `YTNative` (se puede
  cambiar en **Configuración → Descargas → Carpeta de descargas**). Los
  registros de la cola (hasta 500 entradas) se guardan en `downloads.json`, las
  miniaturas en `<data>/downloads/thumbnails/` y los archivos parciales en
  curso en `<cache>/downloads/partial/<id>/`.

## Ayuda

Si YouTube limita las solicitudes o te pide que demuestres que no eres un bot,
YTNative pone en pausa las nuevas solicitudes a YouTube para evitar un bloqueo
más largo. El aviso muestra cuánto tiempo queda. **Reintentar** y **Cargar más**
se desactivan cuando necesitan contactar con YouTube, pero puedes mostrar las
filas ya cargadas. Cuando termine la cuenta atrás, reintenta la reproducción o
una lista, abre un vídeo o envía una búsqueda para que
una solicitud compruebe si YouTube vuelve a aceptarlas. Las solicitudes en
segundo plano solo se reanudan si la comprobación tiene éxito. La espera
empieza en dos minutos y aumenta si YouTube sigue rechazando la comprobación.

Esperar da tiempo a YouTube para retirar el límite temporal. Si el siguiente
intento sigue bloqueado, usar otra red puede ayudar: el límite puede afectar a
una dirección IP pública compartida. Cambiar de red no salta la cuenta atrás
de la aplicación.

Cuando has iniciado sesión y YouTube pide una comprobación antibot en la
reproducción sin sesión, YTNative reintenta ese vídeo una vez con tu sesión
sin pausar la aplicación y sigue usándola para la reproducción durante 30
minutos antes de volver a intentarlo sin sesión. Para esto, los directos
necesitan una cuenta leída del navegador. Si no has iniciado sesión, el error
ofrece **Iniciar sesión**. El uso sin sesión y las descargas nunca leen
cookies del navegador.

Si la reproducción con tu cuenta también falla, el reproductor dice por qué.
Cuando tu inicio de sesión está incompleto o ha caducado, ofrece **Iniciar
sesión**, y una cuenta de una ventana de inicio de sesión ofrece **Iniciar
sesión de nuevo** en la página de cuentas. Si YouTube pide una comprobación
antibot también para la cuenta, espera antes de reintentar: cada reintento
vuelve a consultar a YouTube.

YouTube rechaza los streams de un vídeo durante unos segundos después de
entregarlos (hasta su hora `available_at`). libmpv 0.42+ (con Lua) espera esa
hora; con una libmpv anterior, YTNative vuelve a intentar abrir el stream
rechazado tras 0, 1, 3 y 7 segundos, así que un vídeo puede empezar unos
segundos más tarde que con la 0.42.

Si la reproducción muestra **"No se pudo reproducir este vídeo. El reproductor
no identificó la causa. Intenta volver a abrir el vídeo."**, el stream siguió
rechazado tras unos 11 segundos de intentos, o falló otra cosa: sigue los
[pasos de solución de problemas de la instalación](install.md#si-algo-sale-mal).

Lee [CONTRIBUTING.md](../../../CONTRIBUTING.md) para informar de errores y
[SECURITY.md](../../../SECURITY.md) para problemas privados de cuentas o de seguridad.
