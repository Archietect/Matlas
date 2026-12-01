<!-- source: 9a58d2577cc9138576614290c8deba42a0f1c9e7 -->
# Cómo usar Massif {#using-massif}

[← Volver al README](../README.md)

Massif crea mapas de Minecraft Java. Das forma al terreno, lo pintas, haces crecer plantas y árboles en él, excavas cuevas, trazas ríos, caminos y aldeas, y luego lo escribes como un mundo que el juego abre tal cual. Funciona como WorldPainter (los mismos pinceles, capas y teclas, y abre archivos `.world`), y añade un generador de terreno por nodos en el espíritu de Gaea, escultura 3D de verdad, un renderizador con trazado de trayectorias y mucho más.

Esta guía recorre la aplicación zona por zona, una página por zona, en el orden en que te las encuentras: primeros pasos, la ventana, el mapa y sus herramientas, las vistas 3D, mods y bloques, importar y exportar, y después guardar, trabajar en equipo, scripts y ajustes. El lado **Terreno**, donde vive el generador por nodos, tiene [una guía propia](terrain-graphs.md). Otras páginas profundizan más:

- [Si vienes de WorldPainter](coming-from-worldpainter.md): dónde está cada una de sus herramientas en Massif, y [sus scripts](coming-from-worldpainter-scripts.md).
- [Capas](layers.md): cada tipo de capa, sus ajustes y cómo se leen las de WorldPainter.
- [Estructuras y aldeas](structures.md), y [cómo hacer un pack de aldeas](village-packs.md).
- [Importar un mundo de Minecraft](import-minecraft.md).
- [Trabajar entre varios en un mismo mapa](versioning.md).
- [Scripts](scripting.md): los scripts JavaScript de WorldPainter y la API Lua de Massif.
- [MassifScript](massifscript.md), el grafo de terreno escrito como texto, y [su referencia](massifscript-reference.md).
- [Todos los nodos del generador de terreno](terrain-nodes.md).
- [Cómo funciona Massif por dentro](internals.md).

Dentro de la aplicación, **Ayuda ▸ Ayuda de Massif** (F1) contiene esta misma guía en versión corta, con un buscador.

Una nota sobre las imágenes: las genera la propia aplicación (consulta `doc_captures_tests.rs`), con el tema oscuro. Las líneas que aún llevan la marca **📷 Captura** indican una imagen que todavía no se ha tomado, y dónde tomarla en la aplicación.

## Primeros pasos {#getting-started}

### Instalación {#install}

Hay versiones para Windows, macOS (Apple silicon e Intel) y Linux en la [página de versiones](https://github.com/M-U-C-K-A/Massif/releases). Descarga la de tu sistema y descomprímela.

- **macOS**: mueve **Massif.app** a Aplicaciones. Las versiones no están firmadas: la primera vez, haz clic derecho en Massif.app y elige **Abrir** (o ejecuta `xattr -dr com.apple.quarantine Massif.app` en Terminal).
- **Windows**: ejecuta `Massif.exe`. Si SmartScreen pregunta, elige **Más información ▸ Ejecutar de todas formas**. Massif no necesita instalador; registra los iconos de sus archivos para tu usuario la primera vez que se inicia (consulta [En el Finder y el Explorador](#in-the-finder-and-explorer)).
- **Linux**: ejecuta el binario `massif` del archivo comprimido.

Massif lee sus bloques, texturas y estructuras de **tu propio Minecraft Java**: encuentra por sí solo la instalación del launcher. Massif no incluye nada de Minecraft. Sin el juego, Massif sigue funcionando, con colores planos en lugar de texturas; puedes indicarle un jar de cliente en **Archivo ▸ Juego y mods…** (consulta [Mods y paquetes de recursos](#mods-and-resource-packs)).

Massif te avisa cuando sale una versión nueva, como mucho una vez al día (consulta [Versiones nuevas](#new-versions)); nunca descarga ni instala nada por su cuenta.

> 📷 **Captura:** el menú contextual del Finder de macOS sobre Massif.app con **Abrir** resaltado (primer inicio de una versión sin firmar).

### Tu primer mapa {#your-first-map}

1. Inicia Massif. Se abre en la [pantalla de inicio](#the-home-screen). La primera vez pregunta **¿Vienes de WorldPainter?**: **Sí** dispone la ventana como WorldPainter y configura sus teclas; **No** mantiene la disposición propia de Massif.
2. Elige **Mapa nuevo**, dale un tamaño (1.024 × 1.024 bloques está bien para un primer mapa), un **Relieve** (prueba **Colinas**) y una **Semilla**, y pulsa **Crear mapa** (o Enter).
3. El mapa se abre en el lado **Mundo**. Elige **Subir / Bajar** en el panel **Herramientas** y pinta sobre el mapa: el botón izquierdo eleva el suelo y el derecho lo hunde. La rueda cambia el tamaño del pincel.
4. Elige **Pintar terreno**, escoge un terreno en el panel **Terreno** y píntalo. **Cubierta del suelo** y **Objetos** hacen crecer hierba, flores y árboles donde los pintas.
5. Míralo en la **Vista 3D** (arrastra para girar, desplaza la rueda para acercarte, WASD para volar).
6. **Archivo ▸ Guardar** (⌘S, Ctrl+S en Windows y Linux) lo conserva como archivo `.massif`.
7. **Archivo ▸ Exportar a Minecraft…** (⌘E) lo escribe en tu carpeta de partidas guardadas de Minecraft. Abre Minecraft y el mundo estará en la lista de un jugador.

Un breve recorrido muestra la ventana la primera vez que hay un mapa abierto; **Ayuda ▸ Hacer el recorrido** lo vuelve a mostrar.

![Un mapa nuevo de Colinas en el espacio de trabajo Disposición del lado Mundo, con Subir / Bajar en la mano](images/first-map.png)

### Ejemplos {#samples}

Debajo de las formas de empezar, **Ejemplos** crea uno de tres mapas pequeños (768 bloques de lado) para que los explores al momento: **Cordillera alpina**, **Archipiélago** y **Montañas flotantes**. Ninguno viene incluido con Massif: un clic construye el mapa a partir de esa plantilla del generador de terreno (unos segundos), y se abre sin nada que guardar hasta que lo cambies.

### Por dónde seguir {#where-to-go-next}

- Si vienes de WorldPainter: [dónde está cada una de sus herramientas](coming-from-worldpainter.md), y **Ayuda ▸ ¿Dónde están mis herramientas de WorldPainter?** en la aplicación.
- Trae un mundo: un `.world` de WorldPainter, un mundo de Minecraft, un mapa de alturas o un lugar real ([Importar](#importing)).
- Crea un paisaje con nodos: [el generador de terreno](terrain-graphs.md).

## La pantalla de inicio {#the-home-screen}

Massif se abre en su pantalla de inicio, **¿Qué vas a construir?**. **Ayuda ▸ Pantalla de inicio**, o ⌘N (Archivo ▸ Mundo nuevo…), vuelve a ella desde un mapa, con **Volver a** *el mapa* (Esc) para regresar.

A la izquierda están las formas de empezar:

- **Mapa nuevo**: los ajustes de un mapa nuevo en el centro (más abajo).
- **Desde un mapa de alturas**: una imagen en escala de grises de Gaea, World Machine o un editor de imágenes (PNG de 16 bits, JPEG, OpenEXR, `.r16` o `.r32`): su **Escala** en bloques por píxel y las alturas que representan el negro y el blanco (**El negro es Y**, **El blanco es Y**). Consulta [Mapas de alturas](#height-maps).
- **Desde un lugar real**: el relieve de un lugar de la Tierra, a la escala que elijas. Consulta [Lugares reales](#real-places).
- **Abrir un mapa…**: un mapa de Massif (`.massif`).
- **Importar de WorldPainter…**: un mundo de WorldPainter (`.world`). Consulta [Importar](#importing).
- **Importar un mundo de Minecraft…**: un mundo de Minecraft Java, su carpeta o sus archivos de región (`.mca`). Consulta [Importar un mundo de Minecraft](import-minecraft.md).
- **Ejemplos**: tres mapas pequeños hechos a partir de plantillas (consulta [Ejemplos](#samples)).
- **Mapas recientes**: los mapas abiertos últimamente, cada uno con su imagen y cuándo se abrió. Haz clic derecho en uno para **Mostrar en el Finder** (**Mostrar en el Explorador** en Windows, **Mostrar en la carpeta** en Linux) o **Quitar de la lista**.
- **Ajustes** (⌘,), y una línea que nombra la nueva versión de Massif cuando la hay.

Un `.massif`, un `.world` o un mapa de alturas que sueltes sobre la ventana también se abre.

Los ajustes de un mapa nuevo están junto a una vista previa del mapa entero, tan alta como él (la cruz marca su centro), que se vuelve a dibujar mientras los cambias:

- **Ponle nombre a tu mapa**.
- **Tamaño**: ancho × fondo en bloques, en baldosas enteras de 128 bloques, hasta 65.536 (262.144 con **Ajustes ▸ Experimental ▸ Mapas más grandes**, consulta [Ajustes](#settings)). Escribe cualquier número: al pulsar Enter o salir del campo, se convierte en el múltiplo más cercano y una nota lo indica (5000 pasa a 4.992). La cadena entre los dos los enlaza para un mapa cuadrado; haz clic en ella para separarlos. La línea de debajo dice cuánto se tarda en cruzar el mapa a pie.
- **Altura**: la de Minecraft (Y −64 a 320) o más alta, en secciones enteras de 16 bloques, hasta Y 2.032 y hasta −2.032 hacia abajo (los mundos más altos vienen con un paquete de datos que escribe la exportación).
- **Relieve**: una forma de terreno (**Plano**, **Llanuras**, **Colinas**, **Montañas**, **Islas**) con la altura de su **Relieve**, el tamaño de sus **Formas** y el nivel del **Suelo**, o una plantilla **Del generador de terreno** (cordillera alpina, continentes, archipiélago…), cuyo mapa se abre entonces en el lado Terreno con sus nodos.
- **Superficie automática** (hierba, arena, roca y nieve según la altura y la pendiente) o un único terreno para todo el suelo.
- **Agua**: su **Nivel**, **Lava** en lugar de agua (opaca y brillante, con sus orillas de basalto y piedra negra chamuscados), y **Playas** de arena a lo largo del agua.
- **Bloques**: la paleta de bloques de la que están hechos los terrenos: **Vanilla**, una paleta de un mod leída para este mapa, o una tuya (consulta [Paletas de bloques](#block-palettes)).
- **Semilla**, con **Otra semilla**: la misma semilla da siempre el mismo terreno.

**Crear mapa** (Enter) lo crea.

[![Mapa nuevo seleccionado en la pantalla de inicio, con las dimensiones, los ajustes de relieve y agua, una vista previa en vivo y Crear mapa.](assets/workspaces/new-map.webp)](assets/workspaces/new-map.webp)

### El recorrido {#the-tour}

La primera vez que hay un mapa abierto en Massif, un breve recorrido muestra la ventana, en seis
pasos: los lados Mundo y Terreno, las herramientas, Ajustes del pincel, el mapa 2D, la
vista 3D, y guardar y exportar. Cada paso oscurece la ventana salvo la parte
de la que habla y dice unas palabras a su lado. **Siguiente** y **Atrás** (o las
flechas del teclado) avanzan por él; **Saltar el recorrido** o Esc lo terminan en cualquier paso. Con
**No volver a mostrar** marcado, como está al principio, no vuelve a aparecer por
sí solo; **Ayuda ▸ Hacer el recorrido** lo muestra de nuevo (sobre un ejemplo, desde la pantalla
de inicio). Massif no muestra ningún otro consejo ni ventana emergente. Con Reducir movimiento activado, la
luz salta de una parte a la siguiente en lugar de deslizarse.

Antes de él, el primerísimo inicio pregunta **¿Vienes de WorldPainter?** **Sí**
abre el espacio de trabajo WorldPainter (el mapa grande en el centro, las herramientas a la
izquierda, Terreno, Capas y Pinceles a la derecha), configura los atajos de teclado de WorldPainter
y muestra en su lugar un recorrido propio, de ocho pasos, desde donde
WorldPainter ponía cada cosa hasta donde la tiene Massif, y después lo que Massif añade.
**No** mantiene la disposición de Massif y el recorrido de arriba. **Ayuda ▸ ¿Dónde están mis
herramientas de WorldPainter?** vuelve a mostrar ese recorrido. [Si vienes de
WorldPainter](coming-from-worldpainter.md) tiene la tabla completa.

### El fondo de la pantalla de inicio {#the-home-screens-background}

Detrás está el fondo elegido en **Ajustes ▸ Apariencia ▸ Fondo de inicio**, uno de cuatro estilos:

- **Crestas**, el predeterminado: cordilleras vistas de lejos, una delante de otra, bajo un resplandor del color de acento abajo a la derecha, hechas de puntos tramados. Las cordilleras se desplazan y respiran; el resplandor palpita. **Paleta** colorea el resplandor y las cumbres (**Tema**, el color de acento, por defecto; **Brasa**, **Glaciar**, **Anochecer**, **Bosque**), **Altura** fija lo alto que se elevan las cordilleras (60 a 140 %), **Resplandor** la intensidad del resplandor (0 a 150 %) y **Cordilleras** cuántas hay (3 a 8).
- **Olas**: bandas suaves de color que suben desde abajo y se funden unas con otras. **Paleta** (**Tema**, **Flamenco**, la predeterminada, **Laguna**, **Brasa**, **Glaciar**, **Tinta**), **Escala**, **Fundido**, **Velocidad** y **Dirección**.
- **Píxeles**: las mismas olas en grandes píxeles cuadrados, con un **Tamaño de píxel**.
- **Prisma**: columnas nítidas de color que dibujan una **Forma** (**Cresta**, **Valle**, **Marea**, **Pendiente**, **Lente**), que crecen desde el lado que indica **Dirección** y se mueven como indica **Movimiento** (**Expandir**, **Reunir**, **Respirar**), con sus propias paletas (**Tema**, **Brasa**, la predeterminada, **Ultravioleta**, **Petróleo**, **Cidra**, **Hora azul**).

El texto que va encima siempre se lee bien: los colores se acercan a los de la propia página bajo el texto, y sobre Olas, Píxeles y Prisma los ajustes del mapa nuevo se apoyan en una superficie sólida. Con el tema claro los colores se suavizan en tonos pastel; en alto contraste pasan a grises tranquilos. El fondo se mueve a 12 fotogramas por segundo como mucho, y solo mientras la pantalla de inicio está delante; con **Animar el fondo** desactivado, o Reducir movimiento activado, se queda quieto.

![Ajustes ▸ Apariencia: la sección Fondo de inicio con Olas elegido y su imagen en vivo](images/settings-appearance.png)

## La ventana {#the-window}

La ventana de Massif tiene tres **lados**, que se cambian arriba a la izquierda, cada uno con sus propios espacios de trabajo, que se recuerdan tal como los dejaste:

- **Mundo**: el editor de mapas, donde pintas y das forma al mapa. Sus espacios de trabajo son **Disposición** (herramientas a la izquierda, el mapa en el centro, vista 3D, pinceles, terrenos, capas, niveles e info a la derecha), **Escultura** (un mapa grande con los pinceles y la vista 3D), **Pintura** (paletas a ambos lados del mapa), **3D** (la vista 3D ocupa el escenario), **Esculpir 3D** (el mundo en 3D con sus herramientas), **Mapas** (dos mapas lado a lado, para comparar modos de visualización), **Mínimo** (las herramientas y el mapa) y **WorldPainter** (dispuesto como WorldPainter).
- **Terreno**: el generador de terreno por nodos. Su espacio de trabajo **Generador** reúne los cuatro paneles del [generador de terreno](terrain-graphs.md), el único generador de Massif: un mapa hecho con el grafo clásico de versiones anteriores se abre ya convertido. Sus marcos se ajustan a sus nodos como en Blender, Blend, Mix colours y Terrain layers aceptan tantas entradas como haya conectadas, y el Visor del generador mantiene a mano sobre la imagen su relieve, la opacidad de la máscara y la resolución, y su cámara en el mapa.
- **Renderizar** (Beta): el mapa renderizado con trazado de trayectorias bajo un cielo real y guardado como imágenes, en los espacios de trabajo **Imagen fija** y **Animación** (consulta [Renderizar](#render)).

[![Editor de mapas anotado que muestra la huella de un pincel, biomas, una aldea y la vista previa del diorama.](assets/workspaces/map-editor.webp)](assets/workspaces/map-editor.webp)

El círculo marca la huella del pincel. El diorama de la derecha muestra la aldea a escala de bloques. [Ver a tamaño completo](assets/workspaces/map-editor.webp).

**Ajustes ▸ Apariencia ▸ Tamaño de la interfaz**, debajo de Modo compacto, hace
toda la interfaz más pequeña o más grande, el texto y los controles por igual: 90, 100, 110,
125 o 150 %. **⌘+** (⌘= en un teclado QWERTY, o el + del teclado numérico) y **⌘−**
(Ctrl en Windows y Linux) lo cambian desde cualquier sitio, también en el Grafo del generador,
y **⌘0** lo devuelve al 100 %; en un Mac **⌃** también lo hace, que es la
tecla Windows de un teclado de PC cuyo Ctrl actúa como ⌘. Mientras las teclas lo cambian,
el tamaño aparece un momento arriba a la derecha de la ventana (100 % es el predeterminado);
si se mantienen pulsadas, se detienen en 50 % y 300 %. El tamaño se conserva para la próxima vez
que se abra Massif.

**Ajustes ▸ Apariencia ▸ Modo compacto**, el primer ajuste de la página,
o **Ver ▸ Modo compacto** pone la parte superior de la ventana en una sola fila, para pantallas pequeñas: Nuevo, Abrir, Guardar y Exportar, los lados, los espacios de trabajo (desplazados de lado cuando la ventana es estrecha), luego el título del mapa como menú (Información del mundo, Punto de guardado, Versiones, Guardar como) y Versiones. Las herramientas favoritas dejan la barra y pasan al panel Herramientas, Deshacer y Rehacer al menú Editar y a ⌘Z, y la pista sobre maximizar y mover áreas pasa a la descripción emergente de los espacios de trabajo. Los huecos entre los paneles también se estrechan.

### Espacios de trabajo {#workspaces}

Los espacios de trabajo son las pestañas de la parte superior: disposiciones de paneles. **+** duplica el que está delante; haz clic derecho en una pestaña para **restablecerla** (volver a como venía; una copia vuelve a lo que era el original del que se copió), duplicarla, renombrarla o eliminarla. **Ver ▸ Restablecer espacios de trabajo** devuelve todos a como venían. La disposición se guarda y vuelve la próxima vez que se abre Massif.

### Áreas y el selector de paneles {#areas-and-the-panel-chooser}

Un espacio de trabajo está hecho de **áreas**, como en Blender. Cada área muestra un panel, y cualquier panel puede ir en cualquier área. El icono que hay antes del título de un área abre el **selector de paneles**: todos los paneles en una página, en columnas, con una línea que dice para qué sirve el que está bajo el puntero y si otra área ya lo muestra. Un área vacía muestra esa misma página.

| Sección | Paneles |
|---|---|
| **Ver** | **Mapa** (el mapa visto desde arriba, para pintar y dar forma), **Diorama** (Beta: el mapa desde arriba como lo muestra el juego, bloque a bloque, y sus cuevas), **Vista 3D** (todo el mapa en 3D, bloque a bloque), **Esculpir 3D** (construir, cavar y suavizar en 3D, o recorrerlo como un jugador) |
| **Mundo** | **Info** (lo que hay bajo el cursor), **Versiones** (los puntos de guardado del mapa: restaurarlos, abrirlos o compararlos) |
| **Herramientas** | **Herramientas** (todas las herramientas, una fila por tema), **Ajustes de herramienta** (las opciones de la herramienta en la mano), **Pinceles** (formas para el pincel y sellos de terreno), **Pinceles propios** (pinceles a partir de imágenes en escala de grises, tuyos y de WorldPainter), **Ajustes del pincel** (tamaño, intensidad, rotación y dónde pinta el pincel) |
| **Pintar** | **Terreno** (el bloque de encima del suelo), **Capas** (cubiertas del suelo, objetos y mezclas de terrenos), **Packs** (árboles, plantas y mezclas de bloques ya hechos), **Bloques** (todos los bloques del juego y de sus mods), **Biomas** (los del juego y los de sus mods), **Niveles** (niveles que añaden roca sobre el suelo o la excavan) |
| **Terreno** | **Grafo del generador**, **Visor del generador**, **Biblioteca de nodos**, **Propiedades del nodo** (consulta [el generador de terreno](terrain-graphs.md)) |
| **Renderizar** | **Vista del render**, **Sol y cielo**, **Cámara**, **Salida del render**, **Línea de tiempo** |
| **Desarrollador** | **Desarrollador** (fotogramas, memoria y procesador, en vivo): con Ajustes ▸ Desarrollador ▸ modo desarrollador activado |

![El selector de paneles abierto sobre un área, todas las secciones en columnas, el puntero sobre Capas](images/panel-chooser.png)

### Organizar las áreas {#arranging-areas}

- El menú **⋮** de un área la divide, la une con su vecina, la maximiza (Ctrl+Space) o la cierra. Mantén Shift para tener un botón de cierre de un solo clic.
- Arrastra cualquier esquina de un área hacia dentro para dividirla donde la sueltes: la nueva área se abre en el lado de esa esquina.
- Arrastra un área por su título sobre otra para moverla allí (sobre un borde: a su lado), o sobre su centro para intercambiar las dos. Arrastra los huecos entre áreas para cambiar su tamaño.
- **Desacoplar** en el menú ⋮ saca el área de la disposición a una ventana propia: muévela a cualquier sitio, a otra pantalla, cambia su tamaño por los bordes. **Volver a acoplar** en su propio menú ⋮, o cerrar su ventana, la devuelve junto al área más grande. Cualquier panel se puede desacoplar, incluidos el mapa, la Vista 3D y la Vista del render; los paneles desacoplados se guardan con su espacio de trabajo. Donde el sistema no da ventanas propias (algunos escritorios de Linux), un panel desacoplado queda flotando sobre la disposición: arrastra su título para moverlo, su esquina inferior derecha para cambiar su tamaño, y arrastra su título con Shift pulsado sobre un área para acoplarlo allí.
- Cada área de Vista 3D es una vista independiente, con su propio modo, agua y cámara: divide una para ver el mapa en dos modos lado a lado.

![El área Pinceles arrastrada por su título sobre la Vista 3D, con la zona de destino resaltada](images/area-drag.png)

### Controles de los paneles {#controls-of-the-panels}

Un deslizador es una pista fina con su valor detrás: haz clic en la pista para saltar a ese punto, arrastra el tirador (Shift: más fino), arrastra el valor de lado, o haz clic en él para escribir uno. Un área de Herramientas estrecha mantiene cada fila de herramientas en una sola línea, con el nombre de la que está bajo el puntero.

Lo que Massif está haciendo en segundo plano (guardar, exportar, las herramientas automáticas sobre todo un mapa) aparece abajo a la derecha de la ventana, sobre las áreas, con **Cancelar** para las tareas largas. Los mensajes también aparecen allí, y se desvanecen.

### Menús {#menus}

**Massif**, **Archivo**, **Editar**, **Ver** y **Ayuda** reúnen todos los comandos,
cada elemento con su atajo al lado. Un elemento aparece en gris cuando no se puede usar: lo que
actúa sobre el mapa espera mientras se muestra la pantalla de inicio, y todo salvo
Salir espera mientras hay un diálogo abierto o se está abriendo un mapa.

En un Mac están en la barra de menús de la parte superior de la pantalla, como en cualquier
aplicación de Mac, y la barra superior de la ventana solo conserva sus botones. **Acerca de Massif**,
**Ajustes…** (⌘,) y **Salir de Massif** (⌘Q) están en el menú **Massif**,
donde las aplicaciones de Mac los tienen, y **Ayuda** tiene la búsqueda de menús del sistema.
**Ayuda ▸ Unirse al Discord…** abre [el Discord de Massif](https://discord.gg/2dP7xJb655) en tu
navegador: preguntas, mapas para enseñar y `#bug-reports`.
⌘Q pregunta antes cuando el mapa tiene cambios sin guardar. En Windows y
Linux los menús están arriba a la izquierda de la ventana, con Ctrl en lugar de ⌘, y el
primero, **Massif**, hace las veces del de Mac: **Acerca de Massif**, **Ajustes…**
(Ctrl+,), **Buscar actualizaciones…** (consulta GitHub en el acto, sea cual sea la comprobación
diaria, y abre Ajustes ▸ Actualizaciones con la respuesta), luego **Pantalla completa**
(F11) y **Salir** (Ctrl+Q), que pregunta antes igual que ⌘Q.

En un Mac, salir desde el Dock (**Salir** en el menú de Massif allí) o desde
el selector de aplicaciones (⌘Tab, luego Q) pregunta igual que ⌘Q, y Massif pasa al frente
para ello. Lo mismo ocurre al cerrar sesión, reiniciar o apagar, que espera la
respuesta: **Guardar** o **No guardar**, y continúa una vez que Massif se ha cerrado;
**Cancelar**, y se detiene, con Massif y su mapa como estaban. El Mac espera dos
minutos como mucho antes de renunciar a cerrar la sesión. Si no hay cambios que guardar,
Massif se cierra al instante.

La barra de menús muestra los atajos de Archivo, Editar, Ver y Ayuda sin quedarse
con sus teclas: estas siguen llegando a la ventana, así que ⌘Z deshace en el mapa, en un campo
de texto o en Editar ▸ Minerales como antes, y ⌘C, ⌘V y ⌘A funcionan en los campos de texto.

Los menús reúnen todos los comandos, cada elemento con su atajo al lado (⌘ en un Mac es Ctrl en Windows y Linux):

- **Massif** (el menú de la aplicación en Mac; el primer menú en Windows y Linux): **Acerca de Massif**, **Ajustes…** (⌘,), **Buscar actualizaciones…**, **Pantalla completa** (F11), **Salir**.
- **Archivo**: **Mundo nuevo…** (⌘N), **Abrir…** (⌘O), **Importar mundo de WorldPainter…**, **Importar mundo de Minecraft…**, **Fusionar mapa Massif…**, **Mundo nuevo desde un mapa de alturas…**, **Mundo nuevo desde un lugar real…**, **Abrir reciente**; **Guardar** (⌘S), **Guardar como…**, **Punto de guardado…**, **Información del mundo…**, **Informe de importación…** (tras importar un mundo de WorldPainter), **Juego y mods…**; **Compartir imagen…**, **Exportar mapa de alturas…**, **Exportar región…**, **Exportar la selección como schematic…**, **Exportar a Minecraft…** (⌘E); **Run Script…**; **Importar pack…**, **Exportar pack…**.
- **Editar**: **Deshacer** y **Rehacer** (con el nombre del paso), **Seleccionar todo**, **Deseleccionar**, **Invertir selección**; **Bioma auto: todo el mapa**, **Pintura auto: todo el mapa…** (pregunta el estilo), **Reglas automáticas…**, **Suavizar terreno…**, **Coberturas de capas a suelo…**; **Todo el mapa ▸** (Erosión, Erosión térmica, Ríos, Lagos, Suavizar, Acentuar, Terrazas, Estratos, Escalar y elevar, y luego Nevada… y Cuevas…), **Reemplazar terreno…**, **Relieve de un lugar real…**, **Importar máscara…**, **Añadir imagen de referencia…**; **Minerales…**, **Analizar el mapa…**.
- **Ver**: el tema (**Seguir al sistema**, **Claro**, **Oscuro**), **Ver todo el mapa**, **Mostrar anotaciones**, **Restablecer espacios de trabajo**.
- **Ayuda**: **Ayuda de Massif** (F1), **Atajos de teclado**, **Hacer el recorrido**, **¿Dónde están mis herramientas de WorldPainter?**, **Informar de un problema…**, **Grabar el rendimiento…**, **Unirse al Discord…**, **Pantalla de inicio**.

## La vista del mapa {#the-map-view}

El panel **Mapa** muestra el mapa visto desde arriba, para pintar y dar forma. Muévelo con el botón central, Space + arrastrar o la herramienta **Desplazar**; haz zoom con Ctrl + rueda (también ⌘ + rueda en un Mac) o pellizcando en un trackpad; **Ver ▸ Ver todo el mapa** lo muestra entero. La rueda sola cambia el tamaño del pincel, como en WorldPainter (consulta [Controles](#controls) para cambiarlo). El pie del panel da las coordenadas y la altura bajo el puntero, su archivo de región y el zoom.

![La cabecera del panel Mapa: sus modos de visualización y botones de superposición](images/map-header.png)

### Modos de visualización y superposiciones {#display-modes-and-overlays}

La cabecera del mapa elige lo que muestra:

- **Terreno**: cada columna del color de su terreno, sombreada según el relieve.
- **Altura**: las alturas en una escala de colores.
- **Pendiente**: lo empinado que está el suelo, tal como lo mide el filtro de pendiente del pincel.
- **Bioma**: el bioma de cada columna, pintado o automático.
- **Relieve**: el terreno sombreado como un mapa en relieve.
- **Color real**: el mapa tal como se verá en el juego (consulta [Color real](#true-colour)).

Elegir **Pintar bioma** muestra el modo Bioma y **Pintar terreno** el modo Terreno, y la vista vuelve a la anterior cuando cambias de herramienta; **Ajustes ▸ Apariencia ▸ Cambiar la vista del mapa con la herramienta** lo desactiva.

La cabecera del mapa 2D elige lo que muestra (Terreno, Altura, Pendiente, Bioma,
Relieve, Color real) y lo que va encima: curvas de nivel, **Escalones de bloques** y la cuadrícula
de chunks (16 bloques), baldosas (128 bloques) y archivos de región (512 bloques).
Los bordes de los archivos de región son las líneas gruesas, cada región con su nombre en la
esquina tal como el juego nombra su archivo (`r.1.-2.mca`), y el pie del mapa añade
la región de la columna bajo el puntero: lo que hay que saber para fusionar mapas
región por región.

Las **curvas de nivel** se dibujan como las de WorldPainter: una línea oscura continua cada 10
bloques, y otra más fina y tenue a mitad de camino. La flecha junto a su
botón (o un clic derecho sobre él) las ajusta: el **Intervalo** (5, 10, 20, 50 o
cualquier número de bloques), su **Fuerza**, líneas **Negro** o **Blanco** (el blanco
se lee mejor sobre suelo oscuro, las sombras del modo Relieve), bordes **Nítidos** (una
línea sobre los bloques donde la altura cruza un nivel) o **Suavizar** (suaves,
siguiendo la forma del suelo), y las **Líneas finas intermedias**. Con el zoom alejado,
el intervalo crece hasta un múltiplo redondo del fijado (20, 50, 100…), para que
las líneas nunca se amontonen, y las líneas finas solo aparecen donde hay
sitio para ellas. En alto contraste las líneas se dibujan con toda su fuerza. Los
ajustes se conservan para todos los mapas.

Con **Escalones de bloques** activado, lo predeterminado, el mapa visto de cerca (un píxel o
más por bloque) se sombrea según la altura del bloque superior de cada columna,
como los mapas del propio juego: cada bloque se compara con su vecino del
lado del que viene la luz, de modo que un escalón de un bloque es una línea nítida de un bloque
de ancho, iluminada donde mira a la luz y en sombra a su pie, y las curvas
de nivel siguen los bloques. Desactivado, el sombreado sigue la altura suave a la que se
dio forma al suelo, más suave y sin los escalones. Un poco más lejos, donde un
píxel abarca 2 × 2 o 4 × 4 bloques, la luz de las laderas es la suave
y cada escalón sigue dibujando su línea encima, más fina y tenue cuanto
más lejos; más lejos aún, donde un píxel abarca 8 bloques o más, ambos son
el sombreado suave.

### Info {#info}

El panel **Info** (Mundo) es el de WorldPainter: muestra lo que hay bajo el
cursor, en el mapa 2D o en la vista 3D, y lo sigue mientras se mueve, en cuatro
partes. **Posición**: las coordenadas de la columna, su chunk y su archivo de región,
los niveles que la incluyen y si la selección la abarca. **Suelo**: su
altura (el bloque sobre el que se está de pie), el agua que tiene encima y su profundidad, su
terreno y su bioma (pintado, o el que pide el terreno en automático).
**Capas aquí**: cada capa pintada allí — su cubierta del suelo, su capa de árboles u
objetos y la que hay bajo los árboles, el tamaño de sus árboles, sus bolsas
subterráneas, sus escalones suavizados, las capas combinadas que pueden haberla pintado,
y sus anotaciones — cada una en su color, con su intensidad donde la
tiene (la proporción de columnas en las que crece una cubierta, de los cuadrados en los que hay un árbol,
de la roca que ocupan las bolsas). **Medir**: los resultados de la
[herramienta Medir](#measure), mientras hay una medición.

![El panel Info leyendo la columna bajo el puntero](images/info-panel.png)

Los datos propios del mundo — su nombre, semilla, nivel del mar, punto de aparición y paleta de
bloques, el tamaño del mapa, la memoria que ocupa y la caché del mapa, su
archivo — están en **Archivo ▸ Información del mundo…**.

**Ayuda ▸ Ayuda de Massif** (F1) abre la ayuda: todas las partes de Massif, tema
por tema, con un buscador, y los atajos de teclado.

### Imágenes de referencia {#reference-images}

Una imagen de referencia es una imagen colocada sobre o bajo el mapa 2D para calcar encima,
como la superposición de WorldPainter: un plano, un boceto, un mapa real. Solo se muestra:
nunca cambia el terreno y nunca se exporta. **Editar ▸ Añadir imagen de
referencia…**, o soltar una imagen (PNG, JPEG, WebP, BMP, TIFF o GIF) sobre el mapa, añade una donde cae; una imagen
más grande que el mapa se ajusta a él, las demás ocupan un bloque por píxel.

![Un plano colocado sobre el mapa a media opacidad, con sus tiradores visibles mientras se coloca](images/reference-image.png)

El botón de imagen de la cabecera del mapa las enumera, cada una con un ojo para mostrarla
u ocultarla y un candado para fijarla en su sitio; haz clic en una para ver sus ajustes:
**Sobre el mapa** o **Bajo él** (el relieve sombreado se funde entonces sobre ella, tanto
como opaca sea la imagen), **Opacidad**, su **Centro**, su **Escala** en
bloques por píxel y su **Rotación**, escritos a mano. Las imágenes son pasivas:
los clics y los trazos van a la herramienta en la mano, haya lo que haya debajo. Con la
herramienta **Desplazar**, o tras **Editar la colocación** en su menú (hasta la píldora **Hecho**
de la parte superior del mapa, o `Esc`), arrastra una imagen para moverla, una esquina para escalarla
(la esquina opuesta se queda fija), el pomo de encima para girarla (Shift: de 15° en 15°);
con Desplazar, arrastrar el mapa fuera de las imágenes sigue moviendo la vista. Puede haber varias. Se
guardan con el mapa por la ruta de sus archivos, y se vuelven a encontrar junto al mapa
cuando el mapa y sus imágenes se mueven juntos. Cada una se lee una vez y se guarda en
la tarjeta gráfica con mipmaps, reducida a partir de 8.192 píxeles de lado: una imagen
grande no cuesta nada por fotograma a ningún zoom.

## Las herramientas {#the-tools}

El panel **Herramientas** reúne todas las herramientas del lado Mundo, una fila por tema. Pasa el puntero por una para ver su ficha: una pequeña animación de lo que hace, y luego cada gesto y tecla. El botón izquierdo usa una herramienta, el derecho hace lo contrario (baja, borra, quita). Ajustes de herramienta muestra las opciones de la herramienta en la mano, Ajustes del pincel su pincel. Las teclas son las de fábrica; **Ajustes ▸ Teclado** las cambia (consulta [Controles](#controls)).

| Grupo | Herramienta | Qué hace |
|---|---|---|
| **Esculpir terreno** | **Subir / Bajar** (⌥H) | Eleva el suelo; botón derecho: lo baja. Consulta [Esculpir el terreno](#sculpting-the-land). |
| | **Suavizar** | Suaviza el suelo. |
| | **Aplanar** | Aplana a la altura donde empieza el trazo. |
| | **Fijar altura** | Pone el suelo a la altura objetivo. |
| | **Hacer rugoso** | Hace el suelo más rugoso; botón derecho: más suave. |
| | **Carretera** | Haz clic en puntos: una carretera pasa por ellos, Enter la construye. Consulta [Carreteras](#roads). |
| **Pintar** | **Pintar terreno** (⌥P) | Pinta un terreno, o varios mezclados por un ruido; botón derecho: vuelve al terreno propio del mapa. Consulta [Pintar terreno](#painting-terrain). |
| | **Pincel degradado** | Pinta sobre el borde entre dos terrenos: se funden a través de las bandas del degradado. |
| | **Pintar bioma** | Pinta un bioma; botón derecho: vuelve a automático. |
| | **Pintura auto** | Pinta lo que pide el terreno: roca en los acantilados, arena en las orillas… Consulta [Biomas y pintura automáticos](#automatic-biomes-and-paint). |
| | **Bioma auto** | Pone el bioma que pide el terreno: playa, bosque, picos… |
| | **Anotaciones** | Marca el mapa en color, para planificarlo: nunca se exporta. Consulta [Anotaciones](#annotations). |
| **Seleccionar** | **Selección rectangular**, **Selección elíptica**, **Selección de lazo**, **Pincel de selección** | Marca la parte del mapa que cambian las demás herramientas. Consulta [Selecciones](#selections). |
| **Decoración** | **Cubierta del suelo** | Pinta lo que crece: hierba, flores, nieve… Consulta [Cubiertas del suelo](#ground-covers). |
| | **Objetos** | Pinta dónde hay objetos: árboles, rocas… Consulta [Objetos personalizados](#custom-objects). |
| | **Tamaños de árboles** | Marca dónde crecen arbustos y árboles pequeños, medianos o grandes. Consulta [Capas](#layers). |
| | **Bolsas subterráneas** | Pinta bolsas de otros bloques en la roca bajo el suelo. |
| | **Suavizado** | Pinta dónde Suavizar terreno construye la superficie del terreno con bloques parciales, o dónde no. |
| | **Capa combinada** | Pinta varias capas a la vez: un terreno, un bioma, una cubierta, árboles, bolsas. |
| | **Estructuras** | Aldeas y estructuras del juego, colocadas con un clic. Consulta [Estructuras y aldeas](#structures-and-villages). |
| | **Edificio** | Un edificio de una aldea colocado desde un pack: seleccionar, mover, girar, cambiar. |
| **Agua** | **Pincel de agua** | Pone agua bajo el pincel; botón derecho: la quita. Consulta [Agua](#water). |
| | **Inundar** (⌥F con las teclas de WorldPainter) | Llena una cuenca de agua; sobre el agua, la sube un bloque; botón derecho: la baja; Shift: la vacía. |
| | **Río** | Haz clic en un nacimiento: el agua encuentra su camino cuesta abajo. Consulta [Ríos](#rivers). |
| **Subsuelo** | **Capa** | Edita el mapa capa a capa, cortado a una altura (Page Up, Page Down). Consulta [Cuevas](#caves). |
| | **Cuevas** | Pinta dónde una capa de cuevas excava sus cuevas. |
| | **Bioma por altura** | Pinta cualquier bioma entre dos alturas (cuevas frondosas, cuevas de espeleotemas, la oscuridad profunda), o por encima del suelo, siguiéndolo. |
| **Niveles** | **Sellar losa**, **Borrar losa** | Añade roca al nivel activo, o la borra. Consulta [Niveles](#levels). |
| **Navegar** | **Desplazar** | Mueve el mapa (también: botón central, Space). |
| | **Cuentagotas** (⌥Y) | Toma lo que hay bajo el cursor para pintar con ello. Consulta [El cuentagotas](#the-eyedropper). |
| | **Medir** | Mide la longitud, las alturas y las pendientes de una línea, o el tamaño, el volumen y la cobertura de un área. Consulta [Medir](#measure). |
| | **Alcance de viaje** | Anillos alrededor del puntero: hasta dónde llegan los jugadores en un tiempo dado. Consulta [Alcance de viaje](#travel-range). |
| | **Punto de aparición** | Fija dónde aparecen los jugadores en el mundo. Consulta [El punto de aparición](#the-spawn-point). |

Las herramientas nuevas de esta versión van marcadas en el panel hasta que las pruebas por primera vez. En el panel **Esculpir 3D** las mismas herramientas funcionan en 3D, con tres propias: **Esculpir**, **Cavar** y **Suavizar** (consulta [Esculpir 3D](#3d-sculpt)).

![El panel Herramientas, con el puntero sobre Pincel degradado y su ficha](images/tools-panel.png)

### Fichas {#cards}

Pasa el puntero por una herramienta y aparece su ficha: una pequeña animación en bucle de la herramienta
trabajando sobre un trozo de terreno dibujado como el mapa — una colina que se eleva bajo el pincel,
flores que se extienden, árboles que crecen donde se pintan, un río trazado
punto a punto y excavado, agua que sube en una cuenca —, y luego lo que hace, lo que
hace con ella cada gesto y tecla, y una observación. La ficha de un pincel muestra el
terreno que eleva, sombreado y con curvas de nivel sobre un bloque de suelo, girando despacio
de un lado a otro, para que su forma se distinga con facilidad. (Como en el fork de
WorldPainter del usuario, del que vienen estas fichas.)

## Pinceles {#brushes}

Los pinceles funcionan como en WorldPainter. Un pincel tiene una forma (uno de los doce
pinceles incorporados, un sello de terreno o una imagen), un radio, una intensidad y
una rotación:

![Ajustes del pincel con Límites de altura activado: el corte lateral del mapa muestra la franja sobre la que actúa el pincel](images/brushes.png)

- **Pinceles incorporados**: círculo o cuadrado con un perfil Constante, Lineal, Seno,
  Meseta, Punta o Cúpula.
- **Sellos de terreno**: pinceles de mapa de alturas generados para formas del relieve; úsalos
  con Subir para estampar un pico, con Bajar para excavar un valle.
- **Pinceles propios**: imágenes en escala de grises (el blanco pinta, el negro no),
  estiradas sobre el pincel. Massif lee su propia carpeta `brushes` (cada
  subcarpeta es un grupo) y las carpetas de pinceles de WorldPainter, donde están.

Las operaciones de pincel se ejecutan baldosa a baldosa en paralelo, así que incluso un pincel de 8.000 bloques
de diámetro sigue respondiendo bien y gasta poca memoria.

El contorno sobre el mapa es exacto: con el zoom acercado, sigue los bloques que el pincel
va a cambiar, bloque a bloque; con el zoom alejado, un pincel propio se contornea siguiendo
cada píxel de su imagen. Dentro, el pincel muestra con qué fuerza presiona:
el mapa es más claro donde presiona más, con una línea donde su fuerza
es un cuarto, la mitad y tres cuartos: los anillos de un pincel redondo suave,
los picos de un sello de terreno.

Las **Brush options** (en Ajustes del pincel) limitan dónde actúa cada pincel, a partir de
lo que muestra el mapa:

- **Límites de altura**: a una altura o por encima, a una altura o por debajo, entre dos
  alturas o fuera de ellas, con un fundido opcional de 4 bloques. Una imagen muestra el mapa de
  lado, cortado de oeste a este por su punto más alto, con el mar
  en azul y las alturas en una escala a su lado: el terreno a las alturas sobre las que
  actúa el pincel, entre las líneas de los límites, va en el color de acento. Cada límite es
  una línea horizontal, que se arrastra arriba o abajo (Shift: con precisión) o se escribe.
  Debajo, la proporción del mapa sobre la que actúa el pincel.
- **Solo en / salvo en**: terrenos, biomas, agua o tierra firme, y capas:
  cubiertas del suelo (helechos, hierba alta, Frost…), capas de árboles y objetos, las
  capas bajo los árboles, bolsas subterráneas y anotaciones. Como en
  WorldPainter, **solo en** exige a la vez cada tipo de la lista: una cubierta
  del suelo y un terreno (festuca de prado y tierra) significa esa cubierta sobre ese
  terreno, y en ningún otro sitio; dos de un mismo tipo que no pueden compartir columna (dos
  terrenos, dos biomas, dos cubiertas del suelo) significan cualquiera de los dos. **Salvo en** se mantiene
  fuera de todo lo que enumera. **Añadir**
  abre una lista con buscador, por nombre o tipo, ordenada de tres maneras: **En el
  mapa** (primero lo que contiene el mapa, luego el resto), **Recientes** (primero lo que
  se ha puesto en los filtros últimamente) o **A–Z**. El **cuentagotas** que hay al lado
  elige sobre el mapa, como el «seleccionar en el mapa» de WorldPainter: haz clic en él, y luego en un
  punto del mapa 2D o de la vista 3D; lo que hay allí — su terreno, bioma,
  agua o tierra y cada capa — aparece junto al puntero, y el que pulses
  pasa a ser el filtro. Es de un solo uso: después vuelves a tener el pincel en la mano, y
  Esc suelta el cuentagotas.
- **Pendiente**: por encima o por debajo de un ángulo. Las pendientes son la tendencia de la ladera
  (un plano ajustado sobre 9 × 9 columnas), no los escalones entre bloques sueltos;
  el modo Pendiente del mapa y de las vistas 3D usa la misma medida (en 3D, las paredes
  de una columna también toman su color, como en Altura y Bioma).
- **Orientación**: solo las pendientes vueltas hacia un lado dado, con un margen de ángulo:
  el lado que ilumina el sol, el lado en sombra. Una brújula fija la
  dirección (norte arriba, como en el mapa); **Sol** y **Sombra** la toman de
  la luz del mapa. El suelo llano no mira hacia ningún lado. Nieve en las laderas
  norte, musgo a la sombra, roca blanqueada al sol: un trazo para cada cosa.
- **Curvatura**: hondonadas o abultamientos, más profundos que un número de bloques en comparación
  con las columnas de alrededor.

Las opciones se leen por cuadrados de 4 × 4 baldosas en paralelo, cada uno con el
anillo de columnas a su alrededor que necesitan sus pruebas, para que un pincel de cualquier tamaño ocupe
poca memoria; las pendientes se ajustan a partir de sumas a lo largo de las filas, y luego de las
columnas, unas pocas sumas por columna en lugar de las 81 del cuadrado.

### Lápiz {#pencil}

**Lápiz** (Ajustes del pincel) dibuja como el Lápiz de WorldPainter: una línea dura, a
toda fuerza, que sigue al ratón bloque a bloque, sin huecos
por rápido que se mueva, con la herramienta que tengas en la mano: terreno, una capa, un
bioma, la altura. Con un bloque de ancho, sus bloques se unen por los lados, nunca
solo por una esquina (una línea «continua», como la quieren los caminos y los muros);
**Ancho** la hace de 3, 5 o más bloques de ancho.

La rueda cambia el tamaño del pincel; **Alt** y la rueda lo giran, como en
WorldPainter (también ⌘ y la rueda en un Mac, Ctrl + Shift en los demás), 5° por
muesca, 1° con Shift; Ctrl y la rueda hacen zoom en el mapa.

## Selecciones {#selections}

Como en WorldPainter y en los editores de imágenes, una selección marca la parte del mapa
que cambian las herramientas. La fila **Seleccionar** del panel Herramientas tiene cuatro herramientas:

![Una selección de lazo dibujada alrededor de una colina, con los ajustes de las herramientas de selección junto al mapa](images/select-tools.png)

- **Selección rectangular** y **Selección elíptica**: arrastra sobre el mapa.
- **Selección de lazo**: dibuja alrededor de una zona; al soltar se cierra.
- **Pincel de selección**: pinta la selección con el pincel actual; el botón
  derecho (o Alt) la quita. El borde suave del pincel difumina lo que
  pinta.

Shift o ⌘ (Ctrl en Windows y Linux) mientras arrastras añade la forma a la
selección, Alt o el botón derecho la resta, y ambos a la vez conservan solo lo que tienen en común las dos.
Sin ninguna tecla, la forma hace lo que indican los botones **Nuevo · Añadir · Restar ·
Intersecar** de Ajustes de herramienta (Nuevo por defecto). Para borrar la
selección, haz clic derecho en el mapa, pulsa Esc o pulsa **Borrar** junto a esos
botones (también ⌘D); en el modo Nuevo, un clic sin arrastrar también la borra.
Esc descarta primero una forma que se esté dibujando. Las teclas que añaden y restan se pueden
cambiar en Ajustes ▸ Teclado.

En cuanto hay algo seleccionado, todo lo que edita el mapa se ciñe a ello:
cada pincel (esculpir, pintar, cubiertas, objetos, agua, niveles, las herramientas 3D
usadas sobre el mapa), el relleno de Inundar (se detiene en el borde de la selección), **Bioma
auto** y **Pintura auto** sobre todo el mapa, la pintura por ruido sobre todo el
mapa, y **Editar ▸ Todo el mapa** (erosión, ríos, terrazas…). Nada cambia
fuera de ella; un trazo totalmente fuera no hace nada, y un breve aviso al
pie de la ventana lo dice una vez por trazo, con cómo volver a actuar en todas partes
(Esc con una herramienta de selección, o Editar ▸ Deseleccionar).

**Difuminado.** Una selección pondera cada columna desde totalmente dentro hasta totalmente fuera.
**Difuminar** en Ajustes de herramienta funde las formas nuevas a lo largo de ese número de bloques a cada
lado de su borde (hasta 64), y **Difuminarla** suaviza la selección que ya
hay. Un pincel actúa sobre un borde difuminado tanto como indica su peso: subir 10
bloques sube el centro del borde unos 5. La pintura que fija un valor (un
terreno, un bioma) lo fija en esa proporción de las columnas, de forma dispersa.

**Seleccionar por** elige columnas en todo el mapa, tal como las leen los filtros del pincel:
un terreno (el elegido en Terreno o Bloques), una franja de alturas, o
pendientes más empinadas o más suaves que un ángulo. Se combina con la selección como indican los
botones de modo, así que «la hierba entre 70 y 90» es una selección por Terreno,
y luego una por Altura con Intersecar.

**Todos**, **Invertir** y **Deseleccionar** están en Ajustes de herramienta y en el menú Editar
(⌘A, ⇧⌘I, ⌘D; Ctrl en Windows y Linux). Cada cambio de la selección es un
paso que se puede deshacer.

El mapa muestra la selección como un contorno discontinuo cuyos trazos avanzan; con
Ajustes ▸ Accesibilidad ▸ Reducir movimiento se quedan quietos. La selección se
guarda en el archivo `.massif`, en una sección que las versiones anteriores ignoran. **Exportar**
ofrece **Solo la selección** cuando la hay: solo se escriben las baldosas de
128 × 128 bloques a las que llega la selección, y los jugadores aparecen dentro
de ella, una forma rápida de probar una parte de un mapa grande en el juego.

## Esculpir el terreno {#sculpting-the-land}

El grupo **Esculpir terreno** da forma a la altura del suelo, con el pincel elegido en **Pinceles** y ajustado en **Ajustes del pincel**:

- **Subir / Bajar**: el botón izquierdo eleva el suelo bajo el pincel y el derecho lo baja, según la intensidad y la forma del pincel. Con un sello de terreno del panel Pinceles, un clic estampa un pico (o excava un valle con el botón derecho).
- **Suavizar**: iguala el suelo, bloque a bloque. Su fuerza y su alcance están en Ajustes de herramienta.
- **Aplanar**: nivela el terreno a la altura donde empieza el trazo (más abajo).
- **Fijar altura**: pone el suelo a la **Target height** de Ajustes de herramienta (el cuentagotas de al lado toma la altura bajo el cursor).
- **Hacer rugoso**: hace el suelo más rugoso; el botón derecho lo suaviza.
- **Carretera**: una carretera nivelada en el terreno (consulta [Carreteras](#roads)).

Cada trazo es un paso que se puede deshacer. Los pinceles se ejecutan baldosa a baldosa en paralelo, así que un pincel de miles de bloques de diámetro sigue siendo fluido. Las mismas herramientas esculpen en 3D en el panel Esculpir 3D, donde Subir / Bajar empuja la superficie a lo largo de su pendiente hasta formar salientes (consulta [Esculpir 3D](#3d-sculpt)).

[![Subir / Bajar con el contorno de un pincel propio sobre el terreno y su mapa de alturas visible a la derecha.](assets/workspaces/raise-lower.webp)](assets/workspaces/raise-lower.webp)

Con **Subir / Bajar** seleccionado, el contorno blanco muestra la huella del pincel. Mantén pulsado el botón izquierdo del ratón para elevar el suelo o el derecho para bajarlo.

### Aplanar {#flatten}

Aplanar nivela el terreno a la altura donde empieza el trazo, como en
WorldPainter. Sus opciones en Ajustes de herramienta:

- **En ambos sentidos** (lo predeterminado) sube lo que está por debajo de esa altura y baja
  lo que está por encima.
- **Solo subir** rellena las hondonadas hasta esa altura y deja el terreno
  que está por encima como está; **Solo bajar** recorta el terreno que sobrepasa esa altura y
  deja las hondonadas.
- **Aplicar tema** vuelve a pintar el terreno que aplana con el terreno que pide su nueva
  altura (arena junto al mar, hierba, roca y nieve más arriba), como hace
  Pintar terreno con Alt.

## Pintar terreno {#painting-terrain}

Un **terreno** es aquello de lo que está hecha la superficie del suelo: hierba, arena, piedra, una mezcla de bloques o cualquier bloque del juego o de un mod. **Pintar terreno** pinta uno. Ajustes de herramienta fija cómo:

- **Un terreno**: el que aparece arriba en sus ajustes, elegido allí, en el panel **Terreno**, en el panel **Bloques** o con Alt + clic en el mapa.
- **Ruido**: varios terrenos o bloques a la vez, mezclados por un ruido (consulta [Pintura por ruido](#noise-painting)).
- **Zonas**: cada columna toma el terreno que piden su altura, su pendiente y su agua (más abajo).
- **Degradado**: terrenos fundidos a través de un límite (consulta el Pincel degradado más abajo).

El botón derecho devuelve el suelo al terreno propio del mapa. **Pintar bioma** pinta del mismo modo un bioma del panel **Biomas**, y su botón derecho vuelve a automático.

![El espacio de trabajo Pintura con Pintar terreno en la mano](images/painting-workspace.png)

### Elegir el terreno {#picking-the-terrain}

El terreno que pone Pintar terreno aparece arriba en sus Ajustes de herramienta,
con su imagen: un clic sobre él abre una lista con buscador, con primero los terrenos elegidos
últimamente, luego los terrenos del mapa y luego cada bloque completo del
juego (un bloque se convierte en terreno del mapa la primera vez que se elige).
Los paneles Terreno y Bloques también lo eligen, y Alt + clic elige el que está bajo
el cursor en el mapa.

**Las categorías del panel Terreno son tuyas.** Sus terrenos se listan por
categoría (Grass & Soil, Stone, los Importado de un mundo de WorldPainter…), y cada una
se pliega con un clic en su título. Arrastra un terreno a otra categoría, o
haz clic derecho sobre él ▸ **Mover a**, para clasificarlo allí, o en una **Nueva categoría…**
a la que se pone nombre en el acto. Haz clic derecho en una categoría para renombrarla (o doble clic en su
título), subirla o bajarla, ocultar sus terrenos o eliminarla (sus terrenos
pasan a Other; no se quita ninguno). **Ocultar de la lista** saca un terreno de
las listas sin tocar el mapa: aparece bajo **Ocultos**, al
final, donde **Mostrar en la lista** lo devuelve. Arrastra un terreno sobre
otro para ponerlo antes o después de él (según la mitad sobre la que lo sueltes; una
línea de color de acento muestra dónde), en su categoría o en otra, como un solo paso que se puede
deshacer; el orden solo cambia las listas, nunca la exportación. Haz clic derecho en un
terreno ▸ **Color en el mapa** para elegir su color en el mapa 2D y en sus
muestras; **Auto** le devuelve su propio color, a partir de sus bloques. El mapa
conserva sus categorías, su orden, el orden y los colores de los terrenos y los
terrenos ocultos.

**Ajustes del terreno.** Clic derecho en un terreno ▸ **Ajustes…** (o doble clic
sobre él) abre sus ajustes, como el diálogo Custom Material de WorldPainter, para cualquier
terreno, también los que trajo un mundo de WorldPainter: su **Nombre**, su **Color
en el mapa**, y cómo se mezclan los bloques de su superficie: **Ruido** (cada bloque por
su cuenta, según su cantidad), **Manchas** (el bloque más común por todas partes, y cada
uno de los demás en manchas redondeadas, tantas como pide su cantidad; **Tamaño de las manchas** en
bloques, **Variación** para hacerlas más grandes aquí y más pequeñas allá,
**Rugosidad** para deshilachar sus bordes) o **Capas** (franjas por altura, cada
bloque con tantos bloques de grosor como su cantidad, desde Y 0; **Repetir** las repite, inclinadas
según un **Ángulo X** y un **Ángulo Z**), y la **Profundidad** de la superficie.
Debajo, sus bloques con su **Cantidad** (su **Grosor** en Capas) y
su proporción; ✕ quita uno, y un id de bloque o una búsqueda entre los bloques del juego y
de los mods añade otro. La **Vista previa** muestra la mezcla desde arriba y
de lado mientras la cambias. **Aplicar** fija el terreno, en un paso que se puede
deshacer; las capas bajo la superficie se quedan como están.

**Los bloques de tu juego y tus mods, como terrenos.** Debajo de los terrenos del mapa,
**De tu juego y tus mods** enumera los bloques que forman suelo, por origen y
categoría (Minecraft · Piedra, Conquest Reforged · Tierra, arena y nieve…), con cada
grupo plegado al principio: cubos opacos completos de piedra, tierra, madera o construcción,
no cristal, lámparas, muebles, puertas, losas ni plantas. Haz clic en uno para pintar con
él: se convierte en un terreno del mapa, en la categoría de su grupo, y aparece
entre los terrenos a partir de entonces (un bloque que ya es terreno del mapa no se
lista dos veces). **Cada bloque** enumera también los demás, y una búsqueda recorre
todos los bloques. Cuando se han leído los mods, los terrenos
**Importado** de un mundo de WorldPainter se ordenan con un clic (**Ordenar … terrenos importados por
mod y tipo**, arriba del panel) en las categorías de sus
bloques; los que tienen un bloque que no se ha leído se quedan en Importado. El panel Bloques
sigue enumerando todos los bloques, para quien quiera el catálogo completo.

**Un mundo de WorldPainter hecho con los bloques de un mod.** El informe de importación nombra
los mods de cuyos bloques está hecho el mundo y que aún no se han leído, y
ofrece leerlos primero (desde una instancia encontrada en este ordenador, o con
**Juego y mods…**): sus colores reales, la ordenación de los terrenos importados
y las coberturas de capas convertidas en suelo con los bloques del mod.

### Despintar {#unpainting}

El botón derecho de Pintar terreno devuelve el terreno al terreno propio del mapa:
aquel con el que se rellenó un mapa nuevo (**Un terreno** en los ajustes
del mapa nuevo), o, en un mapa creado antes de que Massif lo guardara, el que cubre casi
toda su tierra firme. Ajustes de herramienta ▸ **Botón derecho** lo muestra; un clic sobre
él abre la lista de terrenos y bloques para elegir otro, que se guarda con el
mapa. En un mapa cuyos terrenos salieron de su altura, o con **Por altura**,
el botón derecho vuelve a poner lo que piden las zonas del mapa (consulta
[Zonas](#zones)). En Esculpir 3D, el inverso de Pintar hace lo mismo.

### Cuando la pintura no se ve {#when-the-paint-does-not-show}

Algunas partes del mapa pueden conservar su aspecto bajo un trazo. Cuando el trazo
termina, un aviso al pie de la ventana dice qué parte de él no muestra ningún cambio,
y por qué:

- **Una cubierta del suelo está sobre el terreno.** Una cubierta que pone bloques sobre
  el suelo (arena, grava, capas: las cubiertas del suelo personalizadas de un mapa de WorldPainter
  entran así) se queda encima de cualquier terreno que se pinte debajo
  de ella, en el mapa y en el juego. El terreno se pinta igualmente.
  Borra la cubierta con el botón derecho de **Cubierta del suelo**, u ocúltala en el
  panel Capas para ver el terreno que hay debajo.
- **Hay un nivel por encima del que se pinta.** Elige ese nivel en el panel Niveles
  para pintarlo.
- **Una capa está bloqueada.** Cubierta del suelo y Objetos dejan los bloques de una capa bloqueada
  como están: desbloquéala en el panel Capas.
- **El filtro del pincel** (Solo en, Salvo en, las alturas, las pendientes)
  deja fuera las columnas que no deja pasar.
- **La capa está oculta** en el mapa: está pintada, y se ve en cuanto se vuelve a
  mostrar.

El panel Info dice lo mismo de la columna bajo el cursor, para la herramienta
en la mano.

### Reemplazar terreno {#replace-terrain}

**Editar ▸ Reemplazar terreno…** pinta cada columna de un terreno con
otro, en todo el mapa, o solo en la selección cuando la hay
(según su peso). Elige el terreno que se reemplaza y aquel en el que se convierte, cada uno
en una lista por categorías con buscador; **Sustituir** recorre el mapa y es
un paso que se puede deshacer. Así es como dos terrenos hechos del mismo bloque (uno Importado de un
mundo de WorldPainter y el propio de un mod) se convierten en uno: el terreno
reemplazado sigue entre los terrenos del mapa, para ocultarlo de las listas
del panel Terreno. Clic derecho en un terreno del panel Terreno ▸ **Reemplazarlo…** abre
la misma ventana con ese terreno elegido.

### Zonas {#zones}

Las **Zonas** de Pintar terreno (entre **Un terreno**, **Ruido**, **Zonas**,
**Degradado**) pintan cada columna con el terreno que pide su zona: según la
altura de su bloque superior, su pendiente y el agua que tiene encima. El botón derecho
con **Por altura** vuelve a poner lo mismo. Las zonas aparecen bajo **Zonas** en
Ajustes de herramienta, cada una con dónde se aplica (`y 140–200 · under 50°`, `under
water, 4–6 deep`), leídas de arriba abajo: la primera zona que toma una columna
la pinta, y una columna que no toma ninguna zona conserva su terreno. **Bordes irregulares**
rompe las líneas entre zonas, unos bloques hacia arriba y hacia abajo.

Preajustes de partida:

- **Clásico**: como se pinta un mapa nuevo: hierba, arena junto al agua, roca en
  los acantilados, suelo rocoso y luego nieve en lo alto.
- **Llanuras**: hierba, tierra gruesa en las pendientes más empinadas, roca en los acantilados.
- **Montaña**: hierba abajo, grava en las pendientes empinadas, piedra en los acantilados y
  por encima del límite de los árboles, nieve en las cumbres.
- **Mesa**: arena roja en lo llano, franjas de terracota de todos los colores subiendo por las
  pendientes, tierra gruesa en las mesetas altas.
- **Desierto**: arena, arenisca en las pendientes y bajo el agua.
- **Taiga**: podsol, grava junto al agua, tierra gruesa en las pendientes, piedra en
  los acantilados, nieve en lo alto.
- **Costa**: arena junto al agua, grava y piedra en los acantilados marinos, hierba
  tierra adentro.

**Editar estas zonas** convierte el preajuste en propio del mapa (**Personalizado**): haz clic en una zona
para cambiar su terreno (la misma lista de arriba), si está en tierra firme o
bajo el agua, sus alturas (Y en el mapa) o su profundidad bajo el agua, y
su pendiente en grados; súbela o bájala, quítala, o **Añadir una zona**.
Las zonas se guardan con el mapa; el botón del disco las guarda con un nombre en
los ajustes, para pintar otros mapas con ellas (**Guardado**).

Bajo el agua nunca se pinta nada que solo crezca al aire libre —
hierba, podsol, micelio, musgo, nieve —, diga lo que diga una zona: lo toman las zonas hechas
para bajo el agua, o si no, los lechos del juego según la profundidad: arena, luego
arcilla, tierra, y grava a gran profundidad. Un lago por encima del mar también está bajo el agua.
Bajo un mar de lava, piedra negra y basalto. (La exportación ya pone tierra
en lugar de hierba, podsol o micelio donde haya agua encima.)

### Pincel degradado {#gradient-brush}

![El editor del Pincel degradado con el degradado del boceto de los terraformadores: musgo, tierra gruesa, podsol y hierba en una barra con sus texturas, las paradas y los puntos medios debajo, la marca del borde encima, una transición de manchas elegida, y un parche y una franja que muestran el resultado](assets/renders/gradient-editor.jpg)

![Los Ajustes de herramienta del Pincel degradado junto al mapa](images/gradient-brush.png)

El **Pincel degradado** (en las herramientas de Pintar, junto a Pintar terreno: una muestra
que se desvanece, marcada con un punto hasta que se prueba por primera vez; o **Degradado** en la
parte superior de los Ajustes de herramienta de Pintar terreno, junto a **Un terreno** y **Ruido**)
funde dos terrenos a lo largo de su borde en lugar de dejar una línea dura. Pinta primero los
terrenos de base — manchas de roca en la hierba, un hoyo oscuro — y luego arrastra el
Pincel degradado sobre el límite: roca, luego un borde de otros bloques, luego
hierba.

Un degradado es una lista de terrenos en **bandas** de tantos bloques, A → B → C →
D, y entre cada dos, una **transición**:

- **Corte limpio**: una línea limpia.
- **Ruido**: un borde irregular, en el que cada terreno se adentra en el otro.
  **Intensidad** fija hasta dónde, **Escala** el tamaño de sus dedos.
- **Manchas**: manchas del terreno siguiente, de todos los tamaños, cada vez más densas hasta
  unirse, con manchas del primero dentro. **Densidad** fija cuántas,
  **Tamaño de las manchas** el tamaño de la más grande.

Cada transición tiene también un **punto medio**, como entre dos paradas del degradado de un editor
de imágenes: donde los dos terrenos están mitad y mitad. Si se mueve hacia
el primer terreno, el siguiente se adentra más en él; hacia el siguiente, el
primero llega más lejos. Una banda puede ser cualquier terreno del mapa, una mezcla de terrenos,
o cualquier bloque del juego o de los mods leídos en Bloques (los de Conquest Reforged,
por ejemplo): un bloque se convierte en terreno la primera vez que se elige.

**A través de un borde**, el modo principal del pincel, cada columna toma la banda que indica su
distancia al límite. Las bandas anteriores al **borde** quedan del lado
del primer terreno del degradado, y las posteriores del lado del último; de
fábrica el borde cae en la primera transición, así que el primer terreno
conserva su suelo y los demás lo rodean. El límite se busca dentro del
alcance del pincel, entre el primer terreno del degradado y el último, tal como estaba
antes de que el pincel pintara allí, y solo se pintan esos dos terrenos:
sus terrenos intermedios son la transición que ha puesto, y un terreno que no
pinta (una playa, un campo) se queda como está, igual que el suelo bajo el agua
(el degradado se detiene en la orilla). Hacer clic de nuevo sobre el mismo borde
pinta lo mismo: el pincel recuerda el límite que encontró hasta que el
suelo cambia por otra cosa, y un pincel suave solo completa el borde
que su primer clic dejó pintado a medias. Más allá de los extremos del degradado, el suelo
se deja como está. **Variación** ensancha y estrecha las bandas a lo largo del borde, para
que un borde sea ancho aquí y fino allá como en el suelo real; el borde en sí
se queda donde está. Con una selección, el degradado avanza hacia dentro desde el
borde de la selección. **Desde el centro** lo pone desde el centro del pincel
(su inicio) hasta su contorno (su final): una mancha con un núcleo y anillos. El botón
derecho pinta el degradado al revés.

![Un hoyo oscuro en la hierba, rodeado después de andesita y grava que se funden con la hierba tras un clic del Pincel degradado](assets/renders/gradient-patch.jpg)

Se ciñe a la selección, a los filtros del pincel, a su intensidad y a sus bordes suaves,
y un trazo es un paso que se puede deshacer. El degradado se pone en coordenadas del mundo
a partir de la semilla del mapa y la suya propia: el mismo trazo pinta el mismo suelo, y
los trazos uno al lado de otro se unen sin costura. Un pincel de miles de bloques de ancho
se calcula de 1.024 en 1.024 bloques cuadrados.

**Editar…** abre el editor del degradado. Los **Preajustes** de su parte superior son los
degradados incorporados, los tuyos y los del mapa: un clic parte de uno. La barra
muestra las bandas y las transiciones con las texturas reales de los bloques y sus
anchos en bloques. Arrastra una parada bajo la barra para pasar bloques de un segmento
a su vecino; haz clic bajo la barra entre dos paradas para añadir una allí,
dividiendo la banda; arrastra el rombo de una transición para mover su punto medio, y
la marca de encima de la barra para mover el borde. Haz clic en un segmento para elegir su
terreno, escribir su ancho o elegir su transición y sus ajustes. Un parche y una
franja a lo largo de un borde muestran el resultado mientras cambia. **Guardar** conserva el
degradado entre los tuyos (en todos los mapas) y en el mapa, que conserva cada
degradado con el que se pinta. **Exportar…** lo escribe como un `.massifpack` con los
terrenos que necesita; **Importar…** lee uno. Los degradados incorporados son un punto de partida:
Rock to grass (un borde verde dorado de musgo alrededor de la roca), Pit to grass (dos
grises alrededor de un hoyo oscuro), Deciduous forest to grass (un corte limpio, un ruido y
manchas a lo largo de 30 bloques) y Orilla. Los degradados también viajan en packs: **Archivo ▸
Exportar pack…** ofrece los degradados del mapa, y uno elegido en el panel Packs
añade sus terrenos al mapa y pinta con él.

### El cuentagotas {#the-eyedropper}

El **Cuentagotas** (⌥Y, en el grupo Navegar) toma lo que hay bajo el cursor para pintar con ello, como el de WorldPainter: un clic enumera, junto al puntero, el terreno, el bioma y cada capa que hay allí; el que elijas pasa a tu mano con su herramienta (donde solo hay un terreno, se elige al instante). **Shift + clic** toma a la vez el terreno, la altura y el agua, y vuelve a la herramienta anterior. También funciona en las vistas 3D. **Alt + clic** con Pintar terreno toma el terreno bajo el cursor sin cambiar de herramienta, y el pequeño cuentagotas junto a un filtro del pincel o a un campo de altura toma el valor solo para ese campo.

### Medir {#measure}

La herramienta **Medir** (en el grupo Navegar) mide el mapa, y un bloque
es un metro, como en el juego. Elige **Línea** o **Zona** en Ajustes de herramienta.

- **Línea**: arrastra sobre el mapa, o haz clic de punto en punto y
  doble clic (o pulsa Enter) para terminar; mientras tanto el puntero es el siguiente punto,
  y Backspace quita el último. Una etiqueta sobre la línea
  indica su longitud, su desnivel del inicio al final (↑ sube, ↓ baja, en bloques)
  y su pendiente media, por ejemplo "21.06 km · ↓54 blocks · slope 10 %";
  apunta a la etiqueta para ver cuánto se tarda en recorrer la línea. El panel Info
  da su **Distancia** en el mapa, su longitud **A lo largo del suelo** (subiendo
  y bajando las pendientes), su **Altura** en cada extremo, los bloques que se suben y
  se bajan a lo largo de un camino de puntos, su **Pendiente media** y su **Máximo**
  (sobre 4 bloques), en porcentaje y en grados, y el **perfil** del
  terreno bajo ella, con el agua mostrada sobre el suelo: apunta al perfil y
  el mapa marca el lugar. Debajo, su **Tiempo de viaje, en línea
  recta**, para cada forma de desplazarse en el juego (más abajo), con los días de Minecraft
  que lleva cuando pasa de uno (un día son 20 minutos).
- **Zona**: arrastra alrededor de una parte del mapa (un lazo), o haz clic en sus esquinas
  y vuelve a hacer clic en la primera (o pulsa Enter) para cerrarla. El panel Info
  da su **Zona** (en m², en km² a partir de un millón), su **Perímetro**,
  sus alturas mínima, máxima y media, los bloques de suelo **por encima** de un
  nivel y el hueco **por debajo** de él — lo que nivelarla quitaría o
  aportaría —, contados desde su **Suelo más bajo**, el **Nivel del mar** o **Una
  altura** que elijas (Ajustes de herramienta ▸ Volumen contado desde), la proporción
  que hay bajo el agua, y lo que la cubre: sus terrenos, sus biomas y sus
  capas, cada uno con su proporción. Una zona de millones de bloques se lee tomando una
  columna de cada varias, y lo indica.

Las mediciones también funcionan en las vistas 3D: cada clic añade un punto sobre el terreno, y un
doble clic o Enter la termina. Una medición nunca se guarda con el mapa. Se
muestra mientras tienes la herramienta en la mano; **Mantener en pantalla** la deja en el mapa y
en el panel Info con las demás herramientas. **Esc**, un clic derecho o **Borrar**
la borran.

### Alcance de viaje {#travel-range}

La herramienta **Alcance de viaje** (en el grupo Navegar) dibuja anillos alrededor del
puntero en el mapa, y sobre el terreno en las vistas 3D: hasta dónde llegan los jugadores
en un tiempo dado, para diseñar un mapa para ellos (a qué distancia pueden estar las aldeas, una base y
sus recursos). Cada anillo lleva la etiqueta de su tiempo, su forma de
desplazarse y su radio. Las distancias son rectas y planas, en línea recta,
así que un anillo es lo más lejos que se llega, salvo que siga el terreno.
Haz clic para fijar los anillos allí; Esc, un clic derecho o **Soltar** los liberan.

Ajustes de herramienta enumera los anillos (dos al principio: uno y dos días de Minecraft a
pie), cada uno con un tiempo en **minutes** o **días MC** (un día de Minecraft son 20
minutos), una forma de desplazarse y hasta dónde llega; **Añadir** añade uno, hasta
ocho. **Distances** muestra las distancias en metros y kilómetros (un bloque es un
metro) o en pies y millas, y las velocidades de las formas de desplazarse en km/h o
mph.

**Follow the land**, para caminar, correr, correr saltando, un caballo y un
barco, adapta un anillo al terreno: es el límite de lo que se alcanza en su
tiempo desde el centro, por el camino más rápido. A pie o a caballo el camino
es más lento cuesta arriba (una pendiente de uno de cada dos lleva el doble de tiempo), más lento al bajar
por terreno muy empinado, se detiene ante los acantilados (una subida de más de un bloque por cada
bloque de avance, una caída de más de tres) y cruza el agua a nado a 2.2
bloques por segundo; un barco se queda en el agua. El terreno se lee en una cuadrícula de
como mucho unas 512 celdas de lado alrededor del centro (una celda de un bloque de ancho para un
anillo de 256 bloques, de 32 bloques de ancho para un día de camino), aparte de la
interfaz: el anillo sigue al puntero un momento después, y el último
sigue mostrándose hasta que el siguiente está listo. Los élitros, las vagonetas y los barcos sobre hielo trazan
círculos. Las velocidades, de la Minecraft Wiki (Java Edition), en
bloques por segundo:

| Forma de desplazarse | Velocidad |
|---|---|
| Caminando | 4.317 |
| Corriendo | 5.612 |
| Corriendo y saltando | 7.127 |
| Caballo rápido | 9.5 (los caballos van de 4.8 a 14.2) |
| Barco en el agua | 8 |
| Barco en hielo | 40 (hielo compacto) |
| Vagoneta | 8 (raíles propulsores) |
| Élitros con cohetes | 33.5 (vuelo horizontal) |

### El punto de aparición {#the-spawn-point}

La herramienta **Punto de aparición** (en el grupo Navegar), como la herramienta Spawn de WorldPainter, fija dónde aparecen los jugadores la primera vez que entran en el mundo. Haz clic en el mapa 2D o en una vista 3D: el punto de aparición se coloca en el suelo de esa columna, o en el agua que tiene encima, como un paso que se puede deshacer. Una chincheta lo marca en el mapa y en las vistas 3D (en el color de acento mientras tienes la herramienta en la mano); arrástrala en el mapa para moverlo. Con la herramienta Desplazar o con esta, un clic derecho en el mapa abre un menú con **Poner la aparición aquí**. El punto de aparición está en el Overworld; **Archivo ▸ Información del mundo…** muestra y fija sus números, y el **Punto de aparición** de la exportación puede fijar otro para una sola exportación.

## Pintura por ruido {#noise-painting}

Pintar terreno puede poner varios terrenos o bloques a la vez, mezclados por un ruido
(Ajustes de herramienta ▸ **Ruido**), como hacen los pintores de ruido de Axiom y otros
editores: hierba con manchas de tierra gruesa y podsol, piedra veteada de
grava, tierra enraizada en andesita, un mosaico de campos. El ruido tiene una
**forma** — **manchas**, **vetas**, **manchas redondeadas**, **celdas** o **franjas**
onduladas —, un tipo (ruido **Simplex**, **Perlin** o de **valor**), un
**tamaño**, **octavas**, **lacunaridad** y **ganancia** para su detalle, un
**estiramiento** y una **dirección** para alargarlo en vetas o bandas, bordes suaves o
nítidos y una semilla.

![Pintar terreno en modo Ruido: tres terrenos y sus proporciones](images/noise-painting.png)

Los bloques son una lista, en orden — los vecinos en la lista se encuentran sobre el suelo,
como en un degradado —, cada uno con su **proporción del suelo**: las proporciones siempre
suman 100 %, y cada bloque cubre su proporción sea cual sea el ruido (el patrón
aprende su propia distribución y pinta por rango). Arrastra el icono de un bloque para moverlo en
la lista; haz clic en su nombre para poner otro bloque en su lugar; **Añadir un bloque**
ofrece los terrenos del mapa y cada bloque completo del juego instalado (un
bloque se convierte en terreno la primera vez). Unas imágenes muestran el suelo que pinta,
su ruido y cómo se reparten los valores del ruido entre los bloques; al pasar sobre
el mapa, el pincel muestra lo que pintaría antes del primer trazo.
Los preajustes (Pradera, Suelo de bosque, Suelo rocoso, Caminos de grava, Rocas nevadas,
Dunas, Campos) son un punto de partida, y cualquier patrón se puede guardar con un nombre.

Pinta con el pincel de cualquier herramienta — su forma, su tamaño (hasta un radio de
4.096 bloques, 10.000 con **Ajustes ▸ Experimental ▸ Pinceles más grandes**:
escríbelo en Ajustes del pincel, o usa la rueda), su intensidad y sus opciones —,
y **Pintar todo el mapa** lo pone sobre cada columna del nivel activo en
segundo plano, donde lo permitan las opciones del pincel (solo sobre hierba, una franja
de alturas, una pendiente…), como un paso que se puede deshacer. El patrón se pone en coordenadas
del mundo: los trazos uno al lado de otro se unen sin costura, y volver a pintar un lugar
da los mismos bloques.

**Fundir** convierte la lista en un degradado ordenado: los vecinos en la lista se
traman uno en otro, bloque a bloque, a lo largo de sus proporciones. A 0 los
bloques se encuentran en bandas nítidas (con el borde irregular que da **Bordes suaves**); al
100 % cada bloque se funde con el siguiente a lo largo de toda su proporción, de modo que
tierra 30 %, tierra gruesa 30 % e hierba 40 % pasan de la tierra a la hierba a través de la tierra gruesa
sin ninguna línea dura, y nunca hay tierra junto a hierba. La trama también
toma como semilla la posición en el mundo: los trazos siguen uniéndose.

La misma mezcla es un nodo del grafo de terreno, **Noise paint** (una salida): su
ruido, sus bloques en orden con sus proporciones, y los preajustes — los incorporados
y los guardados desde el pincel o desde el nodo, una sola lista para ambos, así que una
mezcla hecha con el pincel la puede poner un grafo, y al revés. Su entrada de
máscara dice dónde pinta (con trama donde la máscara está entre 0 y 1);
sin ella pinta en todas partes. Las salidas que están debajo en el grafo pintan encima
de ella.

## Biomas y pintura automáticos {#automatic-biomes-and-paint}

Dos herramientas del grupo Pintar trabajan a partir de lo que el mapa ya es, con un pincel (y sus opciones) o sobre todo el mapa de una vez:

![Bioma auto en la mano sobre el mapa](images/auto-biome.png)

- **Bioma auto** lee el terreno y le da biomas. Cada columna es uno de veinte tipos de terreno, distinguidos por su agua (profunda, poco profunda, o con una orilla cerca a ambos lados: un río), su altura sobre el mar (tierras bajas, colinas, montañas, picos), su pendiente (los acantilados son roca, crezca lo que crezca en ellos) y el material de su suelo (hierba, arena, arena roja, nieve, musgo, barro, micelio, podzol, piedra); la arena a la orilla del agua es una playa, y la arena lejos de ella es desierto solo donde hay arena por todas partes (siete décimas partes del suelo seco en 48 bloques a la redonda): una mancha de arena en una llanura es la llanura. Cada tipo tiene un bioma. Una columna conserva el bioma que tiene cuando su suelo concuerda con él: un desierto sobre arena (como lo pinta el clima del Generador de terreno), unas badlands sobre arena roja, una sabana, una taiga o una jungla sobre hierba, biomas nevados sobre nieve; si se ha repintado de otro modo (hierba sobre un desierto), se vuelve a leer. Un mapa lleno de roca se lee por la forma de su terreno: su relleno no dice nada de él. Un mapa casi todo de arena es un desierto; casi todo de nieve, una tierra nevada. Ajustes de herramienta indica qué representan los colores de la vista previa: cada bioma que dan las reglas, con los tipos de terreno que lo reciben.
- **Pintura auto** va en sentido contrario: cada bioma tiene un terreno para su suelo, otro para sus acantilados y otro para lo que hay bajo su agua. Donde no hay bioma asignado, el suelo se pinta según el terreno que es: por encima de la altura de los picos (140 bloques sobre el mar), la hierba, el suelo de bosque y la roca son picos helados, nieve con la piedra del juego donde es demasiado empinado para la nieve (55° o más); por debajo, la roca empinada de las montañas es piedra. Su **Estilo**, arriba en Ajustes de herramienta, es **Seguir el bioma** por defecto; los demás estilos pintan solo según la forma del terreno, sean cuales sean los biomas, de modo que un desierto puede pintarse como una jungla: **Bosque templado**, **Jungla**, **Montaña**, **Desierto**, **Badlands**, **Taiga**, **Nevado**, **Sabana**, **Costa** y **Pantano** dan cada uno un terreno a la orilla, al suelo bajo las colinas, a las colinas, a las montañas, a los picos, a los acantilados y a lo que hay bajo el agua (las alturas y pendientes de **Reglas…**). **Personalizado** los fija uno a uno (una parte dejada en **Debajo** toma la de debajo), partiendo del estilo mostrado; **Guardar como preajuste** lo guarda con un nombre tuyo, en el menú con los demás, y **Eliminar** lo quita. **Cambiar…** crea un estilo personalizado a partir del mostrado.

Editar ▸ **Pintura auto: todo el mapa…** pregunta primero el estilo: un menú **Estilo** con todos ellos (Seguir el bioma, los de Massif, tus preajustes y Personalizado en cuanto tiene terrenos), puesto en el de la herramienta, con una línea sobre lo que pinta el elegido; **Pintar** pinta todo el mapa con él, y la herramienta también lo adopta, para que el pincel siga en el estilo con el que se pintó el mapa. **Todo el mapa** en Ajustes de herramienta pinta con el estilo elegido justo encima, sin preguntar.

Sobre todo el mapa (**Todo el mapa** en Ajustes de herramienta, o Editar ▸ Bioma auto: todo el mapa y Pintura auto: todo el mapa…) trabajan en segundo plano, con una barra de progreso y un botón Cancelar delante del mapa, y su resultado es un solo paso que se puede deshacer; el mapa se lee por cuadrados de 4 × 4 casillas y nunca se descodifica entero (un mapa de 44.544 × 33.536 bloques tarda unos 15 segundos). Al pasar sobre el mapa, ambas muestran lo que cambiarían antes de pintar nada: bajo el pincel, las columnas que cambiarían, en su nuevo color, y rayadas las que ya tienen lo que pide el terreno (pintadas por un trazo anterior, o así desde el principio), de modo que se ve todo el pincel; una barra bajo el mapa indica en qué se convierten las columnas, con sus colores, y cuánto del pincel queda como está. Los biomas no se ven en el mapa en su modo Terreno: su modo Bioma los muestra. Un trazo cambia cada columna del núcleo del pincel (todo él al 100 % de intensidad, con un borde fundido por debajo), y dice cuántas cambió, o que el terreno ya sigue las reglas.

Lo que pide el terreno se calcula casilla a casilla, por cuadrados de casillas leídos cada uno con su margen, y se guarda: mientras el mapa no cambie, la vista previa que sigue al puntero y los toques de un trazo leen cada casilla una sola vez (un trazo de Bioma auto devuelve a la vista previa lo que leyó), y un pincel de cualquier tamaño ocupa poca memoria. La vista previa se dibuja a una columna por píxel. Con un pincel de 4.000 bloques de diámetro en un mapa de WorldPainter de 5.888 bloques, el puntero se mueve a 30 ms por fotograma y un trazo a unos 100; a 300 bloques, ambos por debajo de 10 ms.

### Biomas de mods y paquetes de datos {#biomes-of-mods-and-data-packs}

Una vez leídos los bloques de un mod (panel Bloques), Massif lee también los biomas que definen el juego, sus mods y sus paquetes de datos (`data/<namespace>/worldgen/biome/*.json`): los jar de los mods, los paquetes de datos añadidos con **Añadir mods…** (un `.zip`, o un paquete dejado como carpeta), y los que una instancia da a todos los mundos (sus carpetas `datapacks`, `global_packs` y `openloader`), así como los mods que añaden biomas y ningún bloque. El panel **Biomas** los lista después de los del juego, bajo el nombre de cada mod con cuántos tiene; su búsqueda encuentra un bioma por su nombre, su id o el nombre de su mod. Un bioma se añade al mapa la primera vez que se elige, y se guarda con él; los biomas del juego que faltaban en la lista integrada (los del Nether y del End, Picos de hielo, Badlands erosionadas…) llegan del mismo modo una vez leído el juego.

Cada uno tiene un color en el mapa: el de su hierba (el agua, si es un mar, un río o un lago), mezclado con un color propio derivado de su id para que los biomas con la misma hierba se distingan. En la vista 3D, la hierba y las hojas toman los colores que el bioma les da en el juego: su propio `grass_color` y `foliage_color`, o si no, los mapas de color del juego según su temperatura y su lluvia, y la hierba de un pantano o de un bosque oscuro como la modifica el juego.

**Cualquier bioma por su id.** Escribe `namespace:biome` en la búsqueda del panel (`terralith:moonlight_grove`) y luego **Usar**: para un mod o un paquete de datos que no se ha leído aquí. Recibe el nombre de su id y un color propio; la exportación lo escribe tal como se tecleó.

La exportación escribe cada bioma por su id en las paletas de biomas de los chunks: abre el mundo con instalado el mod o el paquete de datos que los define. Las **Reglas…** de Bioma auto los ofrecen para cada tipo de terreno, y un terreno cuyo perfil de mod nombra un bioma para su bloque (ver *Perfiles de mods*) toma ese bioma donde el bioma se deja en automático. Antes de la 1.18, cuando los biomas eran números, el bioma de un mod se escribe como llanura.

**Reglas…** (en Ajustes de herramienta, o Editar ▸ Reglas automáticas) abre ambas tablas: las profundidades, alturas y pendientes con que se lee el terreno, el bioma de cada tipo de terreno y los tres terrenos de cada bioma. Se guardan con los ajustes. Los bosques se distinguen por ahora por el suelo (podzol, tierra estéril); los árboles contarán cuando existan capas.

## Capas {#layers}

Lo que WorldPainter llama capas —sus capas de plantas personalizadas, capas de objetos personalizadas y mezclas de terreno personalizadas— son en Massif las **cubiertas del suelo**, las **capas de objetos** y las **mezclas de terreno**. El panel **Capas** reúne todas las del mapa en un solo lugar: primero las **capas combinadas**, luego las demás según la ranura de un bloque que pintan —mezclas de terreno, cubiertas del suelo, árboles y objetos, bajo los árboles, bolsas subterráneas, tamaños de árboles, anotaciones— (está bajo el panel Terreno; cualquier área puede mostrarlo, desde Pintar en el selector del área). Cómo encajan entre sí se explica en [Capas](layers.md).

![El panel Capas con las capas del mapa](images/layers-panel.png)

- un **clic** elige una para pintar con ella, con su herramienta —Cubierta del suelo, Objetos, o Pintar terreno con su ruido— y Ajustes de herramienta muestra sus ajustes, para editarlos;
- un **doble clic** le cambia el nombre;
- su **ojo** la oculta en el mapa y en la vista 3D, para ver el suelo de debajo; la exportación la escribe igualmente, y el mapa lo recuerda;
- su **candado** (a la derecha de la fila al pasar sobre ella, y en su menú) protege los bloques de una cubierta del suelo, de una capa de árboles o de una capa de bolsas: ningún pincel pinta otra capa de su ranura sobre ellos, ni los borra, hasta que se desbloquea;
- su menú (botón derecho) abre sus **Ajustes…** en un diálogo, pinta con ella, la **busca** —el mapa va al lugar más cercano donde está pintada, y la vista 3D con él cuando sigue al mapa, y **Buscar** otra vez va al siguiente lugar, volviendo al primero tras el último (cada mancha de casillas pintadas es un lugar; lo que contiene cada casilla se guarda de un Buscar al siguiente, y una casilla solo se vuelve a leer si ha cambiado, así que es rápido en los mapas más grandes)—, le cambia el nombre, la **duplica**, la mueve **arriba** o **abajo** dentro de su sección, la bloquea o la **quita**;
- **Nueva combinada**, **Cubierta nueva**, **Importar objetos…**, **Nuevas bolsas** y **Mezcla nueva** añaden una. Una mezcla se configura en Pintar terreno ▸ Ruido y se guarda allí con un nombre.
- debajo, los quince colores de las **anotaciones**: un clic pinta con ese color.

Una columna tiene como mucho una cubierta y una capa de objetos; pintar otra encima sustituye a la primera.

**Frost y Lava** son cubiertas que vienen con cada mapa nuevo, como las tiene WorldPainter. **Frost** pone nieve sobre el suelo y convierte en hielo la superficie del agua donde se pinta; **Lava** convierte en lava el agua donde se pinta (un lago de lava en un mundo de agua). Cualquier cubierta puede hacer una u otra cosa: **El agua** en sus ajustes es **Tal cual**, **Helada** o **Lava**. Un mapa creado antes las tiene en Packs ▸ Plants & ground cover y Water plants. El mapa muestra el hielo en blanco y la lava en naranja, y la vista 3D igual.

Las **Anotaciones** (la herramienta **Anotaciones**, en el grupo Pintar) marcan el mapa en color, como las de WorldPainter —dónde va un pueblo, una carretera por construir, un río por cavar— para planificar un mapa. Se dibujan sobre el mapa en todos los modos de vista, sea cual sea el nivel que se edita, y sobre el terreno de las vistas 3D, y nunca se exportan. El botón derecho las borra.

- **Colores**: los quince de WorldPainter, y cualquier otro: el botón **Color** de los ajustes de la herramienta abre un selector de color. Elegido desde uno de los quince, añade un color propio del mapa (guardado con el mapa, hasta 240, mostrados después de los quince); elegido desde uno de los propios del mapa, lo cambia, y las marcas pintadas con él cambian también.
- **Opacidad**: cada color tiene la suya (75 % salvo que se indique otra), en los ajustes de la herramienta.
- **Mostrarlas u ocultarlas todas**, en el mapa y en 3D por igual: el ojo en los ajustes de la herramienta y junto a los colores del panel Capas, el botón del lápiz en la cabecera del mapa, o **Ver ▸ Mostrar anotaciones**.
- **Curvas**: **Curva**, arriba en los ajustes de la herramienta, en lugar de **Pincel**, dibuja anotaciones como curvas, como la herramienta Path de Axiom: haz clic para colocar puntos, arrastra un punto para moverlo, arrastra la curva para añadir un punto ahí, haz clic derecho en un punto (o Delete, para el elegido) para quitarlo. Funciona en **Suavizar** (una spline Catmull-Rom que pasa por todos los puntos), **Bézier** (el punto elegido muestra dos tiradores, simétricos; arrastra uno para curvar la curva ahí) o **Recta** (de punto a punto). Se dibuja como la cinta que pintará, de su **Ancho inicial** a su **Ancho final**, en el color elegido. Sigue siendo una curva editable hasta que **Pintar curva** (Enter) la pinta, en un solo paso que se puede deshacer; a partir de ahí es una anotación como cualquier otra, que se borra igual. Escape la descarta.

La curva es una forma propia del núcleo de Massif (`massif_core::curve`), aparte de las anotaciones: las herramientas Río y Carretera están pensadas para seguir una más adelante, un río o una carretera trazados a lo largo de una curva dibujada antes.

### Capas base, sotobosque y tamaños de árboles {#base-layers-sub-canopy-and-tree-sizes}

Cómo encajan todas las capas —tipos, las ranuras de un bloque, máscaras, orden, visibilidad y bloqueo— se explica en [Capas](layers.md).

Un bloque tiene una capa de plantas **base** (su cubierta del suelo) y una capa de árboles **base** (su capa de objetos): pintar otra encima sustituye a la primera, de modo que dos plantas o dos especies de árboles nunca crecen en un mismo bloque. WorldPainter deja que las capas se apilen en un bloque; Massif las mantiene separadas por sí mismo.

Una capa de objetos puede ser en cambio una capa de **sotobosque** (**Dosel ▸ Sotobosque** en sus ajustes): se pinta junto a la capa de árboles base de un bloque, no en su lugar, y sus objetos crecen bajo los árboles de esa capa —avellano, acebo, cornejo, arbustos—. Un bloque tiene también una capa de sotobosque. En la exportación y en la vista 3D, los árboles de la capa base se colocan primero y los del sotobosque crecen solo en el aire que dejan (y en el agua y las plantas): nunca a través de un tronco o de una copa. Los **Arbustos** y los **Arbustos de azalea** de Packs ▸ Árboles son capas de sotobosque. Convertir una capa en sotobosque, o devolverla a base, se lleva consigo lo que hay pintado de ella, como un solo paso que se puede deshacer. En el panel Capas, una capa de sotobosque lo indica junto a su número de objetos.

Los **Tamaños de árboles** (la herramienta **Tamaños de árboles**, en el grupo Decoración, y las cuatro muestras bajo las capas de objetos en el panel Capas) marcan dónde crecen **arbustos**, **árboles pequeños**, **árboles medianos** y **árboles grandes**. Píntalos primero, luego pinta una especie sobre todo —Robles grandes, por ejemplo— y cada lugar toma los objetos de esa especie del tamaño marcado: los más pequeños donde se pintó Arbustos, los más altos donde se pintó Árboles grandes. Los objetos de una capa se reparten por su altura en los cuatro tamaños, una cuarta parte en cada uno (los dieciséis tipos de árboles de Packs vienen en ocho tamaños, dos por cada uno); donde una capa no tiene ninguno del tamaño pedido, aparece el más cercano que tenga. Los ajustes de una capa de objetos muestran el tamaño de cada uno de sus objetos. Los tamaños se ven sobre el mapa, en cuatro verdes, mientras la herramienta está en la mano, o siempre con el ojo de su sección en el panel Capas; el botón derecho vuelve a pintar cualquier tamaño.

### Capas combinadas {#combined-layers}

Una **capa combinada** (la herramienta **Capa combinada**, en el grupo Decoración, y la primera sección del panel Capas) pinta varias capas a la vez, como las capas combinadas de WorldPainter: la hierba de un robledal, su bioma de bosque, sus helechos y sus robles de un solo trazo. Sus ajustes nombran la capa de cada ranura que pinta —**Terreno**, **Bioma**, **Cobertura**, **Árboles**, **Sotobosque**, **Tamaño de árbol** y **Bolsas**, o **Ninguno**— y la proporción de las columnas pintadas que ocupa cada una: helechos en el 60 % de ellas, por ejemplo, las mismas columnas cada vez que el pincel pasa por encima. Cada capa va a su ranura como la pinta su propia herramienta, bloqueos incluidos, así que un bloque sigue teniendo una capa de cada ranura; cambiar una capa combinada cambia lo que pintará después, no lo que ya pintó. Un trazo es un solo paso que se puede deshacer. El botón derecho borra lo que pinta: su cubierta, sus árboles, su tamaño y sus bolsas desaparecen, el bioma vuelve a automático y el terreno se restablece como lo restablece el botón derecho de Pintar terreno. Sus bolsas van a la roca del suelo, sea cual sea el nivel que se edita.

### Bolsas subterráneas {#underground-pockets}

Las **Bolsas subterráneas** (la herramienta de ese nombre, en el grupo Decoración) colocan manchas de otros bloques en la roca bajo el suelo, como la capa de WorldPainter de ese nombre: grava, arcilla, granito, una piedra de un mod. Cada capa de bolsas está hecha de bloques elegidos por ti, con sus pesos, y ocupa su **proporción** de la roca donde se pinta (del 5 % a toda ella), en bolsas de aproximadamente su **tamaño** de diámetro, entre sus alturas **más baja** y **más alta**. Las bolsas nunca llegan a los estratos del terreno del suelo —la hierba y la tierra sobre la roca quedan como están—, ni a las cuevas ni al agua. **Nuevas bolsas** (en Ajustes de herramienta o en el panel Capas) crea una: grava, tierra, arcilla, andesita, diorita, granito o toba, o cualquier bloque completo del juego o de un mod. Las bolsas se ven sobre el mapa, rayadas en el color de la capa, mientras la herramienta está en la mano; el botón derecho las borra. Los minerales sustituyen a los bloques de una bolsa donde son una roca que admite minerales (andesita, diorita, granito, toba), como en el resto de la roca, nunca a la grava ni a la arcilla; la exportación, la comprobación de supervivencia y el corte de la ventana Minerales coinciden bloque a bloque, así que una bolsa de bloques de diamante se detecta como riqueza tirada por ahí.

### Suavizar terreno {#smooth-terrain}

**Editar ▸ Suavizar terreno…** construye la parte superior del terreno con bloques parciales al exportar el mapa, para que siga su altura precisa en lugar de bloques enteros —lo que hacían los medios bloques de WorldPainter y los plugins que usaban toda la gama de modelos de un mod, sin una capa que mantener al día con el terreno a mano—. Un solo interruptor, **Suavizar todo el mapa**, lo activa; a partir de ahí cada columna toma las piezas del bloque pintado en ella, y repintar hierba como arena hace que el suavizado la siga.

- **Capas** (octavos de bloque, como las de la nieve): la altura del terreno entre dos bloques decide cuántas, en lugar del bloque superior o encima de él.
- **Losas**: medio escalón, según la misma altura —por octavos para las losas de un mod que los tienen (las de Conquest Reforged)—. Un bloque cuya losa va por octavos pero que no tiene capas (el musgo marrón, el barro oscuro de Conquest) usa su losa donde se piden capas.
- **Escaleras**: al pie de un escalón de un bloque, una escalera orientada hacia él; en una esquina interior una escalera interior, en una esquina exterior una exterior.
- **Losas verticales**, al pie de un acantilado de dos bloques o más, contra él; **Esquinas**, piezas de esquina en las esquinas exteriores de los escalones.

En una pendiente empinada, donde el terreno junto a una columna es dos bloques o más alto, su pie se rellena como en un escalón de un bloque (medio bloque de capas, o una escalera orientada hacia la pendiente) a menos que se permitan losas verticales.

La página lista los terrenos pintados en el mapa (**Todos los terrenos** los muestra todos), cada uno con las piezas que puede usar: una casilla por tipo, en gris donde su bloque superior no tiene ninguna en el juego o en los mods leídos. Las que cambias aparecen en negrita; las demás toman los valores por defecto de su bloque, del juego (losas y escaleras para la piedra, los ladrillos y los tablones, capas para la nieve) y de los perfiles de los mods —el de Conquest Reforged da capas a sus tierras, arenas y gravas, y toda la gama a su roca y su mampostería—. Un bloque que ninguna regla nombra toma su altura en capas o losas, donde las tiene. **Volver a los valores por defecto** olvida los cambios; **Aplicar** es un solo paso que se puede deshacer.

Las piezas se encuentran por nombre, igual que el panel Bloques encuentra las formas de un bloque, entre los bloques de la versión a la que se exporta y de los mods leídos: el perfil de un mod añade sus sufijos como datos (`_layer`, `_vertical_slab`, `_corner_slab`…), en su propio espacio de nombres o para los bloques del juego (el `grass_block_layer` de Conquest para la hierba del juego). Las recetas de cortapiedras de los mods dicen el resto: de qué bloque se corta cada forma, de modo que también se encuentra una forma que un mod nombra de otra manera —Conquest llama Limestone a la piedra del juego y la corta en `limestone_slab`, su terracota negra es Black Hardened Clay con una `black_hardened_clay_slab`—. Una losa por octavos obtenida de ellas gana a la media losa del juego (la piedra se suaviza con octavos de losa de caliza cuando se ha leído Conquest). Solo cuentan las formas propias de un bloque: una receta que corta arena en capas de hierba y de arena crea otro bloque, no las capas de la arena. Un bloque sin pieza queda entero. Una pieza solo va en el aire o en agua quieta sobre el bloque superior (en el agua queda anegada), nunca bajo un objeto. Bajo las plantas de una cubierta del suelo (o la nieve), el terreno conserva su altura en capas o losas y las plantas se apoyan en ellas, como sobre las capas de WorldPainter.

El pincel **Suavizado** (grupo Decoración) pinta por encima del ajuste del mapa: **Sí** aquí, **No** aquí, o **Una losa** a tu elección en los escalones con sus escaleras, sea cual sea el bloque; el botón derecho devuelve el ajuste del mapa. Lo que ha pintado se ve rayado mientras está en la mano. La Vista 3D muestra las piezas como cajas de su altura (escaleras de tres cuartos de alto, losas verticales y esquinas de la mitad). Las exportaciones a la 1.12 y anteriores no tienen piezas.

### Las capas de WorldPainter en Massif {#worldpainters-layers-in-massif}

| WorldPainter | En Massif | Desde un `.world` |
|---|---|---|
| Deciduous, Pine, Jungle, Swamp | Capas de objetos con los árboles del pack: robles grandes y abedules; abetos altos, abetos esbeltos y abetos blancos; gigantes de la selva y arbustos; sauces | Convertidas, tan densas como se pintaron (WorldPainter aclara sus bosques según el cuadrado de su intensidad, y la importación también) |
| El pack de árboles de WorldPainter Modernised (Big oaks, Firs, Tall spruces…) | Los mismos árboles, en Packs ▸ Árboles | Convertido a la misma capa de objetos |
| Capas de objetos personalizadas | Capas de objetos | Convertidas: sus objetos (Sponge `.schem`, MCEdit `.schematic`, estructuras, Bo2) se leen del propio mundo, con su desplazamiento, frecuencia, giro aleatorio y densidad |
| Capas de plantas personalizadas | Cubiertas del suelo | Convertidas: las mismas plantas en las mismas proporciones, en cada columna pintada, solo sobre bloques válidos si la capa lo indicaba |
| Frost | La cubierta Frost | Convertida |
| Lava (inundar con lava) | La cubierta Lava | Convertida |
| Void | Columnas de nada: baja el terreno hasta el fondo del mundo | Convertido: nada en esas columnas |
| Anotaciones | Anotaciones | Convertidas, color a color |
| Biomas, terrenos personalizados | Biomas, terrenos | Convertidos: cada terreno personalizado, un terreno con sus bloques, colocado como WorldPainter coloca su mezcla —ruido como cada bloque por separado, manchas como manchas del tamaño de WorldPainter (su escala y la de sus filas, los distintos tamaños de las filas como variación de las manchas), capas por altura desde Y 0 (repetidas e inclinadas según lo fijado; su variación se omite)—; haz clic derecho en uno en el panel Terreno ▸ **Ajustes…** para cambiarlo |
| Caverns, Chasms, Caves | Capas de cuevas (la herramienta Cuevas, Editar ▸ Todo el mapa ▸ Cuevas) | Convertidas: una capa de cuevas por cada mezcla de ellas pintada junta —Caverns como cámaras, Chasms como barrancos, Caves como túneles y fideos—, tan densa como se pintó en promedio, pintada donde estaban; cerradas bajo el suelo, sin lagos (configúralos en la capa) |
| Resources | Editar ▸ Minerales | Massif coloca sus propios minerales |
| Tunnels, capas flotantes | Niveles: Excavar y Sólido | Convertidas: un nivel Excavar cada una (un nivel Sólido para una flotante), con su suelo y su techo donde los pone WorldPainter (a una altura, a tanta profundidad bajo el suelo, invertido, a tanta altura sobre el fondo, dentro de sus límites), inundado hasta su nivel; su ruido y sus materiales de suelo, pared y techo se omiten (el suelo conserva el terreno del suelo) |
| Capas de cubierta del suelo personalizadas | Terrenos con estratos | Convertidas: un terreno con los bloques de la cubierta sobre cada terreno en el que está ("Snow Block on Grass"), con el terreno elevado según el grosor de la cubierta, o la parte superior del terreno sustituida si el grosor es negativo; sus bordes son verticales |
| Capas combinadas | Capas combinadas | Convertidas: una capa combinada de las mismas capas (su terreno, bioma, cubiertas, árboles y bolsas) con sus factores, para pintar con ella; donde estaba pintada, las capas que contiene, cada una tan intensa como su factor, y su terreno y su bioma donde se pintó a media intensidad o más |
| Underground pockets | Bolsas subterráneas | Convertidas: una capa de bolsas con los mismos bloques (su material, su material mezclado o los bloques de su terreno), igual de frecuentes y de grandes, entre las mismas alturas |
| River | Un río cavado en el suelo | Convertido: cavado donde se pintó como lo cava la exportación de WorldPainter (su agua dos bloques bajo el suelo, su lecho de cuatro a siete bloques bajo el agua, menos profundo hacia los bordes de lo pintado, y bajo el agua ya existente solo su lecho), uniéndose a un lago o al mar a menos de diez bloques a su nivel; su lecho es el de los ríos de Massif (grava, arena en los bajíos, arcilla a manchas) en lugar de la mezcla de hierba, grava, arcilla y piedra de WorldPainter, con el bioma de río. Exportados, su suelo y su agua coinciden con la propia exportación de WorldPainter bloque a bloque en 78 de 80 columnas comprobadas, y las otras dos difieren en un bloque |
| Populate, Read Only | — (Massif escribe chunks terminados y no fusiona ninguno) | Omitidas |

El informe de la importación dice en qué se convirtió cada capa, y lista las que omitió con el número de casillas que cubría cada una.

**Archivos de capa de WorldPainter** (experimental): una capa personalizada exportada desde WorldPainter (Export en su menú, un archivo `.layer`) se importa con **Importar capa de WorldPainter…** arriba en el panel Capas, varias a la vez, o soltándola en la ventana. Las capas de plantas, las capas de objetos personalizadas (Bo2, schematics, estructuras, con sus objetos leídos del archivo), las cubiertas del suelo, las bolsas subterráneas y las capas combinadas (con un terreno personalizado escrito con ellas) se convierten en capas de Massif, como desde un `.world`; las capas de túnel, flotantes y de anotación personalizadas no se traen. Un informe dice en qué se convirtió cada archivo y qué contenía que Massif omitió —los ajustes de objetos que Massif no tiene (colisión, descomposición de hojas, cimientos…), los bordes y el ruido de una cubierta del suelo—. Las capas propias del mapa nunca se modifican: una capa del archivo con el nombre de una de las del mapa llega como una capa aparte. [Capas](layers.md) tiene la tabla completa.

## Anotaciones {#annotations}

Las **Anotaciones** (la herramienta **Anotaciones**, en el grupo Pintar) marcan el mapa en color, como las de WorldPainter: dónde va un pueblo, una carretera por construir, un río por cavar. Se dibujan sobre el mapa en todos los modos de vista y sobre el terreno de las vistas 3D, y **nunca se exportan**. El botón derecho las borra.

- **Colores**: los quince de WorldPainter, y luego las **capas de anotaciones** propias del mapa. El botón **Color** de los ajustes de la herramienta abre un selector de color: elegido desde uno de los quince, añade un color propio del mapa (guardado con el mapa, hasta 240, mostrados después de los quince); elegido desde uno de los propios del mapa, cambia ese color, y las marcas pintadas con él cambian también. Cada color pinta en su propio color.
- **Capas de anotaciones**: **+** junto a Anotaciones en el panel **Capas** crea una, con su propio nombre y color, como las capas de anotación personalizadas de WorldPainter. Los quince colores se sustituyen entre sí en un bloque; las capas de anotaciones no: cada una es una capa propia, por encima de los colores y de las demás capas, de modo que varias pueden marcar los mismos bloques, como máscaras (biomas, tamaños de árboles, líneas de flujo, los colores del terreno). El pincel y las curvas pintan la elegida sobre lo que haya; el botón derecho borra solo esa. El mapa y la vista 3D dibujan cada una en su color y su opacidad, una sobre otra; el panel **Info** las lista todas; el **Solo en** de un filtro encuentra cada una dondequiera que esté. Cada una aparece por su nombre bajo los colores, o en su paleta: las capas de anotaciones se ordenan en paletas con las demás capas, y el ojo y el solo de una paleta también las muestran y ocultan. Un clic pinta con una, un doble clic le cambia el nombre, su ojo la muestra u oculta solo a ella (sus marcas se conservan), y su menú fija su color y su opacidad, la busca en el mapa, la muestra sola (Solo), la mueve arriba o abajo o a otra paleta (o arrástrala sobre otra capa de anotaciones para ponerla encima o debajo, como las demás capas), y **Quitar** la elimina con sus marcas (un paso que se puede deshacer; las demás capas conservan sus números). Una que está en una paleta solo aparece allí, no entre los colores, y el ojo de su paleta la muestra u oculta incluso con todas las anotaciones ocultas; el ojo de todas las anotaciones muestra u oculta los colores y las capas que no están en ninguna paleta. Como en WorldPainter, la capa con la que empiezas a pintar se muestra, la haya ocultado el ojo que sea. Las capas de anotación de un mundo de WorldPainter se importan como tales, con sus solapamientos, cada una en la paleta en la que estaba ordenada, y lo mismo ocurre con una capa de WorldPainter configurada para **no exportarse** (un marcador de dónde va algo): llega como una capa de anotaciones con su nombre, marcada donde estaba pintada, en lugar de como las plantas o los bloques que contiene.
- **Opacidad**: cada color tiene la suya (75 % salvo que se indique otra), en los ajustes de la herramienta.
- **Mostrarlas u ocultarlas todas**, en el mapa y en 3D: el ojo en los ajustes de la herramienta y junto a los colores del panel Capas, el botón del lápiz en la cabecera del mapa, o **Ver ▸ Mostrar anotaciones**.
- **Curvas**: **Curva**, arriba en los ajustes de la herramienta, en lugar de **Pincel**, dibuja anotaciones como curvas, como la herramienta Path de Axiom: haz clic para colocar puntos, arrastra un punto para moverlo, arrastra la curva para añadir un punto, haz clic derecho en un punto (o Delete) para quitarlo. **Suavizar** (una spline que pasa por todos los puntos), **Bézier** (dos tiradores en el punto elegido) o **Recta**. Se dibuja como la cinta que pintará, de su **Ancho inicial** a su **Ancho final**, hasta que **Pintar curva** (Enter) la pinta en un solo paso que se puede deshacer. Escape la descarta.
- **Importar máscara** pinta anotaciones a partir de una imagen en color, tomando cada píxel el color más cercano (ver [Importar máscara](#import-mask)), y los scripts las leen y escriben (ver [Scripting](#scripting)).

![La herramienta Anotaciones: los colores de WorldPainter, una anotación pintada en el mapa](images/annotations-tool.png)

## Packs {#packs}

**Packs** es la biblioteca de cosas listas para pintar, para que un mapa nuevo pueda vestirse sin configurar nada, como en WorldPainter Modernised. Es la segunda pestaña del panel Capas (**Este mapa** · **Packs**), y un editor propio en el selector de área. Un clic en un elemento lo añade al mapa y lo elige para pintar, con su herramienta; un clic en uno que el mapa ya tiene (marcado con un punto) lo vuelve a elegir. Un campo de búsqueda los filtra.

![El panel Packs y sus categorías](images/packs-panel.png)

| Sección | Contiene | Se convierte en |
|---|---|---|
| Árboles | Abetos altos, abetos esbeltos, abetos blancos, alerces, secuoyas gigantes, robles grandes, robles pálidos, abedules, cerezos, acacias, sauces, gigantes de la selva, palmeras, árboles muertos, arbustos, arbustos de azalea —ocho de cada uno, de distintos tamaños y formas, y ocho más pequeños (arbustos y árboles pequeños) que solo aparecen donde los piden los Tamaños de árboles— | Una capa de objetos (arbustos y arbustos de azalea: una de sotobosque) |
| Flowers | Pradera de flores silvestres, mezcla de flores, campo de tulipanes, campo de girasoles, rosas y lilas, flores de primavera, pétalos rosas, flores de pantano | Una cubierta del suelo |
| Plants & ground cover | Hierba y flores, hierba densa, helechos de bosque, suelo de bosque, arbustos de bayas, hierba seca, plantas del desierto, sotobosque de jungla, jardín pálido, setas, calabazas y sandías | Una cubierta del suelo |
| Water plants | Pastos marinos y algas, jardín de coral, caña de azúcar | Una cubierta del suelo |
| Mixes | Hierba, tierra y suelo, piedra, arena y orilla, estratos de acantilado, nieve, hielo y roca volcánica, superficies construidas | Un terreno |

Los árboles los hace Massif, siempre de la misma manera, como los hace el pack de árboles de WorldPainter Modernised; sus hojas nunca se descomponen. Las mezclas colocan sus bloques uno a uno, en **manchas** de unos pocos bloques de ancho, o, para los estratos de acantilado, en **lechos**: bandas horizontales que se repiten hacia arriba, cada bloque tan grueso como su proporción, algo inclinadas y onduladas, que atraviesan el terreno hacia abajo para que los acantilados las muestren. Una vez añadido, cada uno es una capa como cualquier otra: sus ajustes en Ajustes de herramienta, para cambiarlos a tu gusto.

Una exportación para una versión más antigua del juego convierte lo que esta no tiene en lo más parecido que tenga: los cerezos pasan a abedules, los robles pálidos a robles oscuros, las hojas de mangle de los sauces a hojas de roble, conservando la orientación de sus troncos y la persistencia de sus hojas.

### Compartir packs {#sharing-packs}

Los packs se pueden crear a partir de un mapa y compartir, para que la comunidad intercambie los árboles, plantas y mezclas que ha configurado.

**Archivo ▸ Exportar pack…** crea un pack con las capas del mapa. Su diálogo lista las capas de objetos del mapa, y sus cubiertas del suelo y mezclas de terreno que no son las que tiene cada mapa nuevo; marca las que contendrá el pack. Dale un **nombre**, un **autor** (que se recuerda para la próxima vez) y una **descripción**. Su **imagen** se dibuja a partir de lo que contiene, lado a lado, o **Elegir…** una (un PNG o un JPEG, ajustado a 512 × 512). **Exportar…** escribe el archivo `.massifpack`.

Un pack se añade a **Tus packs** de cualquiera de estas formas:

- **Archivo ▸ Importar pack…**, o el botón **Importar…** del panel Packs;
- soltando el archivo en la ventana de Massif, en la pantalla de inicio o sobre un mapa;
- abriéndolo desde el Finder o el Explorador (un doble clic: Massif es dueño del tipo `.massifpack`, como lo es de `.massif`).

Tus packs aparecen primero en el panel Packs, cada uno bajo su imagen, su nombre y su autor («de Nedgar · 3 elementos»; su descripción se muestra encima). Sus elementos son casillas como las propias de Massif: un clic añade uno al mapa y lo elige para pintar. Si el mapa tiene una capa con ese nombre que no es la misma, la del pack llega como "Name (Pack)" y la del mapa queda como estaba. La búsqueda encuentra un pack por su nombre o su autor. El menú **⋯** de cada pack tiene **Exportar una copia…**, para pasarlo a otros, y **Quitar…**; los mapas conservan las capas que tomaron de un pack quitado.

Importar un pack cuyo nombre ya tiene uno de los tuyos pregunta si **Sustituir**lo o **Conservar ambos**, el nuevo con otro nombre.

**Qué contiene un archivo de pack.** Un `.massifpack` es un archivo zip: `manifest.json` (su formato, `massif-pack`, y la versión de ese formato, luego su nombre, autor, descripción y la versión de Massif que lo escribió); `content.json` (sus cubiertas, terrenos, capas de objetos y objetos, cada bloque por su estado, como `minecraft:oak_log[axis=y]`); `objects/<n>.bin` (los bloques de cada objeto); y `preview.png`. Un Massif más nuevo lee todas las versiones anteriores del formato; uno más antiguo avisa cuando un pack necesita un Massif más nuevo.

**Seguridad.** Un pack viene de otra persona, así que Massif lo comprueba entero antes de añadirlo, y lo rechaza entero cuando algo está mal: un archivo de más de 64 MB, más de 2048 entradas, una entrada que se descomprime a más de 32 MB (160 MB en total) o a otro tamaño que el que declara, una suma de comprobación fallida, una entrada cifrada o de tipo desconocido, una entrada con un nombre con `..`, una raíz, una unidad o una barra invertida, un estado de bloque que no lo es, un objeto de más de 16 millones de bloques o que nombra bloques que no tiene, una imagen de más de 1024 × 1024. Un pack solo contiene bloques y ajustes: nada de él se ejecuta nunca, y ningún nombre de él se convierte nunca en una ruta. Massif escribe su propia copia de cada pack que añade en su carpeta (Application Support, o AppData), con el nombre del pack.

## Cubiertas del suelo {#ground-covers}

La herramienta **Cubierta del suelo** (grupo Pintar) pinta lo que crece en el suelo: hierba, hierba alta, flores, helechos, champiñones, arbustos muertos, nieve, pastos marinos, escarcha y lava vienen con cada mundo, y **Cubierta nueva** crea una tuya. Una cubierta es una mezcla de bloques con sus pesos —las flores de una pradera, o cualquier bloque, escrito o elegido entre los bloques del juego— con su color en el mapa y la **opacidad** con la que se muestra, una **densidad** (la proporción del suelo pintado donde crece algo), una **altura** (caña y cactus de 1 a 3 bloques), **solo sobre tierra** (hierba, tierra, podzol, musgo, barro: en el juego las plantas se caen de la arena y la piedra) y **bajo el agua** (pastos marinos, coral). El botón derecho quita una cubierta. El pincel, su intensidad y sus opciones (banda de alturas, pendiente, solo sobre un terreno…) se aplican como con cualquier pintura; el cuentagotas toma la cubierta bajo el cursor.

![Los ajustes de una cubierta del suelo: sus plantas y sus proporciones](images/ground-cover.png)

Las cubiertas crecen en la superficie más alta de una columna —el suelo, la cima de una isla flotante, el suelo que abre una excavación—, nunca bajo un saliente. Dónde crece cada planta se decide columna a columna a partir de la semilla del mundo, así que el mapa, la vista 3D y la exportación coinciden. De cerca, el mapa muestra el color de la cubierta con su opacidad en cada columna donde crece algo, y más claro (dos quintas partes) donde el suelo queda desnudo; de lejos, la media de los dos: cuanto más densa crece una cubierta, más se ve su color, y al 0 % su suelo pintado sigue a la vista. La vista 3D muestra cada planta en su propio color (dientes de león amarillos, amapolas rojas, acianos azules…). Las plantas altas se escriben en sus dos mitades; las versiones del juego que no tienen una planta reciben la más parecida que tengan (la hierba baja es hierba antes de la 1.20.3, los acianos son orquídeas azules antes de la 1.14, y antes de la 1.13 las plantas van numeradas, las altas como plantas dobles).

## Objetos personalizados {#custom-objects}

La herramienta **Objetos** (en Decoración, junto a Cubierta del suelo) pinta dónde se colocan los objetos. **Importar objetos…** en sus ajustes —o archivos soltados en la ventana— los lee de:

![Los ajustes de una capa de objetos: sus objetos, sus tamaños y cómo se colocan](images/object-layer.png)

| Archivo | De |
|---|---|
| `.schem` | WorldEdit y FAWE (schematics de Sponge, versiones 1 a 3) |
| `.schematic` | MCEdit, Schematica y el WorldEdit antiguo (bloques numerados anteriores a la 1.13, convertidos a los actuales: troncos y su eje, hojas, flores, losas, escaleras…) |
| `.bp` | Planos de Axiom |
| `.litematic` | Litematica (todas sus regiones en un solo objeto) |
| `.nbt` | Bloques de estructura |

El aire y los vacíos estructurales se omiten; un objeto se apoya en su capa más baja que no sea tierra ni plantas colgantes —el pie de un tronco—, y la tierra con la que se copió un árbol va dentro del suelo. Los archivos importados juntos forman una capa, y cada capa tiene sus objetos con sus pesos, un **espaciado** (el lado de los cuadrados de su cuadrícula: como mucho un objeto en cada uno), una **densidad** (la proporción de cuadrados que reciben uno), un **giro** y un **reflejo** aleatorios (sus bloques los siguen: los troncos quedan a lo largo del nuevo eje, las escaleras y las enredaderas miran en la nueva dirección), **solo sobre tierra**, **bajo el agua**, un **hundimiento** (cuánto se meten en el suelo) y **sustituir el suelo** (si no, sus bloques solo ocupan el lugar del aire, el agua y las plantas). El botón derecho quita una capa; Añadir objetos… lee más archivos en una capa.

### Hacer crecer árboles {#growing-trees}

**Hacer crecer árboles…**, en los ajustes de la herramienta Objetos y junto a Añadir objetos… en los de una capa, hace crecer árboles a partir de unos pocos ajustes en lugar de leerlos de archivos. Parte de un tipo (Roble, Abeto, Abedul, Cerezo, Palmera, Sauce, Acacia, Árbol muerto, y dos gigantes: Secuoya gigante, de unos cien bloques de alto, y Gran roble) y cambia lo que lo forma:

| Ajuste | Qué hace |
|---|---|
| Altura, Ancho del tronco | El tamaño del árbol, hasta 128 bloques de alto y 9 de ancho; cada semilla lo varía un poco |
| Ramas principales | Cuántas ramas salen del tronco, en espiral (en verticilos para un cono) |
| Caída, Hacia el sol | Cuánto se doblan las ramas hacia abajo bajo su peso, y se giran hacia la luz |
| Crown | Cono, Redondo, Paraguas (matas planas), Llorón (cortinas de hojas), Palmera (frondas) |
| Tamaño de los racimos, Densidad | Los racimos de hojas en las puntas de las ramitas; 0 % para un árbol desnudo |
| Madera, Hojas | Los bloques |
| Apto para supervivencia | Solo troncos y hojas, los bloques que tiene un árbol del juego |
| Más ajustes | El ensanchamiento del tronco, hasta dónde sube, dónde empiezan las ramas, niveles de ramas (1 a 4), su ángulo, su longitud y lo torcidas que crecen |

El tronco se ensancha en raíces en su base, suavizadas con escaleras y losas; la madera gruesa son troncos colocados a lo largo de su eje, las ramas más finas muros (de la piedra más parecida a la corteza), las más finas de todas vallas (de los tablones más parecidos a ella) que se pierden entre las hojas, cuyos racimos dejan huecos por los que se ve la madera; cada hoja es persistente y está dentro del alcance de la madera que exige el juego (las frondas de una palmera llegan más lejos). Nada flota: cada bloque se sujeta al tronco. La imagen muestra el árbol de la semilla, y debajo los de las cuatro semillas siguientes; un clic en uno toma su semilla. **Añadir … árboles a una capa nueva** crea una capa de objetos con tantas variantes como diga Árboles, cada una crecida a partir de la siguiente semilla; **Añadir a** las añade a la capa elegida. Los arbustos y árboles pequeños para los Tamaños de árboles crecen con ellos, con peso 0, como en los árboles de los packs. Los mismos ajustes y la misma semilla hacen crecer siempre el mismo árbol. Un árbol demasiado alto para caber bajo el techo del mundo donde se pinta se omite allí en lugar de cortarse, en el mapa, en la vista 3D y en la exportación por igual. Hacer crecer un gigante de 120 bloques tarda unos 30 ms.

Dónde se coloca cada objeto se decide a partir de la semilla del mundo, cuadrado a cuadrado, donde la capa está pintada sobre la parte superior del terreno: el mapa dibuja los objetos desde arriba con sus sombras cuando se amplía, la vista 3D bloque a bloque en sus colores (los propios del juego cuando sus bloques están cargados), y la exportación los escribe enteros, atravesando chunks y casillas, para cada versión en la que existen los bloques. Las entidades de bloque (el contenido de los cofres, el texto de los carteles) y las entidades no se conservan.

## Agua {#water}

El grupo **Agua** contiene tres herramientas, que funcionan a cualquier altura: el nivel del mar no es un límite.

- **Pincel de agua**: pone agua bajo el pincel, a la altura que indica Ajustes de herramienta; el botón derecho la quita.
- **Inundar**: un clic llena de agua la cuenca que hay debajo, como lo haría un cubo, hasta donde se desbordaría; un clic en el agua la sube un bloque, el botón derecho la baja un bloque, **Shift + clic derecho** la drena entera. Mantén pulsado para repetir.
- **Río**: haz clic en un nacimiento, y el agua encuentra su propio camino hasta el mar (ver [Ríos](#rivers)).

El ajuste de **lava** de un mapa nuevo, y la cubierta del suelo **Lava**, dan lava en lugar de agua. El agua escrita en el mundo se mantiene como la mantiene el juego (ver [El agua en el juego](#water-in-the-game)).

![Inundar en la mano: sus Ajustes de herramienta junto al mapa](images/flood-tool.png)

### Inundar y drenar {#flood-and-drain}

El grupo Agua tiene tres herramientas: el **Pincel de agua**, **Inundar** y la herramienta **Río**. Funcionan a cualquier altura, dondequiera que las uses; el nivel del mar no es un límite.

![Un lago inundado en una hondonada, visto en la Vista 3D](images/flood-lake.png)

**Altura del agua.** El Pincel de agua e Inundar toman cada uno la altura del agua de una opción en Ajustes de herramienta, con una línea debajo que dice en palabras sencillas lo que va a pasar:

Para Inundar, esta altura es el nivel de un nuevo llenado, en tierra seca: un clic en el agua siempre la sube un bloque, sea cual sea la opción.

- **Donde empiezo** (Pincel de agua): cada trazo llena hasta la altura donde empieza, la superficie del agua allí, o un bloque sobre el suelo. **Donde hago clic** (Inundar, y lo que tiene puesto hasta que eliges otra cosa): el agua vertida donde haces clic baja por la pendiente hasta la hondonada de abajo, y la llena hasta el punto más bajo de su borde, por donde se desbordaría; un lago que ya esté en ella cuenta como su fondo. Si haces clic en una hondonada, es la hondonada en la que has hecho clic.
- **Nivel del mar (63)**: el agua se pone hasta el nivel del mar del mapa.
- **Fijo**: hasta un nivel elegido por ti, fijado en el campo **Nivel** que aparece en este modo. Es el nivel del agua, no un límite: el Pincel de agua deja seco el suelo que está a esa altura o por encima, y lo dice. Inundar, al hacer clic en tierra tan alta como ese nivel o más, llena en su lugar la hondonada a la que baja el agua, como hace Donde hago clic, y lo dice junto al cursor (**Por encima de y 63: llena esta hondonada en su lugar, hasta y 118**) y una vez hecho.

Sobre el mapa, una etiqueta junto al cursor dice lo que haría la herramienta allí: **Llena hasta y 74** (el Pincel de agua), **Llenar hasta y 63**, **Baja a una hondonada: la llena hasta y 104** (con un anillo en la hondonada y una línea de puntos hasta ella) o **Subir esta agua a y 64** (Inundar), **Límite de altura y 80 alcanzado**, o por qué el suelo queda seco (**Seco aquí: el terreno está a y 62 o más arriba.**), para que un nivel nunca sea una sorpresa. Los ajustes guardados por una versión anterior se conservan: From the click on es Donde empiezo, y desactivado es Fijo al nivel que estaba puesto, para el Pincel de agua; la altura del agua de Inundar vuelve a Donde hago clic hasta que eliges una.

**Inundar.**

- Al hacer clic en tierra seca, pone agua allí: en la hondonada en la que has hecho clic, o, en una pendiente o en lo alto de una colina, en la hondonada a la que baja el agua, hasta donde se desbordaría (con Nivel del mar o Fijo por debajo del terreno en el que haces clic, la zona en la que haces clic, dondequiera que el terreno esté más bajo). Los charcos de menos de una docena de columnas por el camino se pasan de largo. El mensaje dice adónde fue: **230 columnas inundadas hasta 104**, o **El agua bajó a una hondonada: 230 columnas inundadas hasta 104**. Si llega a un lago que no está lleno, lo sube hasta su borde. Donde el agua se escaparía (al mar, fuera del mapa, más de 256 bloques hacia abajo, o a un terreno llano y extenso), llena en su lugar la hondonada más cercana a menos de 64 bloques del clic (**No hay hondonada aquí: se llenó la más cercana, 140 columnas hasta 96**). Solo si no hay ninguna hondonada cerca pregunta antes: obligada a quedarse un bloque por encima del punto, el agua se extendería dondequiera que el terreno esté más bajo, y la pregunta dice sobre cuántas columnas y hasta qué nivel; **Inundar de todos modos** la inunda (un paso que se puede deshacer, solo dentro de la selección cuando la hay), **Cancelar** deja el mapa como estaba. Con **Avisar antes de inundar más allá de una hondonada** desactivado, inunda enseguida.
- Al hacer clic en el agua, sea cual sea la altura del agua elegida, sube esa masa de agua un bloque: cubre la orilla un bloque por encima, hasta donde llegue. Un lago a y 63 en el que se hace clic con Fijo a y 63 pasa a y 64. En el borde de su hondonada, donde un bloque más se desbordaría, pregunta antes, como arriba. En el límite de altura, cuando está activado, se queda y dice **Límite de altura y 80 alcanzado**.
- Su **botón derecho** baja un bloque la masa de agua en la que se hace clic: su capa superior desaparece, y la orilla que descubre queda como estaba el suelo. Cuando se va la última capa, el agua desaparece. **Shift + clic derecho** drena toda la masa de una vez. (Inundar sustituyó a la herramienta Drenar: un Drenar guardado en tus ajustes es Inundar.)
- **Manteniéndolo pulsado**, cualquiera de los dos botones sigue, un bloque cada vez, al ritmo fijado por **Ritmo al mantener** en Ajustes de herramienta (6 bloques por segundo por defecto): hasta el borde de la hondonada (o más allá con Avisar antes de inundar más allá de una hondonada desactivado), nunca por encima del límite de altura ni del techo del mundo, y hacia abajo hasta el fondo. El mapa 2D y las vistas 3D lo siguen mientras avanza, y toda la pulsación es un solo paso que se puede deshacer.
- Una inundación cambia **67.108.864 columnas como mucho** (un cuadrado de unos 8.000 bloques de lado), todas o ninguna: una que cubriría más, una masa de agua así de grande bajada o drenada, o agua subida un bloque más allá de donde se extendería tanto, se deja como estaba, y el mensaje dice por qué (**Demasiada agua para una sola inundación: cubriría más de 67.108.864 columnas. No se ha inundado nada.**). Detenida a medias, el agua quedaría cortada donde se paró, un muro de agua sobre el terreno y el mar más allá.

**Pincel de agua.** Pone agua bajo el pincel a la altura del agua elegida; el botón derecho quita agua.

**Límite de altura.** Plegado bajo los demás ajustes, con su estado en el título (**No**, o el límite), **Limit the water's height** es lo único que pone tope al agua: todas las herramientas de agua se detienen en el nivel **Lo más alto** fijado allí, sea cual sea la altura del agua, y lo dicen cuando el límite está por debajo del punto usado.

Todas respetan la selección, y cada clic, pulsación o trazo es un solo paso que se puede deshacer.

## Ríos {#rivers}

La herramienta **Río** (grupo Agua) traza un río desde su nacimiento:

![La herramienta Río en la mano: sus Ajustes de herramienta junto al mapa](images/river-tool.png)

- **Clic** en tierra: el río nace ahí, y su agua encuentra sola su camino hacia abajo —pendiente abajo, un bloque cada vez; una hondonada que encuentra se llena hasta desbordarse, y sigue desde ahí— hasta el mar, hasta agua ya existente, o fuera del mapa. Antes del clic, al pasar el puntero se ve adónde iría el agua.
- **Clic en otro sitio**: un punto más, exactamente donde has hecho clic, y el río termina ahí; cada clic posterior en el terreno añade un punto al final, y los puntos ya colocados se quedan donde están. El camino de un punto al siguiente se calcula sobre el terreno, como lo tomaría el agua: por los valles, subiendo lo menos posible, entrando en el agua que encuentra, sin alejarse de la línea entre los dos. Los puntos se numeran en el orden en que el río pasa por ellos: el nacimiento en azul, el final oscuro.
- **Clic en el río**, o arrástralo, en cualquier punto de su curso para curvarlo: un punto por el que debe pasar, entre los dos puntos que une ese tramo. Arrastra un punto (su tirador, el círculo numerado) para moverlo: se mueve solo él, tanto como el puntero, y un clic en un tirador sin arrastrar no mueve nada. **Clic derecho** en un punto para quitarlo: los demás se quedan, el punto anterior al final pasa a ser el final, y el siguiente al nacimiento, el nacimiento.
- **Cavar río** (o Enter) lo cava, en un paso que se puede deshacer; **Cancelar** (o Esc) lo descarta. La barra sobre el mapa dice cuánto mide y adónde va.

Sus ajustes: **Ancho** en el nacimiento, **Caudal** (cuánto crece río abajo: hasta cinco veces más ancho y dos veces y media más profundo en su desembocadura; por el camino, a medida que crece el terreno que vierte en él, según cómo encuentra el agua su camino por el suelo de alrededor: se ensancha a lo largo de unos treinta bloques donde se le une un valle, y poco a lo largo de un tramo que no recoge nada), **Profundidad**, **Erosión** (cuánto desgasta el terreno junto a su lecho: un valle más ancho), **Orillas**, **Lagos** (qué hondonadas se llenan: solo las profundas, todas, o ninguna; por las demás abre una garganta), el terreno de su lecho y un bioma de río sobre su agua.

- El curso se hace natural antes de mostrarse y cavarse. Donde vuelve a menos de un ancho de donde estuvo antes (el agua que llena una hondonada poco profunda la rodea serpenteando), la cruza en línea recta en su lugar, a menos que eso le obligue a subir; sus tramos a lo largo de la cuadrícula (los caminos encontrados a través de las hondonadas y por el terreno van de celda en celda) se suavizan a lo largo de aproximadamente su ancho, sin subir por una pendiente; y en terreno suave (un desnivel de menos de un bloque cada veinte) forma meandros: una onda a lo ancho de su camino de unas diez veces su ancho de largo y hasta la mitad de su ancho a cada lado, más pequeña donde saldría de su valle, y ninguna cerca de sus extremos ni de los puntos por los que lo arrastraste. Nada de esto lo mueve más de la mitad de su ancho respecto al camino encontrado, ni lo cruza consigo mismo o lo hace volver sobre sí: un tramo entre dos puntos que lo haría se deja como se encontró. Después, una curva suave pasa por todo ello, por cada punto por el que lo arrastraste y hasta el final en el que hiciste clic: lo que se cava es lo que se mostró. Mientras se arrastra un punto, su camino se calcula de forma aproximada; al soltarlo, de forma precisa, a lo largo del camino mostrado y no por otro valle.
- El agua corre desde el nacimiento hacia abajo. Su nivel a lo largo del río es el más bajo que permite el terreno hasta ese punto, un poco por debajo de las orillas: nunca sube río abajo, haya los baches que haya.
- Donde el terreno es realmente empinado (el río bajaría siete bloques o más en los 24 siguientes, una pendiente de un 30 %), cae de poza en poza en lugar de bajar un bloque cada pocos bloques: su agua se mantiene a nivel en una poza cavada en la pendiente, y luego cae de tres a cinco bloques a la siguiente, más cuanto más empinado, con una poza de caída cavada bajo cada salto, redondeada y un cuarto más ancha. En terreno más suave (también por un valle del 10 o el 20 %) baja un bloque cada vez, en rápidos. Al atravesar un lago o un río en su camino, mantiene su nivel, y nunca cae por debajo del agua en la que termina.
- Su forma sigue el terreno. En terreno suave el río es un poco más ancho, con un lecho plano de lados redondeados; donde el terreno es empinado (una pendiente del 12 % o más en 16 bloques a cada lado), es más estrecho y un cuarto menos profundo, cortado en V. Su ancho varía en torno a una décima parte a lo largo de unos cincuenta bloques, como el de un río de verdad.
- El lecho tiene `depth` de profundidad en el centro y sube hasta la orilla del agua; las orillas vuelven a subir al suelo con suavidad, como mínimo a lo largo del ancho elegido, y a lo largo de dos veces y media lo que el río queda por debajo del terreno de alrededor (48 bloques como mucho): un valle que baja hasta el agua, no las paredes de una zanja. Las orillas siguen el nivel del río suavizado a lo largo de unos veinte bloques a cada lado, como un solo valle: pasado un salto bajan en rampa en lugar de en escalón, y no las bordea ninguna hilera de repisas. Solo se baja el suelo, salvo en una orilla que vuelve a subir hacia el suelo que tenía para contener el agua.
- Donde el agua corre despacio, en terreno suave, el lecho tiene manchas de arcilla entre su grava.
- Un curso que empieza en un río es un brazo, que sale de él a su nivel; uno que termina en un río o en un lago es un afluente, que se une a él a su nivel. Dos brazos que vuelven a juntarse forman un cauce dividido.
- El lecho recibe un terreno (grava por defecto), el agua un bioma de río. Sus bajíos son de arena: los bordes del lecho, el interior de sus curvas, donde la corriente es lenta, con una franja de playa al pie de la orilla allí.
- Al llegar al mar, el río no se ensancha: su cauce continúa bajo el agua, cortado en el fondo marino y bajando por él, cada vez menos profundo hasta perderse en el fondo (o tras seis veces su ancho), abriéndose como mucho un tercio más; su fondo es de arena, con un abanico de arena donde termina, y el bioma del río se diluye en el del mar. Su agua nunca baja de la superficie del mar, ni siquiera donde llega al mar por una playa al nivel del agua.
- Los lagos y los ríos en los que desemboca conservan su fondo, su terreno y su agua.

El nivel del agua es un bloque entero por columna, así que forma escalones a lo largo del río. La Vista 3D y Esculpir 3D dibujan cada escalón como lo hace el juego: agua que fluye vertida sobre el agua de abajo, con su superficie inclinada desde el agua de arriba (un salto: una cortina de agua hasta el agua de abajo), no un muro de agua. El agua se queda en su lecho: donde una orilla se cavó más baja que el agua que tiene al lado, la orilla vuelve a subir hacia el suelo que tenía para contenerla, y donde no puede, el agua del propio río baja hasta la altura de la orilla. El agua que estaba en el mapa antes del río (pintada a mano, o traída de WorldPainter) nunca se baja. Editar ▸ Todo el mapa ▸ Ríos contiene su agua de la misma manera.

### El agua en el juego {#water-in-the-game}

Minecraft deja quieta el agua de un mundo exportado hasta que cambia un bloque a su lado: entonces cada bloque de agua con aire libre al lado fluye hacia él. Dos fuentes junto al mismo bloque crean una nueva fuente, así que una poza un escalón por debajo de otra sube al nivel superior, luego la siguiente, hasta que el agua se desborda de sus orillas. En un mapa de WorldPainter con ríos y lagos de 5.888 bloques de lado, aparecerían así casi 400.000 bloques de agua, 157.000 de ellos sobre tierra seca.

La exportación escribe el agua como la deja el juego una vez actualizados todos sus bloques, calculada con las propias reglas del juego: una hilera de agua que fluye en el borde de cada escalón, agua que cae donde hay desnivel. Solo donde dos fuentes crearían una nueva, y una poza subiría, se escriben las fuentes de al lado como agua que fluye, que sobre otra agua nunca se extiende. El juego no encuentra entonces nada que cambiar: ninguna poza sube, nada se desborda. El agua pintada sobre terreno más bajo que ella (en una pendiente, por ejemplo) baja por ese terreno en la exportación como lo haría en el juego. Los bloques de objetos personalizados que están en agua quieta y pueden contenerla (vallas, losas, escaleras, hojas…) se escriben anegados, sin bolsa de aire. Un mundo de lava se escribe como antes.

## Carreteras {#roads}

La herramienta **Carretera** (grupo Esculpir terreno) traza una carretera por puntos en los que se hace clic en el mapa 2D y la integra en el terreno:

![La herramienta Carretera en la mano: sus Ajustes de herramienta junto al mapa](images/road-tool.png)

- **Clic** en el mapa: donde empieza la carretera; cada clic posterior añade un punto al final. Una curva suave pasa por todos ellos.
- **Arrastra un punto** para moverlo; **arrastra la carretera** en cualquier lugar entre dos puntos para añadir uno ahí y moverlo. **Clic derecho** en un punto, o pulsa **Delete** (el último punto que agarraste), para quitarlo.
- **Construir carretera** (o Enter) la construye, en un paso que se puede deshacer; **Cancelar** (o Esc) la descarta. La barra sobre el mapa dice cuánto mide, lo más empinado que sube y cuánto de ella va sobre puentes.

Sus ajustes, en Ajustes de herramienta: **Ancho** de la vía nivelada, **Orillas** (cuánto se suavizan sus lados hacia el terreno), **Pendiente máxima** (en porcentaje: 12 % sube un bloque cada ocho), **Superficie** y **Puentes sobre el agua** con el **Tablero** del que están hechos.

- La carretera sigue el terreno donde el terreno es suave. Donde es más empinado que el límite, la carretera corta los montículos y rellena las hondonadas, a medio camino, para no subir nunca más empinada que el límite. Sus dos extremos se encuentran con el terreno tal como está.
- A lo ancho, la carretera está nivelada; más allá, las orillas se funden de nuevo con el terreno.
- **Superficie**: un camino pisado, una mezcla de grava, una mezcla de piedra labrada, ladrillos de piedra o un tablero de madera (añadidos a los terrenos del mapa cuando se construye una carretera con ellos), cualquier terreno del mapa, el ruido de la herramienta Pintar, o el suelo dejado tal cual. Nada crece en la carretera (su cubierta del suelo desaparece), y ningún objeto se coloca sobre ella ni a lo largo de sus bordes.
- **Sobre el agua**, con puentes, la carretera cruza sobre un tablero de un bloque de grosor, un bloque por encima de la superficie del agua, colocado en un nivel propio llamado **Puentes** (añadido con el primer puente); el agua y el lecho quedan debajo, y la carretera baja hasta la altura del tablero en ambas orillas. Sin puentes, la carretera se eleva un bloque sobre el agua.
- Una **selección** contiene la carretera: solo cambia lo seleccionado, difuminado a lo largo de un borde suave. Los **filtros del pincel** eligen dónde se pinta su superficie (solo sobre hierba, no por encima de una altura…); la nivelación los ignora.

## Niveles {#levels}

El suelo del mapa es una altura por columna. Los **Niveles** añaden roca encima o la excavan, entre un fondo y una cima propios, para lo que una sola altura no puede contener: salientes, arcos, islas flotantes, túneles, pozos. El panel **Niveles** los lista:

- **Mundo** arriba, con el **Nombre**, la **Semilla**, el **Nivel del mar** y la **Aparición** del mapa.
- El **Suelo**, y luego cada nivel, con su tipo, su nombre y cuántas casillas cubre (doble clic para cambiarle el nombre). **Sólido** añade roca, **Excavar** la quita; un nivel más alto gana a uno más bajo. Los botones añaden un nivel **Sólido** o **Excavar**; cada nivel tiene **Mostrar** / **Ocultar**, **Subir**, **Mover hacia abajo** y **Eliminar**.
- Haz clic en un nivel para que sea el **nivel activo**.

Las herramientas de **Niveles** pintan en el nivel activo, que debe ser uno Sólido o Excavar: **Sellar losa** le añade (el botón derecho borra), **Borrar losa** lo borra (el botón derecho añade). Ajustes de herramienta fija el **Grosor** de la losa y dónde está su **Centro** (**Sobre el suelo**, con un **Desplazamiento**, negativo bajo tierra; o **A una altura**), y qué edita un trazo: la **Superficie** del nivel, su **Arriba** o su **Abajo**. Los niveles se ven mejor en la vista 3D. Pintar terreno y las demás herramientas de pintura pintan la cima del nivel activo cuando no es el Suelo. El Generador de terreno escribe las islas flotantes y los salientes como niveles Sólidos propios, y las capas de túnel y flotantes de WorldPainter se importan como niveles Excavar y Sólido.

![El panel Niveles: Sólido, Excavar y el Suelo](images/levels-panel.png)

## Cuevas {#caves}

Las cuevas son una capa pintada en el mapa, excavada como Minecraft las excava desde la 1.18 allí donde está pintada. Una **capa de cuevas** dice cómo son sus cuevas:

![Editar ▸ Todo el mapa ▸ Cuevas…: cámaras, túneles, fideos y barrancos](images/caves-dialog.png)

- **Cámaras**: grandes salas con finos pilares de roca que quedan en pie dentro, las cuevas «queso» del juego.
- **Túneles**: túneles largos y sinuosos, sus cuevas «espagueti».
- **Fideos**: túneles finos, muchos, en la mitad de la roca.
- **Barrancos**: cortes largos, profundos y estrechos de paredes empinadas, más estrechos hacia su fondo.

Cada uno tiene su **Densidad** (la proporción de roca que ocupa, de nada al máximo), su **Tamaño** (1×: como los excava el juego) y las alturas que respeta (**Lo más alto**, **Lo más bajo**); se va diluyendo hacia los extremos de sus alturas en lugar de cortarse en seco. Las cuevas conservan un **Techo** de roca bajo la superficie del suelo, salvo donde **se abren al cielo**: la proporción de tierra seca por donde pueden asomar, nunca a menos de tres bloques del agua, para que ningún lago ni mar se vierta en ellas.

Los **Acuíferos** llenan las cuevas de agua, y de lava en lo profundo, a niveles propios, como los del juego: la roca se divide en zonas de unos cincuenta bloques de ancho, cada una seca o con agua hasta su propio nivel (**Lagos**: la proporción de zonas que tienen agua; **Lagos de lava**: la proporción de las que están bajo **Lava bajo** que tienen lava), y donde se encuentran zonas de distinto nivel, queda entre ellas un muro de roca. **Fondo de lava** llena de lava toda cueva bajo una altura, como las del juego bajo y −54. El agua y la lava nunca fluyen cuando el juego actualiza un bloque a su lado: ningún fluido queda junto al aire libre ni sobre una cueva, las cuevas dejan un bloque bajo el fondo de cualquier lago o mar a su lado, y la exportación convierte en roca los pocos bloques que todavía dejarían fluir un fluido (la sala de una excavación o una hondonada esculpida junto a un lago, por ejemplo).

La herramienta **Cuevas** (grupo Subsuelo) pinta una capa donde van sus cuevas; el botón derecho la borra. Sus ajustes, en Ajustes de herramienta, cambian las cuevas allí donde está pintada la capa, en cualquier momento: nada se excava de forma definitiva. **Nueva capa de cuevas** crea una como las del juego. Los bordes de una capa se difuminan: las cuevas se van diluyendo en los últimos bloques pintados.

**Editar ▸ Todo el mapa ▸ Cuevas…** pinta una capa —una nueva, o una del mapa con sus ajustes cambiados— sobre todo el mapa, o sobre la selección según su peso, como un solo paso que se puede deshacer. Antes de hacer nada, muestra las cuevas de dos casillas en el centro del mapa: un plano de las cuevas a la altura que elijas, y un corte del terreno, con su agua y su lava en sus colores.

Las cuevas se calculan a medida que el mapa se dibuja y se exporta, solo a partir de la capa, el suelo y la semilla, casilla a casilla (36 ms de tiempo de procesador por casilla, 5,6 s para un mapa de 4.096 bloques de lado en un Mac de diez núcleos): no ocupan espacio en el archivo, y las últimas casillas calculadas se guardan en memoria (384 MB como mucho). El mapa 2D y las vistas 3D muestran las cuevas abiertas al cielo; **Subsuelo** en el mapa 2D y **Rayos X** en las vistas 3D muestran las demás. Esculpir 3D cava y construye en ellas como en cualquier sitio: un cubo de 16³ bloques esculpido parte de las cuevas que hay ahí, con su agua y su lava, y las conserva como estaban cuando se esculpió.

### Capa a capa {#layer-by-layer}

La herramienta **Capa**, la primera del grupo Subsuelo, edita el mapa bloque a bloque, una capa cada vez: la forma de arreglar una cueva a mano, abrir una entrada, tapiar un lago o cavar una mina.

![La herramienta Capa: el mapa cortado a una altura, mostrada en la cabecera del mapa](images/layer-tool.png)

- **Ver una capa.** Con la herramienta en la mano, el mapa 2D se corta a una altura: el botón **Subsuelo** de la cabecera del mapa activa y desactiva el corte, su deslizador y su campo fijan la altura, y **PageUp** / **PageDown** lo mueven una capa (con **Shift**, 8 capas). El mapa muestra esa capa: la roca en gris (más oscura bajo y 0), el color de la tierra a menos de cuatro bloques de la parte superior del suelo y el color propio de un bloque donde se ha rellenado uno, las cuevas oscuras (más oscuras cuanto más profundo está su suelo), el agua azul, la lava naranja, los biomas de cueva teñidos, y el terreno por encima del corte atenuado. Cada casilla se compone una vez a cada altura y se guarda mientras el mapa sigue cortado, así que moverse por las capas solo vuelve a dibujar la imagen.
- **Editarla.** **Cavar** crea aire, **Llenar** rellena con la roca de la columna o con el terreno elegido en el panel Terreno, **Agua** y **Lava** vierten agua o lava quietas, **Bioma** pinta un bioma de cueva. **Layers under** y **Layers over** alcanzan ese número de capas alrededor del corte; con **Redondo** cada toque es una bola (un elipsoide con un pincel que no es redondo), así que un pincel redondo cava una bola y, si no, un cilindro. El borde del pincel es duro, bloque a bloque, y la selección lo limita como a cualquier pincel. El botón derecho vuelve a rellenar con la roca de la columna. Cada trazo es un paso que se puede deshacer.
- **Con el grafo de terreno.** Las cuevas creadas por el Cave System y los volúmenes de un grafo aparecen en la capa como las pintadas. Lo que se edita aquí se conserva cuando el grafo se vuelve a aplicar: los bloques que el grafo excavó antes siguen sus nuevos ajustes, y los bloques editados a mano quedan como están.

### Biomas por altura y biomas de cueva {#biomes-by-height-and-cave-biomes}

La herramienta **Bioma por altura** (grupo Subsuelo) pinta un bioma solo a ciertas alturas. Sus botones contienen los biomas de cueva del juego, **Cuevas frondosas**, **Cuevas de espeleotemas** y la **Oscuridad profunda**; cualquier otro bioma, incluido el de un mod, se elige en el panel **Biomas** mientras la herramienta está en la mano. Pinta de una de estas dos formas:

- **Entre alturas**: de **Lo más bajo** a **Lo más alto**, haga lo que haga el suelo: un bioma de cueva bajo el terreno, por ejemplo.
- **Sobre el suelo**: desde **Desde sobre el suelo** bloques por encima del suelo bajo el pincel hasta **Hasta sobre el suelo** bloques por encima de él, siguiendo el terreno por colinas y valles: un bioma de bosque en las copas de los árboles sobre un desierto, para que sus hojas sean verdes mientras la arena sigue siendo la de un desierto.

El juego guarda un bioma por cada celda de 4 × 4 × 4 bloques, y la pintura también (sobre el suelo, desde la primera celda entera por encima de la altura pedida), así que un bioma puede quedar bajo otro o por encima del de la superficie. Lo que ve el jugador sigue las reglas del juego: la hierba, las hojas, el agua y las enredaderas toman el color del bioma en el que están, bloque a bloque; el cielo, la niebla, la lluvia o la nieve y la música siguen el bioma donde está el jugador, así que volar a través de un bosque pintado sobre un desierto cambia el cielo y la niebla a los del bosque. Un bioma sobre el suelo cuesta memoria por cada celda pintada: píntalo tan alto como haga falta (40 bloques por defecto), no hasta el techo del mundo.

La exportación escribe los biomas de cueva, y decora sus cuevas como lo hace el juego:

- **Cuevas frondosas**: musgo sobre el suelo y el techo, alfombras de musgo, hierba, azaleas y azaleas florecidas, enredaderas de cueva colgando con bayas luminosas, flores de esporas, tierra enraizada con raíces colgantes, y pequeñas pozas de agua bordeadas de arcilla, donde crecen plantaformas grandes y pequeñas.
- **Cuevas de espeleotemas**: bloques de espeleotema a manchas sobre suelos, paredes y techos, estalactitas colgando y estalagmitas en pie, de espeleotema puntiagudo, gruesas en la base y finas en la punta (unidas donde se encuentran).
- **Oscuridad profunda**: sculk sobre el suelo, las paredes y el techo, venas de sculk aferradas a la roca de alrededor, sensores de sculk, chilladores de sculk (que pueden llamar al Warden, como los del propio juego) y catalizadores de sculk, cada uno con su entidad de bloque.
- Otras cuevas: liquen luminoso aquí y allá en paredes y techos.

Lo que recibe un bloque de la superficie de una cueva depende de su lugar: un suelo, una pared o un techo, lo plano que es el suelo, cuánto espacio hay por encima o por debajo. La decoración es la misma cada vez, sea cual sea la parte del mapa que se exporta. El sculk necesita la 1.19 o posterior; las versiones anteriores reciben lo que tienen.

### Rayos X en las vistas 3D {#x-ray-in-the-3d-views}

**Rayos X** en la cabecera de la Vista 3D y de Esculpir 3D (el ojo que escanea) dibuja los suelos y techos de las cuevas bajo el suelo a través de él, transparentes, cálidos cerca de la superficie y fríos en lo profundo: dónde excavan las capas de cuevas, a qué profundidad, cómo se extienden las redes. Caminar o volar por el terreno (el Jugador, su Fantasma) muestra cada cueva tal como es, para entrar en ella.

### Los objetos y su densidad en las vistas 3D {#objects-and-their-density-in-the-3d-views}

**Objetos** en la cabecera de las vistas 3D (el árbol) muestra u oculta los árboles, arbustos y rocas que colocan las capas de objetos; las estructuras colocadas se quedan. **Densidad** (la cuadrícula) colorea el terreno según cuántos objetos colocarán sus capas alrededor de cada columna, contados en celdas de 8 bloques y mostrados como objetos por cada 100 bloques², de pocos (azul) a muchos (rojo), con su escala abajo a la izquierda. El terreno donde no se coloca nada conserva sus colores, y los objetos se apartan mientras se muestra la densidad, para que se pueda ver lo espeso que será cada bosque, matorral o pedregal antes de exportar.
### El subsuelo en el mapa 2D {#underground-on-the-2d-map}

**Subsuelo** en la cabecera del mapa 2D (el cuadrado partido) corta el mapa a una altura: la roca en grises (la pizarra profunda más oscura), las cuevas oscuras, iluminadas por el relieve de su suelo y teñidas por su bioma de cueva, su agua y su lava en sus colores, y el terreno por encima del corte atenuado. Fija la altura a su lado.

## Estructuras y aldeas {#structures-and-villages}

La herramienta **Estructuras** (grupo Decoración) coloca aldeas y las estructuras propias del juego, leídas de tu propio Minecraft y de tus mods y ensambladas como lo hace el juego. En Ajustes de herramienta, elige qué colocar: en **Aldeas**, un tema (las llanuras, el desierto, la sabana, la taiga o la nieve del juego, o el pack de un constructor añadido con **Añadir un pack…**); en **Las estructuras del juego**, un puesto de saqueadores, los templos del desierto y de la jungla, una cabaña de bruja, un iglú, un naufragio, unas ruinas oceánicas, una ciudad antigua, unas cámaras de desafío, una fortaleza, unas ruinas de senderos, unos restos de bastión. Luego haz clic en el mapa para colocarla ahí o, para una aldea, arrastra un rectángulo que ella llena. Con una selección, **Llenar la selección** construye una aldea en ella.

Haz clic en una estructura colocada para seleccionarla: arrástrala para moverla, arrastra sus esquinas para cambiar el tamaño de una aldea, cambia su tema, su semilla, sus caminos, sus murallas y su densidad en Ajustes de herramienta; el botón derecho la quita. Las aldeas trazan sus caminos sobre el terreno, nivelan sus parcelas y pueden amurallarse.

La herramienta **Edificio** cambia un edificio de una aldea colocada a partir de un pack: un clic lo selecciona (su contorno, sus tiradores y su nombre en el mapa; su imagen, su archivo y su tamaño en Ajustes de herramienta), arrastrarlo lo mueve y traza un sendero desde su puerta hasta el camino más cercano, **R** lo gira un cuarto de vuelta, **Delete** lo quita (una granja con su campo), y Ajustes de herramienta pone en su lugar otro edificio del pack desde un menú de imágenes vistas desde arriba, sortea otro de su tipo o lo deja tal como se trazó. Cada cambio es un paso que se puede deshacer y se conserva con la aldea cuando se vuelve a construir.

Toda la historia, con cada ajuste, está en [Estructuras y aldeas](structures.md); [Packs de aldeas](village-packs.md) explica cómo hacer un pack con tus propias construcciones.

![La herramienta Estructuras en la mano: sus Ajustes de herramienta junto al mapa](images/structures-tool.png)

![La herramienta Edificio: una casa de una aldea de pack seleccionada, sus Ajustes de herramienta junto al mapa](images/building-tool.png)

## Todo el mapa a la vez {#the-whole-map-at-once}

**Editar ▸ Todo el mapa** aplica uno de los filtros del grafo de terreno a todo
el mapa, sin abrir el grafo:

![Editar ▸ Todo el mapa ▸ Erosión…: sus ajustes y el mapa antes y después](images/erosion-dialog.png)

- **Erosión**: la lluvia corre por las laderas y arrastra tierra de las alturas
  a los valles — cárcavas, flancos desgastados, abanicos de limo (el nodo Erosion:
  lluvia, erosión, depósito, capacidad, evaporación, pincel, semilla).
- **Erosión térmica**: la roca suelta se desliza allí donde una pendiente es más
  empinada de lo que puede sostener — derrubios al pie de los acantilados, crestas
  más suaves.
- **Ríos**: trazados por donde corre el agua de todo el mapa, cavados en el
  fondo de los valles, más anchos aguas abajo, con sus lagos, respetando el
  agua que ya hay en el mapa. Tienen la forma de los de la herramienta Río: por
  valles empinados caen de poza en poza, más estrechos y en V; en terreno
  suave corren más anchos sobre un lecho plano; su anchura varía un poco; sus
  orillas se abren en un valle donde corren hundidos bajo el terreno; y al
  llegar al mar su cauce sigue bajo el agua, difuminándose en el fondo.
  Bajo su agua el lecho es de grava, de arena en los bajíos (bajo un bloque
  de agua) y en los cauces bajo el mar; las orillas conservan su suelo, y
  también un lecho que el agua deja seco. Por dónde corre un río lo decide
  cuánta tierra drena allí: una parte de la tierra del mapa o, en un mapa
  muy grande, cuyos valles recogen cada uno solo una pequeña parte de ella,
  una cuenca de unos 900 bloques de lado con el ajuste por defecto (de 200 a
  4.000, de muchos ríos a pocos). **Ancho** es el ancho del río más
  grande; los demás son más estrechos cuanta menos agua recogen, hasta una
  cuarta parte de él, y se omite un afluente que sería aún más estrecho.
  El agua se sostiene como la sostiene el juego, bloque a bloque: el lecho bajo un
  escalón queda bajo el agua de encima (ningún dique de tierra atraviesa un río),
  un bloque de tierra aislado en el agua queda sumergido, y un lago está
  como mucho un bloque por encima del agua que tiene al lado. Un lago cubre como mucho
  1/64 de la tierra (cuatro veces más con **Lagos** al máximo, cuatro veces
  menos cerca de ninguno): una hondonada más ancha alberga uno en su fondo.
- **Lagos**: el agua llena las hondonadas hasta donde rebosan, bloque a bloque:
  cada lago queda a la altura de su borde o por debajo en todos los lados, en un solo nivel. Ningún
  lago cubre más de 1/64 de la tierra (o 64 bloques de lado): el
  agua de una hondonada más ancha queda más baja, un lago en su fondo (una hondonada
  casi plana en toda su extensión queda entera). Su
  fondo se cava en forma de cuenco, un bloque más hondo cada tres bloques desde su
  orilla, hasta 2 a 10 bloques cuanto más grande es; arena bajo sus bajíos,
  grava más al fondo, una playa de arena donde su orilla es plana (con **Llenar**, su
  suelo sube en su lugar).
- **Suavizar**, **Acentuar**, **Terrazas** (escalones planos a lo largo de toda la
  altura del mapa) y **Estratos** (repisas de roca a lo largo de las laderas).
- **Escalar y elevar**: el relieve escalado en torno al nivel del mar (el doble de
  alto, la mitad de alto…), luego subido o bajado un número de bloques.

Cada uno se abre en una ventana con sus ajustes — los de su nodo — y el mapa
en pequeño, antes y después, que se rehace un momento después de cambiarlos. **Aplicar
a todo el mapa** trabaja sobre una copia del mapa en segundo plano, con su
progreso y un Cancelar, y coloca el resultado como un solo paso que se puede deshacer.
La superficie del mapa se lee como la lee el nodo Map, el filtro la cambia,
y solo el cambio vuelve al suelo: su pintura se conserva (salvo los lechos
de los ríos), y también la roca de sus otros niveles y lo que se esculpió en 3D
encima. Hasta 4096 bloques de ancho, se lee cada bloque; un
mapa más grande se lee con una muestra cada pocos bloques y el cambio se reparte entre
los bloques intermedios, de modo que el suelo conserva su propio detalle. En un mapa de WorldPainter
de 5.888 bloques de lado, la erosión tarda unos veinte segundos, los demás
dos o tres, las terrazas y el suavizado menos de medio segundo.

### Nevada {#snowfall}

**Editar ▸ Todo el mapa ▸ Nevada…** cubre el mapa de nieve mediante una pequeña
simulación, tal como la dejarían el viento y las laderas:

![Editar ▸ Todo el mapa ▸ Nevada…: sus ajustes y la nieve que dejaría](images/snowfall-dialog.png)

- **Intensidad**: cuánta nieve cae, en bloques, antes de moverse.
- **Lo más bajo**, **Lo más alto** y **Transición**: la franja de alturas en la que cae,
  que se va aclarando a lo largo de tantos bloques más allá de cada extremo.
- **Lo más hondo**: la mayor cantidad de nieve en cualquier punto, en capas de nieve (8 forman un bloque).
- **Acumulación**: qué parte de la nieve se asienta donde cae; el resto
  se desplaza con el viento.
- **Pendiente máxima**: las laderas más empinadas que esto pierden su nieve, que se desliza
  hasta su pie.
- **Wind ▸ Fuerza** (hasta dónde arrastra la nieve, en bloques; 0 para nada) y
  **De** (0° norte, 90° este): el viento despeja las laderas que lo encaran y el
  terreno abierto, y deja la nieve a sotavento de las crestas y en las hondonadas, donde
  se forman ventisqueros.
- **Iteraciones**: pasadas de la simulación; más pasadas dan ventisqueros más suaves.
- **Solo en Frost y coberturas de nieve**: nieve solo donde está pintado Frost o una cobertura de
  capas de nieve.

La imagen junto a los ajustes muestra el mapa desde arriba con la nieve que
dejaría, rehecha a medida que cambian, con la parte de la tierra bajo la nieve
y el ventisquero más hondo. **Que nieve** la deposita en segundo plano, en un paso que se puede
deshacer, dentro de la selección si la hay: cada columna sube según la
profundidad de la nieve en octavos de bloque — las capas de nieve de Minecraft, de 1 a 8, y luego bloques de
nieve enteros debajo —, toma el terreno Nieve y se suaviza (diga lo que diga
el interruptor Suavizar terreno del mapa) para que la exportación escriba las capas. Una
cobertura de Frost o de nieve pintada ahí se quita de la columna, pues su nieve forma ahora parte
del suelo; el agua y el hielo de Frost se quedan como están.

## Las vistas 3D {#the-3d-views}

**Vista 3D** muestra todo el mapa en 3D, bloque a bloque, con las texturas del juego. Ponla en cualquier área; cada área de Vista 3D tiene su propio modo, su agua y su cámara.

- Arrastrar con el botón izquierdo gira la vista, con el derecho la mueve. La rueda vuela hacia el terreno bajo el cursor y de vuelta; Alt + rueda se acerca en torno al punto alrededor del cual gira la vista, Shift + rueda mueve la vista. Un doble clic mira al punto bajo el cursor.
- **W A S D** o las flechas vuelan sobre el mapa, **Q** y **E** bajan y suben (Shift: más rápido).
- La cabecera elige el modo (**Terreno**, **Altura**, **Pendiente**, **Bioma**, **Relieve**, **Color real**), **Mostrar agua**, **X-ray** (las cuevas bajo el suelo dibujadas a través de él, cálidas cerca de la superficie, frías en lo profundo), **Objetos** (los árboles, arbustos y rocas de las capas, mostrados u ocultos) y **Densidad** (el terreno coloreado según cuántos objetos colocarán sus capas, de pocos en azul a muchos en rojo), **Shaders** (el sol: el aspecto de un pack de shaders de Minecraft, con las sombras del sol proyectadas por las colinas y los árboles, sombra donde los bloques se cierran, una luz solar más cálida y los colores AgX del lado Render; se recuerda de una sesión a otra), y botones para mirar al centro de la vista del mapa o mostrar todo el mapa.
- En el aspecto **Terreno** cada bloque muestra su textura del juego y de los mods y packs de recursos leídos en el panel Bloques. **Ajustes ▸ Gráficos ▸ Texturas del juego en las vistas 3D** lo desactiva.
- Los mapas grandes se dibujan más bastos a lo lejos y con cada bloque cerca de los ojos; **Ajustes ▸ Gráficos** fija cuánto cargan las vistas (consulta [Ajustes](#settings)).

El panel **Esculpir 3D** es una vista 3D con las herramientas (abajo), y su modo **Jugador** recorre el terreno a pie como en el juego. El **Diorama** muestra el mapa desde justo encima como lo mostraría el juego. El lado Render lo renderiza con trazado de rayos.

![El espacio de trabajo 3D del lado Mundo: la Vista 3D sobre el mapa](images/view3d.png)

![La Vista 3D con X-ray activado: las cuevas brillando a través del suelo](images/xray.png)

## Esculpir 3D {#3d-sculpt}

[![Espacio de trabajo Esculpir 3D anotado, con los ajustes del pincel, los niveles y los mapas de pendiente y de altura.](assets/workspaces/3d-sculpt.webp)](assets/workspaces/3d-sculpt.webp)

Usa los ajustes del pincel para ajustar el trazo, y los mapas de pendiente y de altura para leer el suelo de alrededor. [Ver a tamaño completo](assets/workspaces/3d-sculpt.webp).

![El modo Jugador de Esculpir 3D, con las teclas listadas en la parte inferior](images/player-ghost.png)

Esculpir en 3D tiene su propio editor, **Esculpir 3D** (su espacio de trabajo está junto
a 3D; el botón **Esculpir** de la Vista 3D lo abre): una vista 3D que trabaja con
la herramienta elegida en el panel **Herramientas**, como lo hace el mapa, con sus Ajustes
de herramienta y el pincel que usa el mapa: el elegido en el panel
**Pinceles**, con su forma (imágenes personalizadas incluidas, giradas tal como están), su tamaño, su intensidad
y su rotación, los de **Ajustes del pincel**. Un pincel elegido ahí, o un tamaño
fijado ahí, pasa a ser el de Esculpir 3D al instante. Su espacio de trabajo muestra el panel Herramientas,
Ajustes de herramienta y Ajustes del pincel a la izquierda, y el mapa, el panel Pinceles
y los niveles a la derecha; la parte superior de la vista nombra la herramienta en la mano
y el pincel con su tamaño y su intensidad (un clic sobre él muestra el panel
Pinceles, resaltado un momento, y lo trae al espacio de trabajo si no está
ahí), y dice qué hacen los botones. (Un espacio de trabajo Esculpir 3D dispuesto por una
versión anterior recibe estos paneles una vez; uno al que se le dio el panel Herramientas a mano
se deja como está. Esculpir 3D tenía un pincel propio antes de la 0.4: cede su lugar
al compartido).

- **Subir / Bajar** esculpe en 3D: empuja la superficie hacia fuera (el botón
  izquierdo) o hacia dentro (el derecho) bajo el pincel, siguiendo su pendiente, una capa
  cada vez — a su **Velocidad** en Ajustes de herramienta, en bloques por segundo a plena
  fuerza —, y la forma del pincel fija cuánto avanza cada punto: un clic
  añade un bulto, mantenerlo pulsado lo hace crecer, y en un acantilado construye hacia fuera, formando
  voladizos, o cava cuevas en él.
- **Suavizar** suaviza las columnas bajo el pincel exactamente como lo hace en
  el mapa — el mismo núcleo, la misma fuerza y las mismas pasadas, y la forma del pincel (un
  sello también) solo da forma a su atenuación —: un trazo en 3D y otro en el mapa
  sobre el mismo lugar dejan las mismas alturas. (Smooth3d, desde su
  atajo, sigue fundiendo la materia esculpida en 3D, con el suavizado de Taubin).
- **Pintar terreno** pinta el terreno elegido en Terreno o en Bloques, o un
  ruido de varios, en las columnas bajo el pincel y en la materia
  esculpida ahí; el botón derecho devuelve el terreno propio del mapa. También en el
  mapa, Pintar terreno, el Pincel degradado y Pintura auto repintan la
  materia esculpida sobre las columnas que pintan.
- Los demás pinceles del mapa — Aplanar, Fijar altura, Hacer rugoso, el Pincel
  degradado, Pintar bioma, Pintura auto y Bioma auto, las coberturas del suelo, los objetos,
  los tamaños de árbol, las bolsas, las capas combinadas, el Pincel de agua, las losas — actúan sobre
  las columnas alrededor del punto bajo el cursor, como lo hacen en el mapa;
  el Cuentagotas e Inundar actúan donde
  apunta el clic. Una herramienta solo del mapa — las selecciones, Desplazar, Carretera,
  Río, las anotaciones — lo indica en la parte superior de la vista, donde el botón izquierdo
  pasa entonces a girar la vista y el derecho a moverla.
- El pincel se orienta hacia donde mira el terreno en toda su superficie — la media
  de las caras entre suelo y aire dentro de su radio (hasta 16 bloques),
  cada una contando por su área, menos hacia el borde —, no hacia la cara del
  bloque bajo el cursor: en una pendiente de escalones de un bloque, las huellas y las
  contrahuellas suman la pendiente, con unos pocos grados de margen (2,4° como mucho en una
  pendiente de 22°, donde la cara bajo el cursor se desviaba 52°), y se ajusta suavemente
  de un fotograma al siguiente a medida que el cursor se mueve. Subir / Bajar trabaja
  en vertical en pendientes de hasta 25°, sobre las mismas columnas que el Subir del mapa,
  y a lo largo de la superficie a partir de 40° (acantilados, paredes y techos de cuevas, también en
  Fantasma), con una transición entre ambos.
- El pincel de las herramientas que actúan sobre columnas (Pintar terreno, Suavizar y
  los pinceles del mapa) muestra exactamente las columnas que toma: su contorno, tan ancho en
  bloques como en el mapa, colocado sobre el terreno columna a columna, y en la
  vista del jugador los bloques de esas columnas marcados a cualquier altura, acantilados
  incluidos. Las herramientas que modelan en 3D muestran el pincel colocado siguiendo la pendiente.
- Shift + arrastrar mueve la vista, Alt + arrastrar (o el botón central) la gira.
  La rueda vuela hacia el terreno bajo el cursor, hasta unos pocos bloques
  por encima de él en un mapa de cualquier tamaño, y la vista gira en torno a ese punto
  a partir de entonces; Alt + rueda acerca la vista en torno al punto sobre el que
  gira; Shift + rueda avanza sobre el terreno; ⌘ (Ctrl) + rueda
  cambia el tamaño del pincel. En 3D un pincel
  esculpe como mucho 64 bloques alrededor: el trabajo de una pincelada crece con el cubo
  de su tamaño — una pincelada de Subir / Bajar tarda unos 18 ms a 64, 50 ms a
  96 y 145 ms a 128, y suavizar materia esculpida 32, 200 y 310 ms —, así que
  un pincel más grande trabaja como uno de 64 en las herramientas que modelan o pintan materia
  (Subir / Bajar, Pintar terreno), y la parte superior de la vista muestra su tamaño con
  el color de acento y Ajustes del pincel lo indica bajo **Tamaño**; los
  pinceles del mapa llegan tan lejos como en el mapa.
- **Jugador** camina por la vista como en Minecraft con Axiom, para ver y
  esculpir el terreno a la altura de un jugador: aparece donde mira el centro de
  la vista, con el cuerpo de Minecraft (0,6 × 1,8 bloques, los ojos a
  1,62) y su campo de visión.
  - Se parece al juego: las texturas de los bloques propios del juego (leídas
    del Minecraft instalado en el ordenador, como hace el panel Bloques),
    la luz del juego — las caras superiores a plena luz, los lados a lo largo de z y x más oscuros,
    las esquinas donde los bloques se cierran sombreadas como lo hace su iluminación suave —, su
    cielo azul con el sol cuadrado, sus nubes a 192 y su niebla, en la que
    se desvanece el terreno lejano. El agua profunda oscurece su fondo un nivel de luz por bloque.
    Los bloques que toma el pincel se marcan con el lavanda de Axiom, más brillante
    en el borde de lo que toma, y el bloque bajo el cursor (o la
    mira) se perfila como lo hace el juego. Sin Minecraft instalado,
    los bloques conservan sus colores. En Altura, Pendiente, Bioma y Relieve, la
    vista conserva su propio aspecto.
  - Con el cursor libre, funciona como el editor de Axiom: el botón izquierdo mira
    alrededor (igual que las flechas), el derecho usa la herramienta bajo el
    cursor (Alt + derecho: su inversa, Cavar para Esculpir), el central toma
    el bloque bajo el cursor para Pintar; Ctrl (⌘) + izquierdo gira en torno al
    punto bajo el cursor, Ctrl + derecho mueve la vista, Ctrl + central
    cambia el tamaño del pincel, y la rueda fija la velocidad de vuelo (del 10 al 800 %,
    también en la barra de la parte inferior, que lista lo que hacen los botones y las teclas).
  - Un clic presta el ratón a la vista, como en el juego: entonces mira alrededor
    al moverse, la mira apunta, el botón derecho usa la herramienta
    (construye) y el izquierdo su inversa (rompe); Esc devuelve el
    ratón. El clic que toma el ratón no esculpe nada.
  - Las teclas del juego: W A S D caminan, Ctrl (o W dos veces) esprinta, Space salta
    — mantenida, salta de nuevo al aterrizar —, dos veces seguidas vuela (Space sube, Shift o Q
    baja; dos veces de nuevo, o bajando volando hasta el suelo, aterriza), Shift (o Q)
    se agacha, y un jugador agachado no se cae de un borde; caminar contra un
    escalón de un bloque lo sube de un salto (el Salto automático de Minecraft). Girar o
    mover la vista con Ctrl hace volar.
  - **Fantasma**, elegido abajo a la derecha de la vista (**Caminando**,
    **Volando**, **Fantasma**) o con G (su tecla se puede cambiar en Ajustes ▸
    Teclado), vuela a través de todo, como el modo espectador del juego:
    dentro de las cuevas, bajo los voladizos, a lo largo de los túneles, para esculpir o pintar ahí.
    Space sube, Shift (o Q) baja, Ctrl más rápido, a la velocidad de vuelo. Con
    los ojos dentro del suelo, la vista ve a través de él — con sus bordes oscurecidos y
    **En el suelo** indicado en la barra — hasta el aire de más allá y lo que hay en
    él, las paredes y el suelo de una cueva, y el cursor y el pincel trabajan sobre esa
    superficie, la que se muestra. G de nuevo, o Volando, sale de Fantasma volando; dentro
    del suelo, el jugador sube hasta el primer aire que hay encima.
  - El agua frena y permite nadar, y bajo ella el mundo se vuelve azul y oscuro,
    como en el juego; la materia esculpida sobre el jugador lo levanta, y una caída
    fuera del mapa lo devuelve a donde estuvo por última vez. Con Jugador desactivado, la
    cámara orbital vuelve desde los ojos del jugador.

La materia esculpida se guarda en cubos de 16 bloques, cada uno representando todo su
cubo. Un pincel en el mapa que mueve el suelo bajo ella la arrastra consigo: en
las columnas que mueve el pincel, lo esculpido conserva su forma y se desplaza con
el suelo, hacia arriba o hacia abajo tantos bloques enteros como se movió el suelo ahí, y el
suelo que movió el pincel se ve alrededor (un solo paso que se deshace con el del pincel).
Un voladizo sigue siendo un voladizo bajo un Subir, Bajar o Suavizar ligero a su
lado, en el mapa o en Esculpir 3D. Los trazos en 3D conservan solo los cubos que
cambian, y al abrir un mapa se descartan los cubos que no contienen nada propio —
las versiones anteriores los creaban en todo el alcance del pincel, y el suelo
cambiado bajo ellos más tarde no se veía ahí —, indicando cuántos.

El pincel se coloca sobre la pendiente bajo el cursor, leída de la materia
de alrededor y suavizada en cinco bloques, de modo que se desliza sobre los escalones del terreno
sin temblar, y un pincel personalizado conserva su forma en una ladera. Donde
esa pendiente suavizada y la cara apuntada no coinciden — al pie de un
acantilado, en un borde, en una hondonada — gana la cara, para que el pincel siempre
trabaje hacia el ojo, nunca dentro de la materia ni a lo largo de ella. La Vista 3D normal solo muestra el mundo
(su rueda funciona igual).

De cerca, cada bloque se distingue por un matiz propio y una fina línea a lo largo de sus
aristas (que se desvanece a unas pocas decenas de bloques), y el agua que baja en escalones — los
niveles de un río que desciende por una pendiente — muestra sus cascadas.

Cómo se guarda la materia esculpida está en [internals](internals.md#sculpted-volumes).

## Diorama {#diorama}

El **Diorama** (Beta) es una vista del mapa desde justo encima, como lo
mostraría el juego desde el cielo: bloque a bloque, con las texturas del juego
(y las de los mods y packs de recursos leídos en el panel Bloques), los
árboles, plantas, casas y demás objetos que colocaría la exportación, el agua
sobre los bajíos dejando ver su fondo, y una luz desde el noroeste
que hace legibles las pendientes, los acantilados y los valles, con cada árbol y cada edificio proyectando
su sombra hacia el sureste. Es un editor como el mapa y la Vista 3D,
en la sección **Ver** del selector de un área: ponlo junto al mapa 2D para
pintar en uno y ver el resultado en el otro, hazlo flotante o dale toda
la ventana. Sigue las ediciones del mapa: las teselas cambiadas se reconstruyen,
y las antiguas se muestran hasta entonces. Pueden abrirse varias áreas de Diorama a
la vez, como varias Vistas 3D: cada una tiene su propia posición, zoom, giro y Superficie
o Cuevas, guardados con la disposición (cada una construye sus propias teselas, así que dos ocupan
el doble de memoria que una).

![El Diorama sobre una aldea, con cada bloque texturizado](images/diorama.png)

![El Diorama con Cuevas activado: los suelos de las cuevas bajo una altura](images/diorama-caves.png)

- Arrastra para desplazarte, la rueda (o un pellizco) para hacer zoom, hasta los bloques,
  **Space** para volver al centro del mapa.
- **R** gira la vista un cuarto de vuelta en sentido horario (**Shift + R** al revés): norte,
  este, sur u oeste arriba. La pequeña **N** de abajo a la derecha apunta al norte.
- **Cuevas** (el botón de la cabecera del área, o **C**) muestra lo que hay
  bajo una altura: los suelos de las cuevas, los barrancos y los lagos de cueva, con sus
  propios bloques, más oscuros cuanto más por debajo de ella están, y la roca casi
  negra. **Page Up** y **Page Down** mueven la altura un bloque (**Shift**: 8
  bloques); los ajustes tienen un deslizador. Por encima del terreno muestra la superficie.
- La franja de la parte superior dice qué se muestra, el bloque bajo el puntero
  (x, y, z: y es la parte superior del bloque visto), cuántos chunks hay a la vista y
  qué dirección queda arriba; su engranaje contiene los ajustes: Superficie o Cuevas, la
  altura, qué dirección queda arriba y cuán marcado es el relieve. La franja de la
  parte inferior lista las teclas.

Las teselas las construye el propio exportador, en segundo plano, empezando por las más cercanas
a la vista, así que lo que se ve es lo que escribiría una exportación. De cada columna
se conserva solo lo que puede verse desde arriba: donde algo está bajo aire o
agua, con lo que hay encima. Un mapa de 1024 × 1024 bloques se construye en
alrededor de un cuarto de segundo en un M4, y un fotograma tarda unos 2 ms de la
tarjeta gráfica. De lejos cada tesela es una pequeña imagen; de cerca cada bloque
se dibuja con su textura. Los suelos de las teselas vistas hace más tiempo se
descartan pasados 384 MB, y se reconstruyen al volver a mirarlos.

## Color real {#true-colour}

> 📷 **Captura:** la misma parte de un mapa lado a lado en dos áreas de Mapa (el espacio de trabajo **Mapas**): el modo Terreno a la izquierda, Color real a la derecha, con un pack de recursos leído.

**Color real** muestra el mapa tal como se verá en el juego una vez exportado,
en lugar de con los colores propios de Massif: la parte superior de cada bloque es del color de su
textura, y la hierba, las hojas, las enredaderas y el agua toman el tinte que el juego les da
en el bioma en el que están, pintado o automático, leído de los mapas de
color del juego según la temperatura y las precipitaciones del bioma (o los colores que el
propio bioma indica: badlands, pantanos, océanos cálidos). Un bioma Río pintado
de azul en el modo Bioma tiene aquí la hierba verde, como en el juego. Las plantas de las coberturas
y los bloques de los árboles también se muestran con sus propios colores, igual que los bloques
de los mods, a partir de sus texturas. Las vistas 3D tienen el mismo modo: sus
texturas teñidas de la misma manera.

Los colores vienen de los bloques leídos en el panel **Bloques**: los del juego,
luego cada mod, luego cada pack de recursos añadido ahí, en su orden, y gana el último
pack, como gana un pack que está más arriba en la lista del juego (haz clic derecho en la ficha de un pack
para leerlo antes o después). Como en el juego, cada pack va por encima de cada
mod, sea cual sea el orden en que se añadieron: un pack que cambia las texturas o
los colores de los bloques de un mod (el de ArdaCraft sobre las hierbas y las hojas de Conquest Reforged)
muestra su propio aspecto, sus texturas, sus modelos y sus mapas de color. Los `colormap/grass.png` y
`foliage.png` de un pack sustituyen a los del juego, y los packs hechos para OptiFine (o MCPatcher)
dan a los bloques mapas de color propios: `optifine/colormap/*.properties` con
sus `blocks=`, leídos según temperatura y precipitaciones (`format=vanilla`), según
bioma y altura (`format=grid`, una columna por bioma según la numeración de OptiFine, una
fila por bloque de altura desde `yOffset`) o como un solo color (`format=fixed`),
y `water.png`, `pine.png`, `birch.png`, `swampgrass.png`,
`swampfoliage.png`, y `palette.block.*` en `color.properties`. También se leen los packs que se dejan
como carpetas en la carpeta `resourcepacks` de una instancia. Una nota abajo a la
izquierda del mapa indica de quién son los colores que muestra. El lado Render tiñe
sus bloques con los mismos mapas.

La vista se dibuja tesela a tesela en segundo plano, como los demás modos, y
de nuevo donde se edita el mapa, o cuando se leen otros bloques u otros packs.

## Mods y packs de recursos {#mods-and-resource-packs}

Massif pinta con cada bloque de tu juego, y de los mods y packs de recursos que le des. **Archivo ▸ Juego y mods…** (también **Juego y mods…** en la parte superior del panel Bloques) los elige:

- **Minecraft**: la versión del juego que se lee, encontrada entre las instalaciones del launcher. **Elegir…** lee **el jar de cliente de otra versión**.
- **Mods**: **Añadir mods…** toma los jars de los mods con bloques (de la carpeta `mods` de tu instancia), los packs de recursos (`.zip`) que les dan sus texturas, y las listas de bloques hechas para WorldPainter (`.csv`) que dan sus estados: sus bloques se pintan y se exportan como los del juego. **Instancia…** toma de una vez la instancia de un modpack (CurseForge, Prism, Modrinth…): sus mods con bloques, sus packs de recursos y sus listas de bloques, sobre la versión del juego con la que se juega.
- Cada mod o pack es una ficha: haz clic derecho en ella para **Leer antes** o **Leer después (gana)**, como gana un pack que está más arriba en la lista del juego, o **Quitar** para quitarlo.

Una vez leídos, los bloques de un mod están en el panel **Bloques** y entre los terrenos, sus biomas en el panel **Biomas** (consulta [Biomas de mods y data packs](#biomes-of-mods-and-data-packs)), sus texturas en las vistas 3D y en [Color real](#true-colour), y sus estructuras entre las de la herramienta Estructuras. Un pack de recursos leído cambia las texturas y los colores que muestra Massif, por encima de los propios de los mods. La exportación escribe los bloques de los mods por sus ids: abre el mundo con esos mods instalados. El diálogo de exportación avisa cuando la versión elegida no conviene a los mods del mapa.

![Archivo ▸ Juego y mods…: la versión de Minecraft encontrada, los mods y las instancias](images/game-and-mods.png)

### Paletas de bloques {#block-palettes}

Una paleta de bloques dice de qué están hechos los terrenos de un mapa: la hierba,
la roca, la arena, la grava y la nieve que el generador coloca según la altura y la pendiente (y el
basalto y la piedra negra a lo largo de un mar de lava), los demás terrenos naturales (tierra,
podzol, musgo, barro, arcilla, hielo…) y la roca bajo ellos, donde se excavan las cuevas
y se colocan los minerales. Lagos, Ríos, la pintura automática y los pinceles
pintan los mismos terrenos, así que sus playas y sus lechos también siguen la paleta.
Un terreno que una paleta omite es el propio del juego; los terrenos propios tuyos
nunca se tocan.

![La ventana de paletas de bloques](images/palettes.png)

**Vanilla**, los bloques del juego, viene con Massif. Un mod puede tener también una paleta
de sus bloques, que solo se ofrece una vez leídos los bloques de ese mod (consulta
[Bloques de mods](#blocks-from-mods)): los menús listan Vanilla, las paletas
de los mods leídos para este mapa y las tuyas. Massif no conoce ningún mod en su
código: la paleta de un mod son datos, un *perfil de mod* que viene con Massif
(`crates/massif-core/assets/mods/<namespace>/`: el nombre del mod, la versión
del juego para la que está hecho y su paleta), y cualquier mod puede tener uno.

El perfil de Conquest Reforged, por ejemplo, tiene una paleta hecha a partir de las listas
que Conquest escribe para WorldPainter (`conquest_wp.csv`): sus bloques de hierba,
su tierra marga y su tierra parda, suelos de bosque para el podzol, musgo esfagno, barros,
calizas grises y musgosas, piedras pequeñas y rocas en terreno rocoso, arena
tostada en las playas, gravas y guijarros en los lechos de ríos y lagos, nieve sobre
caliza helada, hielo glaciar y basalto meteorizado, con varios bloques compartiendo
cada superficie por manchas. La roca de debajo sigue siendo la piedra del juego, así que los
minerales son los del juego.

**Elegir una.** **Bloques** en los ajustes de Mapa nuevo elige la paleta de un
mapa nuevo; su vista previa la muestra, y la línea bajo los ajustes nombra la
versión para la que es: la que indica el perfil de su mod. Cuando una paleta usa
los bloques de un mod aún no leído pero instalado en una instancia de este ordenador,
**Crear mapa** (y **Bloques** en el panel Info) lee esa instancia como lo hace
**Usar** en el panel Bloques. Más tarde, **Bloques** en el panel Info (Mundo)
pasa todo el mapa a otra paleta de una vez, en un paso que se puede deshacer: no se
vuelve a pintar nada, los terrenos simplemente se hacen de otros bloques. El mapa guarda
su paleta en su archivo.

**Las tuyas.** **Editar paletas…** al final de cualquiera de los dos menús abre las
paletas. Vanilla y las paletas de los mods leídos se muestran tal como son: **Duplicar** crea una
tuya a partir de cualquiera de ellas, **De este mapa** una con los bloques de los terrenos del mapa
abierto. Elige un terreno (primero los del generador, luego los demás, con un
punto marcando los que fija la paleta), luego cada una de sus capas desde la
superficie hacia abajo: hasta qué profundidad llega, si sus bloques se reparten por manchas y de qué
tamaño, y sus bloques, cada uno con un peso (su proporción se muestra al lado).
Haz clic en una capa para elegirla, luego en un bloque de la cuadrícula de debajo (los del juego y
los de los mods leídos en Bloques, con una búsqueda) o escribe cualquier id con sus propiedades
(`mod:block[axis=x]`), para un bloque de un mod o pack de recursos no leído aquí.
**+ Layer** añade una debajo de las demás, **Volver al del juego** deja el
terreno al juego. **Roca bajo los terrenos** fija la roca por encima y
por debajo de Y 0. Tus paletas se guardan con los ajustes de Massif; una que haya cambiado desde
que se dio a un mapa se le vuelve a dar eligiéndola en **Bloques**.

### Bloques de mods {#blocks-from-mods}

Massif pinta con los bloques de cualquier mod igual que con los del juego: los 17.000
bloques de Conquest Reforged, Chipped, Macaw's y similares, hechos para Forge,
NeoForge, Fabric o Quilt. Ningún mod recibe un trato aparte: lo que Massif lee de
uno (su jar, su instancia, su lista para WorldPainter) lo lee de todos.

> 📷 **Captura:** el panel Bloques con los bloques de un mod listados bajo su nombre, la búsqueda encontrando uno, **Todas las formas** activado.

**Juego y mods.** El panel Bloques lista los bloques con los que pintar; de qué
juego y de qué mods vienen se fija en **Archivo ▸ Juego y mods…**, que también se abre
con el botón de la parte superior del panel Bloques: la versión de Minecraft
(encontrada junto a cada instancia y allí donde la guardan el launcher oficial, CurseForge
en cualquier unidad, la Modrinth App, Prism, MultiMC, ATLauncher o GDLauncher;
**Elegir…** para otro jar), los mods y las instancias. El
panel Terreno son los terrenos propios del mapa.

**En un solo paso, desde la instancia del modpack.** Massif busca en las
instancias instaladas en este ordenador (CurseForge, Prism, MultiMC, Modrinth o el
launcher oficial, en cualquier unidad) mods con bloques, sean cuales sean los mods.
Los que tienen bloques aún sin leer se listan en **Archivo ▸ Juego y mods…**
(también el botón de la parte superior del panel Bloques) bajo
**Mods con bloques en tus instancias de Minecraft**: cada instancia en una fila,
con su loader, la versión del juego con la que se juega y cuántos mods con
bloques tiene, y **Usar** la lee. Haz clic en una fila para desplegar sus mods, uno por
línea, por nombre: el nombre que el mod se da a sí mismo (en `mods.toml`,
`fabric.mod.json` o `mcmod.info`), o si no el nombre de archivo de su jar sin sus
versiones ni su loader, luego su id y cuántos bloques tiene; pasa el puntero por un mod
para ver el nombre de archivo de su jar. Cuando hay muchos, una búsqueda sobre la lista encuentra
instancias y mods por nombre, id o nombre de archivo, y despliega las instancias en
los mods que encuentra. Las instancias con listas de bloques para WorldPainter
van primero. **Instancia…** lee cualquier otro modpack: elige su carpeta (la que
contiene `mods`, o la propia de la instancia). Leer una instancia:

- lee sus mods que tienen bloques (los demás, Sodium, Iris y similares,
  se omiten), su lista de bloques hecha para WorldPainter (ver más abajo) y
  los packs de recursos que tiene activados en el juego;
- lee los bloques que crean sus scripts de KubeJS, como un mod llamado KubeJS: los
  que registran sus scripts de arranque (`StartupEvents.registry('block', …)`, u
  `onEvent('block.registry', …)` antes de KubeJS 6), con el nombre, el tipo
  (un cubo, una losa, unas escaleras, una valla, un muro, un cultivo) y las texturas que el script
  les da (`displayName`, `textureAll`, `texture('up', …)`, `model`), las
  texturas de su carpeta `kubejs/assets`, como los crea el propio KubeJS cuando
  arranca el juego; y los estados, modelos y texturas escritos en esa
  carpeta, que se imponen a lo que Massif deduce de un script. Massif lee los
  scripts, no los ejecuta: un bloque cuyo id se construye por código (en un
  bucle, a partir de una variable) no se conoce;
- los lee sobre la versión del juego con la que se juega la instancia, cuando esa versión está instalada en este ordenador;
  si no, sobre la versión leída ahora, y el panel lo indica.

**Un archivo cada vez.** **Añadir mods…** toma los jars de los mods (de la
carpeta `mods` de una instancia), packs de recursos (`.zip`, leídos después de los mods:
las texturas de un pack sustituyen a las de su mod) y listas de bloques para WorldPainter
(`.csv`). Cada uno aparece como una ficha; hacer clic en ella lo quita. Se
recuerdan, y se vuelven a leer cada vez que arranca Massif.

**Texturas conectadas.** Fusion dibuja una textura a lo largo de varios bloques
(continuous), según la posición (random) o unida a los bloques de al lado
(connecting), a partir de una hoja de teselas que describe su `.png.mcmeta`;
OptiFine (y Continuity, que lee sus archivos) hace lo mismo a partir de
`optifine/ctm/**/*.properties`: `method=ctm` (47 teselas), `ctm_compact`,
`horizontal`, `vertical`, `repeat` y `random`, para las texturas
(`matchTiles`) o los bloques (`matchBlocks`) que nombran, en las caras que nombran.
El panel Bloques muestra cada bloque con la tesela de un bloque aislado, al
tamaño de un bloque. En la vista Color real, de cerca, cada cara superior muestra las teselas
que le dan sus vecinos: un bloque se une a los del mismo bloque a la misma
altura a su lado.

**Los bloques.** Los bloques de un mod van después de los del juego, en sus propias pestañas
creativas cuando las da (`assets/<namespace>/groups/*.txt`: las 36 de Conquest
Reforged, Cobble and Brick, Advanced Masonry, Roofing…), con sus texturas y nombres reales, o si no por
familia. Una familia que el nombre de un bloque no indica se deduce de cómo se
dibuja el bloque: una cruz de dos planos, un cultivo o unas hojas forman una planta (el
`amaranth`, el `cattail` o la `barley` de un mod), unos tablones o un tronco forman madera (sus
vallas, puertas, carteles), ladrillos, roca o piedra un bloque de construcción. Una planta
dibujada con un modelo propio (la lenteja de agua, el trébol, la hojarasca,
la hiedra o las borlas de Regions Unexplored) se reconoce por las etiquetas de plantas del juego en las que la pone el mod
(flores, brotes, hojas, cultivos, lo que los árboles atraviesan al crecer, lo que se
escala), una maceta con ella no. Los bloques de suelo de un mod (`silt_grass_block`,
`peat_dirt`, `volcanic_ash`, y los que no son del todo enteros, `peat_dirt_path`,
`silt_farmland`) van con los suelos. Los bloques enteros, las plantas y los bloques del
suelo se muestran al principio; **Todas las formas** añade todas las demás formas (las
pestañas de un mod listan cada bloque una vez, y sus formas lo siguen): losas, escaleras,
arcos, capiteles, losas verticales, vallas, puertas… La búsqueda recorre
todos los bloques y formas, marcados o no. Un bloque
entero se convierte en un terreno y cualquier otro (una planta, una forma) en una cobertura del suelo, como
los del juego. Los terrenos de un mod se mezclan, se disponen en patrones y en lechos, y
sirven a la pintura automática como cualquier otro. Las plantas altas de un mod (sus lilas,
peonías…) crecen en sus dos mitades, y sus plantas crecen
sobre su propio suelo: su hierba, su musgo, sus suelos de bosque, sus tierras, sus suelos, sus limos,
sus barros y su turba cuentan como suelo fértil.

**Cualquier bloque por su id.** Para un bloque que nada del panel encuentra, escribe su id
en el campo bajo la búsqueda, con sus propiedades si las tiene:
`regions_unexplored:redwood_log[axis=x]`. **Como terreno** lo pinta como
suelo, **Como cubierta** lo hace crecer sobre el suelo. Un bloque entre los leídos
conserva sus texturas; otro se escribe tal como se tecleó y se dibuja en gris, y el
juego necesita su mod para tenerlo. Un id o una propiedad mal escritos indican qué falla,
y se rechaza una propiedad que la lista para WorldPainter de un mod no da.

**La lista de un mod para WorldPainter.** Algunos mods escriben una lista de sus bloques
para WorldPainter, en el formato de materiales personalizados de WorldPainter (`<mod>_wp.csv`,
que WorldPainter lee de la carpeta `materials` de sus ajustes:
Conquest Reforged escribe `conquest_wp.csv`), y algunos, junto a ella, la lista
de todos los bloques que registra el juego (`blocks-pls.txt`). Massif las lee para
cualquier mod, desde la instancia o desde la carpeta de WorldPainter, así que un usuario de WorldPainter
encuentra los mismos bloques: la lista da cada propiedad de cada bloque
y los valores que toma; la lista del registro distingue los bloques reales de los
archivos de bloque del jar que el juego nunca registra (79 en el de Conquest), que
Massif omite. Los objetos (schematics) hechos con bloques con forma de un mod mantienen sus estados válidos cuando se
giran o se reflejan: un arco orientado norte–sur pasa a este–oeste, y las formas izquierda y
derecha se intercambian en un reflejo.

**Perfiles de mod: una paleta para cualquier mod.** Lo que Massif sabe de un mod más allá
de su jar son datos, una carpeta por mod en `crates/massif-core/assets/mods/`,
con el nombre del namespace de sus bloques. Massif incluye perfiles para Conquest
Reforged (`conquest`), Biomes O' Plenty (`biomesoplenty`), Regions
Unexplored (`regions_unexplored`) y Oh The Biomes We've Gone
(`biomeswevegone`); un perfil solo se usa una vez leídos los bloques de su mod.
Cualquiera puede escribir uno para otro mod, sin código:

- `profile.json`: el nombre del mod tal como lo da su jar, su namespace y la
  versión del juego para la que está hecho:

  ```json
  { "name": "Regions Unexplored", "namespace": "regions_unexplored", "minecraft": "1.21.1" }
  ```

- `biomes` en `profile.json` (opcional): el bioma que pide cada uno de los bloques
  del mod. Un terreno hecho con ese bloque (desde el panel Bloques) lo toma
  donde el bioma se deja en automático: **Bioma auto**, el modo Bioma
  del mapa y la exportación le dan ese bioma, como la arena de un desierto da el
  desierto. El barro de turba de Regions Unexplored es su bayou, su podzol de limo su
  bosque otoñal de arces:

  ```json
  { "name": "Regions Unexplored", "namespace": "regions_unexplored", "minecraft": "1.21.1",
    "biomes": { "regions_unexplored:peat_mud": "regions_unexplored:bayou" } }
  ```

- `palette.json` (opcional): una paleta de bloques con los bloques del mod, con los del
  juego mezclados a tu gusto. `terrains` asocia un terreno integrado (`Grass`,
  `Dirt`, `Coarse Dirt`, `Podzol`, `Moss`, `Mud`, `Clay`, `Rocky`, `Sand`,
  `Red Sand`, `Gravel`, `Snow`, `Ice`, `Basalt`…) a sus capas desde la
  superficie hacia abajo: bloques con sus pesos, un rango de profundidad en bloques, y
  `patches`, el ancho de las manchas de sus bloques. `colors` da el color de cada
  bloque del mod, para el mapa antes de que se lea el juego. La forma más fácil
  de escribir una: crea la paleta en **Editar paletas…** con el mod leído,
  y luego cópiala de los ajustes de Massif.

  ```json
  { "name": "Regions Unexplored", "colors": { "regions_unexplored:peat_mud": [67, 56, 45] },
    "terrains": { "Mud": { "strata": [ { "blocks": [["minecraft:mud", 2], ["regions_unexplored:peat_mud", 2]],
                                         "depth": [2, 4], "patches": 4 } ] } } }
  ```

Recompila Massif y el perfil queda incluido. `MASSIF_MOD_JARS=<the mod's jar>
cargo test -p massif-assets mod_profiles_match_their_mods` lo comprueba contra
el mod: su nombre, que cada bloque sea un bloque entero con su textura y un estado que el
mod da, y los colores (imprime los correctos). Los preajustes del pincel
degradado no necesitan nada por mod: pintan los terrenos integrados, que la
paleta de un mod hace con sus bloques.

**Exportar para el mod.** Un mod está hecho para una versión del juego:
el de Conquest Reforged para Minecraft 1.20.1, como dice su jar. Cuando el mapa usa
los bloques de un mod, **Exportar** elige esa versión y la carpeta `saves` de la instancia,
y lista cada mod bajo **Mods** con cuántos de sus bloques usa el
mapa. Avisa, en rojo, cuando se elige otra versión (puede que el juego no
cargue los bloques del mod; **Exportar para** esa versión la restablece), cuando un bloque
viene de un mod que Massif no ha leído, y cuando un estado no es ninguno de los del
juego según la lista del mod. Los bloques se escriben con sus propios ids y estados
(`conquest:travertine_brick_small_arch[direction=eastwest,waterlogged=false]`),
así que abre el mundo con los mismos mods en el juego. Antes de Minecraft 1.13,
donde los bloques van numerados, los bloques de un mod se escriben como piedra.

**Comprobado contra el juego.** Un mapa pintado con 150 de los bloques de Conquest
Reforged (terrenos, mezclas, patrones, plantas y objetos girados
en todas direcciones) se exporta para 1.20.1 y se vuelve a leer con un lector independiente:
cada estado de bloque escrito es uno de los 726.881 que registra el juego.
El jar de 222 MB de Conquest Reforged se lee con Minecraft 1.20.1 en alrededor de medio
segundo, y sus bloques ocupan unos 70 MB de memoria.

## Bloques reales {#real-blocks}

Massif lee los bloques del juego de tu propia instalación: el jar de
cliente de una versión publicada, encontrado donde lo guardan el launcher oficial, CurseForge,
Prism o la Modrinth App (en cualquier unidad, en Windows, macOS y
Linux), o elegido a mano. Nada del juego se
copia en Massif ni en el repositorio; el jar se lee en su sitio, en una
fracción de segundo, cada vez que arranca Massif.

![El panel Bloques](images/blocks-panel.png)

- Cada archivo de estados de bloque da un bloque; su modelo, seguido a través de sus
  padres, da las texturas de su cara superior, sus lados y su cara inferior; la hierba, las hojas
  y el agua se tiñen como en el juego (colores de llanura).
- Los bloques y terrenos del mundo abierto toman los colores reales de sus
  texturas, en el mapa y en la vista 3D.
- El panel **Terreno** dibuja cada terreno con las texturas de su bloque principal.
- El panel **Bloques** lista cada bloque del juego por familia (suelo,
  piedra, minerales, madera, plantas, bloques de construcción, bloques de colores, Nether,
  End), con un campo de búsqueda y la versión de la que leer. Hacer clic en un bloque
  entero lo convierte en un terreno del mundo (hierba, podzol y micelio sobre
  tierra, como en el juego; otros bloques unos cuantos de profundidad sobre la roca natural) y
  lo pinta. Hacer clic en cualquier otro bloque (una flor, hierba, una alfombra, coral…)
  lo convierte en una cobertura del suelo que lo hace crecer, y la pinta.
- **Mods** en el panel Bloques añade los bloques de los mods: consulta
  [Bloques de mods](#blocks-from-mods).

## Importar {#importing}

Massif trae lo que ya tienes:

- **Un mundo de WorldPainter** (`.world`): **Archivo ▸ Importar mundo de WorldPainter…**, la pantalla de inicio, o suéltalo en la ventana. Entran sus terrenos, alturas, agua, biomas, capas (coberturas, árboles, objetos personalizados, bolsas, anotaciones, túneles y capas flotantes), selecciones y ajustes; **Archivo ▸ Informe de importación…** dice qué entró, qué se dejó fuera, y ofrece convertir en suelo propio las coberturas de bloques de capa que colocan algunos mapas (los de Conquest Reforged). A dónde fue cada herramienta de WorldPainter: [Si vienes de WorldPainter](coming-from-worldpainter.md); sus capas: [Las capas de WorldPainter en Massif](#worldpainters-layers-in-massif).
- **Un mundo de Minecraft Java**: **Archivo ▸ Importar mundo de Minecraft…**: su terreno, su agua, sus biomas y sus plantas, y lo que hay sobre él, de cualquier versión que Massif exporta. Consulta [Importar un mundo de Minecraft](import-minecraft.md).
- **Un mapa de alturas**: una imagen en escala de grises convertida en un mundo nuevo, o exportada de vuelta. Consulta [Mapas de alturas](#height-maps).
- **Un lugar real**: el relieve de un lugar de la Tierra, como mundo nuevo o dentro del mapa. Consulta [Lugares reales](#real-places).
- **Máscaras**: imágenes pintadas sobre el mapa como anotaciones, una capa, un terreno, un bioma, agua o la altura. Consulta [Importar máscara](#import-mask).
- **Imágenes de referencia**: una imagen sobre o bajo el mapa para calcar encima, nunca exportada. Consulta [Imágenes de referencia](#reference-images).
- **Una copia o una región de este mapa**, editada en otro sitio: **Archivo ▸ Fusionar mapa Massif…**. Consulta [Trabajar en equipo](#working-together).
- **Packs**: **Archivo ▸ Importar pack…** añade un `.massifpack` que alguien ha compartido. Consulta [Packs](#packs).

![El Informe de importación de un mundo de WorldPainter](images/import-report.png)

## Mapas de alturas {#height-maps}

- **Archivo ▸ Mundo nuevo desde un mapa de alturas…** crea un mundo a partir de una imagen en escala de grises
  — un PNG de 16 bits de Gaea, World Machine o un editor de imágenes (también se leen JPEG,
  OpenEXR y `.r16` / `.r32` en bruto y cuadrados): qué altura representan el negro
  y el blanco, cuántos bloques cubre un píxel, el nivel del mar;
  los terrenos se pintan según la altura y la pendiente. La pantalla de inicio también lo
  ofrece.
- Los mapas de alturas **OpenEXR** (`.exr`) conservan sus flotantes íntegros, de 16 o 32 bits:
  Massif lee su canal `Y` (o la luminancia de `R`, `G` y `B`),
  muestra los valores más bajo y más alto del archivo, y empieza con el negro y el
  blanco en esas mismas alturas (dentro de los límites del mundo), para que las alturas
  en bloques vuelvan a donde estaban; un EXR de fracciones de 0 a 1
  empieza en las alturas habituales.
- **Archivo ▸ Compartir imagen…** dibuja imágenes del mapa listas para publicar en
  Discord o Reddit, y las muestra en un carrusel para elegir (las flechas,
  las miniaturas o ← →): **Diorama**, todo el mapa como un bloque con sus
  lados, sobre un fondo suave; **Relieve**, una vista baja del relieve más
  espectacular del mapa, con el sol bajo y de lado; **Mapa**, el mapa desde arriba
  con los colores que el juego da a sus bloques (con los colores de sus terrenos cuando
  no se han leído los bloques del juego),
  con una escala y una flecha del norte; **Mapa y relieve**, ambos lado a lado. Una
  banda en la parte inferior da el nombre del mapa, su tamaño y la versión de
  Minecraft, con la marca de Massif; puede omitirse, o ser clara u oscura. Las
  imágenes son 16:9 (1920 × 1080), cuadradas (1080 × 1080) o 4K, dibujadas en unos
  pocos segundos a partir de una copia del mapa; **Copiar** pone la elegida en el
  portapapeles, **Guardar PNG…** la guarda.
- **Archivo ▸ Exportar mapa de alturas…** guarda la superficie del mapa (con sus niveles y
  lo esculpido) como un PNG de 16 bits, con el negro en el fondo del mundo y el blanco
  en su techo, o, con el formato **OpenEXR** elegido en el diálogo, como un EXR
  de un solo canal `Y` de flotantes de 32 bits que contiene la altura de cada columna en bloques,
  para Gaea, World Machine o Houdini.
- En un grafo, el nodo **Archivo de entrada** trae un archivo como relieve: un mapa
  de alturas (estirado sobre el terreno, con el negro y el blanco a cualquier altura), un
  `.world` de WorldPainter o un `.massif` (ajustado al terreno, o leído en
  su propio lugar). Sus salidas Height, Water y Colour funcionan como las del nodo
  Map, y el archivo se vuelve a leer cuando cambia. La flecha junto a
  **Aplicar al mapa** del Visor del generador guarda lo que crea un grafo como un mapa de alturas
  PNG de 16 bits, o un OpenEXR de sus alturas en bloques (**Height map: Save…**), un
  bloque por muestra, sin escribirlo en el mapa.
- El nodo **Heightmap** del Generador de terreno también lee OpenEXR, con su valor
  más bajo como negro y el más alto como blanco; junto al archivo se muestran
  los dos valores, y un clic sobre ellos los convierte en **Bajo** y **Alto**.

![La página Desde un mapa de alturas de la pantalla de inicio con un PNG de 16 bits elegido](images/from-height-map.png)

## Lugares reales {#real-places}

Un mundo, o una parte de uno, a partir del relieve de un lugar real de la Tierra.

> 📷 **Captura:** Archivo ▸ Mundo nuevo desde un lugar real… con una cordillera encontrada por su nombre, el contorno naranja del mapa en el mapa pequeño, y la imagen del suelo que produce debajo.

- **Archivo ▸ Mundo nuevo desde un lugar real…** (también **Desde un lugar real** en la
  pantalla de inicio) crea con él un mundo nuevo; **Editar ▸ Relieve de un lugar real…**
  lo escribe en el mapa abierto, en la selección (según su peso, difuminándose
  a lo largo de un borde suavizado) o sobre todo el mapa. Ambos escriben las
  alturas, ponen el mar bajo el nivel del mar (y lo quitan de la tierra
  que queda por encima) y pintan el suelo con la pintura automática; en el mapa es
  un solo paso que se puede deshacer.
- **Terrenos.** Dentro del mapa, **Terrenos** en la sección **Mapa** dice
  qué pasa con la pintura. **Repintar** (por defecto) pinta la tierra nueva
  a partir del lugar real, como se hace con un mundo nuevo (arena solo junto al agua, roca
  en los acantilados, nieve por encima del límite de las nieves), y quita los biomas, las coberturas
  del suelo y las capas de objetos pintados ahí, para que los arenales y los
  biomas del mapa antiguo no queden al azar sobre el relieve nuevo. **Mantener** escribe solo
  las alturas y el agua, y los terrenos y todo lo pintado se quedan.
- **Bloques.** La paleta de bloques, como en el diálogo Mapa nuevo: Vanilla, tus
  propias paletas y las de los mods cuyos bloques se han leído (la de Conquest
  Reforged, por ejemplo). Un mundo nuevo se hace con ella. Dentro del mapa empieza siendo
  la paleta del mapa; elegir otra cambia la paleta del mapa junto con el
  relieve, y sus terrenos pasan a hacerse con los bloques de esa paleta en todo el mapa, en
  el mismo paso que se puede deshacer.
- **Tamaño del mapa.** Sobre todo el mapa (sin selección), la sección **Mapa** del diálogo
  dice claramente que la tierra del mapa se sustituye, y su **Tamaño**
  puede mantenerse o cambiarse: **Cambiarlo** toma un nuevo ancho y una nueva profundidad en
  bloques, redondeados a teselas enteras de 128 una vez escritos, hasta 32.768 de lado (la
  cadena entre ellos los mantiene iguales hasta que se hace clic en ella, como en todo
  tamaño de mapa: Mapa nuevo, un mundo nuevo desde un lugar real). El
  mapa se recorta o se amplía en torno a su centro, y las alturas del lugar lo llenan
  entero, suelo nuevo incluido. Los demás niveles y el suelo esculpido
  (y, con **Mantener**, los biomas, coberturas y objetos pintados) se quedan donde
  el nuevo tamaño cubre el mapa, y desaparecen fuera de él. Una nota da el tamaño, dónde empieza y
  aproximadamente cuánta memoria ocupa, y avisa de un mapa que será lento
  (más de 16.384 bloques de lado) o que puede no caber en la memoria del
  ordenador. Tamaño y relieve son un solo paso: deshacer devuelve el mapa a como estaba,
  tamaño incluido. (En el Generador de terreno, **Terrain size** del grafo
  en Propiedades del nodo fija cuánto del mundo cubre el terreno).
- **Fuente.** **Terrain Tiles** son las alturas de toda la Tierra, separadas unos
  30 m (más finas donde hay mejores datos), fondos oceánicos incluidos,
  descargadas según se necesitan. **Un archivo** lee uno que hayas descargado: un GeoTIFF
  (de 16 o 32 bits, con el tamaño de píxel leído de sus etiquetas), un PNG de 16 bits o
  un `.r16` / `.r32` en bruto, para el que indicas cuántos metros cubre un píxel
  y qué alturas representan el negro y el blanco. Un archivo se centra en el mapa.
- **Lugar.** Escribe el nombre de un lugar y pulsa Enter para buscarlo (con
  Nominatim de OpenStreetMap; solo cuando buscas), o escribe su latitud
  y longitud (`45.83, 6.86`, `33.9S 18.4E`), o sus límites norte, sur,
  oeste y este. El mapa pequeño de al lado muestra el relieve de la Tierra,
  con el área que cubre el mapa perfilada en naranja: arrástrala para moverla, usa la rueda para
  hacer zoom.
- **Escala.** **Bloques por metro** es la escala horizontal: 1 hace que un bloque
  sea un metro, 0.1 diez metros. Un mundo nuevo tiene el **Ancho** y la **Profundidad**
  que le des, hasta 32.768 bloques de lado, y el área los sigue (redondeada hacia arriba
  a teselas enteras de 128 bloques, cada una leída de los datos); en un mapa, el
  área es la del mapa (o la de la selección) y la escala fija cuánto de la
  Tierra cubre. Un mundo de 16.384 bloques de lado tarda alrededor de medio
  minuto y 650 MB de memoria en hacerse, uno de 32.768 unos dos minutos
  y 600 MB; a partir de unos 30 km los datos se leen un poco más bastos (como mucho
  1.024 teselas), y sus píxeles son entonces más grandes que un bloque.
- **Datos limpios.** Las alturas que ningún lugar de la Tierra tiene (los huecos de los datos)
  y los picos y hoyos aislados de un píxel de ancho se descartan, rellenados a partir de las
  alturas de alrededor, con las que se unen sin escalón; una cresta o una cárcava igual de
  estrecha se queda. Una tesela que el servidor no envía se vuelve a pedir, y luego
  se hace a partir de la tesela de un zoom más basto que la cubre, curvada en sus bordes para unirse
  a sus vecinas; la barra de estado y el registro dicen cuántas teselas no se pudieron
  obtener.
- **Costas.** Los datos cerca del mar vienen de fuentes de todas las
  resoluciones, y oscilan a uno y otro lado de 0 m a lo largo de una costa: la línea de costa
  sigue una línea suave a través de ellos, no los cuadrados de los datos, así que las costas bajas
  y las lagunas no tienen charcas cuadradas. Donde la parte fina de los datos está en
  rectángulos sobre un relleno basto (como a lo largo de las costas de Suecia), el relleno
  cerca de ellos toma su costa, y las juntas a lo largo de los rectángulos se
  suavizan hasta desaparecer. El fondo marino se hace más hondo desde la orilla hasta donde dice la
  batimetría, suavizado sobre sus propias celdas para que no se vea ningún rectángulo de sus
  fuentes (unos 30 m de profundidad como mucho donde nada dice lo contrario, lejos de donde
  algo lo dice). Un lago que los datos dan plano por encima del nivel del mar es
  agua a su propio nivel, con su fondo haciéndose más hondo desde sus orillas.
- **Pintura y biomas.** El suelo se pinta a partir del lugar real: arena
  solo junto al agua (una playa de unos 30 m, no más de 12 bloques),
  roca en las pendientes empinadas, nieve por encima del límite de las nieves de la latitud (unos
  3.000 m en los Alpes, 5.000 m en los trópicos), no según las alturas en
  bloques que mueven la escala y la exageración. Los biomas lo siguen: el
  mar es océano (océano profundo donde es hondo), cálido en los trópicos y frío hacia
  los polos; los lagos y los ríos son río; la arena junto al agua, playa.
- **Alturas.** Con una **Exageración** de 1 el relieve mantiene la misma escala
  en vertical que en horizontal. **Nivel del mar** es el del mapa, y **Altura real allí**
  la altura real que queda a ese nivel (0, la del mar; para un lugar de interior, el
  fondo de su valle, con la tierra por debajo entonces inundada). El suelo se mantiene entre
  **Lo más bajo** y **Lo más alto** (de −64 a 320 en Minecraft, los de un mundo más alto, o
  los propios del mapa); **Comprimir en el rango** mete en él lo que se saldría,
  por encima y por debajo del mar por separado, para que la cumbre quede arriba del todo
  y el mar donde está, en lugar de cortarlo.
- **Suavizar la costa.** Los datos de elevación vienen en cuadrados (separados unos 30 m,
  más finos en algunos sitios), y leídos tal cual sus costas serían escalones de otros tantos
  bloques. Las alturas se leen entre las muestras con una curva
  suave, y cerca del nivel del mar la línea de costa se redondea en hasta
  30 m: **Suavizar la costa** fija cuánto, del 0 % (los datos tal cual,
  con escalones y todo) al 100 %; el valor por defecto, 50 %, quita los escalones y
  conserva las calas estrechas. Las orillas de los lagos y la arena junto al
  agua siguen la misma curva.
- **Vista previa.** La imagen bajo el mapa pequeño muestra el suelo que produce,
  y la línea bajo las alturas, las alturas reales que lee y las
  alturas en bloques en que se convierten.
- **Descargas.** Las teselas vienen de los datos abiertos de Amazon, unas pocas cada vez, en
  segundo plano con su progreso y un Cancelar, y se guardan en el disco
  (`~/Library/Caches/Massif`, `%LOCALAPPDATA%\Massif\cache`,
  `~/.cache/massif`; hasta 2 GB, descartando primero las más antiguas): un lugar visto
  una vez funciona sin conexión. Massif no envía nada sobre ti, solo su nombre y su
  versión. Sin conexión, un lugar no visto antes no puede obtenerse, y Massif lo
  dice en lugar de escribir un agujero.
- **Créditos.** Elevation: Terrain Tiles by Mapzen (Tilezen), on AWS Open
  Data. ArcticDEM terrain data DEM(s) were created from DigitalGlobe, Inc.,
  imagery and funded under National Science Foundation awards 1043681,
  1559691, and 1542736; Australia terrain data © Commonwealth of Australia
  (Geoscience Australia) 2017; Austria terrain data © offene Daten
  Österreichs – Digitales Geländemodell (DGM) Österreich; Canada terrain
  data contains information licensed under the Open Government Licence –
  Canada; Europe terrain data produced using Copernicus data and
  information funded by the European Union - EU-DEM layers; Global ETOPO1
  terrain data U.S. National Oceanic and Atmospheric Administration;
  Mexico terrain data source: INEGI, Continental relief, 2016; New Zealand
  terrain data Copyright 2011 Crown copyright (c) Land Information New
  Zealand and the New Zealand Government (All rights reserved); Norway
  terrain data © Kartverket; United Kingdom terrain data © Environment
  Agency copyright and/or database right 2015. All rights reserved; United
  States 3DEP (formerly NED) and global GMTED2010 and SRTM terrain data
  courtesy of the U.S. Geological Survey. Place search: Nominatim, ©
  OpenStreetMap contributors (ODbL). Cuando compartas un mapa hecho a partir de ellos,
  dales también el crédito.

## Importar máscara {#import-mask}

**Editar ▸ Importar máscara…** pinta una imagen sobre el mapa, como lo hace Import mask de
WorldPainter: un plano dibujado en un editor de imágenes, una máscara de bosque de
otra herramienta, un mapa de biomas, un mapa de alturas de una parte del mapa. Massif lee
PNG (8 o 16 bits, gris, color o paleta, con o sin alfa), TIFF
(enteros o flotantes de 8, 16 o 32 bits, en franjas o en teselas), BMP (de 1 a 32
bits), JPEG y OpenEXR (como grises, con sus flotantes tal cual; el negro y el blanco
de una altura empiezan entonces en sus valores más bajo y más alto). La imagen se lee
una vez en segundo plano, para el rango de sus valores y una miniatura de ella,
y luego se abre el diálogo.

![Editar ▸ Importar máscara… con dos imágenes: lo que pinta la primera, sus niveles y su umbral](images/import-mask.png)

**Lo que pinta**:

- **Anotaciones**: una imagen en color da a cada píxel el más cercano de los 15
  colores de las anotaciones (**La más cercana de las 15**), o **Un color**
  allí donde la imagen está encendida; una imagen en gris pinta el color elegido.
- **Capa**: cualquier cobertura del suelo, capa de árboles (como árboles o bajo los árboles),
  capa de bolsas, o un tamaño de árbol.
- **Terreno**, **Bioma**: el elegido.
- **Agua**: agua hasta la superficie fijada (el nivel del mar para empezar).
- **Altura**: el suelo, como mapa de alturas: el negro da la **Altura del
  negro** (el desplazamiento), el blanco la **Altura del blanco**, los grises las
  intermedias (la escala es la diferencia). Trabaja sobre el mapa tal como está,
  mientras que un mundo nuevo desde un mapa de alturas crea uno nuevo.

**Dónde cae**: **En el origen del mundo** pone su esquina superior izquierda en
x 0, z 0, un bloque por píxel; **Ajustada al mapa** la hace tan grande como el mapa
permite, en su centro (una imagen del tamaño del mapa cae sobre él, bloque
a bloque). **Escala** y **Desplazamiento** la mueven a partir de ahí: la escala en torno al
centro de la imagen, desde un octavo de la escala que se ajusta al mapa hasta cuatro veces
esa (100 % es un bloque por píxel), los desplazamientos un bloque por paso desde donde la
imagen apenas toca el borde oeste o norte del mapa hasta donde toca su
borde este o sur; cualquier valor que se escriba se conserva exactamente. Debajo de ellos, el mapa
en pequeño, con la imagen encima donde cae, coloreada como pintará: arrastra
la imagen ahí para moverla, o usa las flechas, un bloque por pulsación (con
Shift, 16).
Más grande que un bloque por píxel, los grises entre píxeles se mezclan; más pequeña,
cada bloque toma la media de sus píxeles (colores: el del medio).

**Cómo se leen sus valores**: **Encendido desde un umbral** pinta donde el gris
está en el umbral o por encima; **Fuerza, dispersa** pinta esa proporción de
las columnas (un gris del 30 % cerca del 30 % de ellas), como un aerosol, siempre las mismas
columnas. El **Rango** va del negro al blanco, o del valor más bajo de la
imagen a su valor más alto (las imágenes de coma flotante empiezan ahí).
**Invertir** la invierte; **El negro deja el mapa como está** ignora los píxeles
negros (y los casi negros de un JPEG), para que solo cuente lo dibujado.
Los píxeles transparentes siempre dejan el mapa como está.

**Con lo que hay**: **Sustituir** deja que solo la imagen decida dónde
está, borrando la capa donde está apagada (un terreno se queda, una columna
siempre tiene uno); **Añadir** y **Máx** pintan donde está encendida y conservan lo que estaba
pintado (para una capa, que está en una columna o no, ambos son lo mismo);
**Mín** conserva la capa solo donde estaba pintada y la imagen está encendida. Para
la altura, suman al suelo, lo suben hasta la imagen o lo bajan hasta
la imagen. Solo se pintan las teselas que tiene el mapa, dentro de la selección
cuando la hay; una capa **bloqueada** conserva sus columnas.

**Varias imágenes** entran a la vez: elígelas juntas, o usa **Añadir imágenes…** en
el diálogo. Cada una tiene su pestaña, con lo que pinta y cómo; todas caen en
el mismo lugar, y **Importar** las mete todas como un solo paso que se puede deshacer,
primero los mapas de alturas para que las máscaras posteriores lean el suelo nuevo. La ✕
junto a las pestañas omite una.

**Fundir los bordes de las alturas en** (se muestra una vez que una imagen pinta la altura)
funde un mapa de alturas de una parte del mapa con el terreno de alrededor: a lo largo de esos
bloques hacia dentro desde los bordes de la imagen, el suelo pasa suavemente de su propia
altura a la de la imagen, para que no haya un acantilado en la junta (16 bloques
para empezar; 0 para nada).

**Importar** se ejecuta en segundo plano, con su progreso y un **Cancelar**, y
es un solo paso que se puede deshacer. La imagen se procesa por flujo: una banda de 128 filas del
mapa cada vez, decodificando mientras tanto las filas siguientes, nunca la imagen entera en
memoria (salvo JPEG y BMP comprimido, decodificados enteros a 8 bits). En un
M4, un PNG en escala de grises de 16.384 × 16.384 sobre un mapa del mismo tamaño se lee en
1,7 s y se pinta en 2,2 a 2,6 s, todo el proceso por debajo de 0,5 GB.

**Conservar la imagen como imagen de referencia** (activado para empezar) deja la imagen
en el mapa 2D como [imagen de referencia](#reference-images), exactamente donde
cae (su centro, su escala), con la opacidad fijada, para que veas la
fuente bajo lo que ha pintado. Se guarda con el mapa y nunca se exporta;
el botón Imágenes de referencia del mapa la muestra, la atenúa, la mueve o la quita como
cualquier otra. Con varias imágenes, se queda la que se muestra cuando se pulsa **Importar**.

### La ventana de la máscara {#the-mask-window}

Donde la ventana tiene sitio (1100 × 640 puntos o más), Importar máscara se abre como
la **ventana de la máscara**: el mapa en grande a la izquierda, los ajustes a la derecha,
**Importar** y **Cancelar** debajo de ellos. **Reducir** vuelve al diálogo,
y **Ventana de la máscara** en el diálogo regresa a ella.

Sobre el mapa, lo que muestra:

- **Sobre el mapa**: la imagen en el color que pinta, sobre el mapa.
- **Máscara**: la imagen sola, en gris tal como se leen sus valores (niveles,
  tonos medios, desenfoque y umbral aplicados), con el mapa atenuado debajo.
- **Antes**: lo que el mapa tiene ahora de lo que pinta la imagen: sus terrenos,
  sus biomas, la capa, su agua o sus alturas.
- **Después**: lo mismo, tal como lo deja la importación.
- **Antes | Después**: antes a la izquierda de una línea, después a su derecha;
  arrastra la línea.
- **Cambios**: el después, con las columnas que cambian iluminadas y el resto atenuado.

**Superponer** fija con qué fuerza la imagen, o lo que pinta, se superpone al
mapa, del 0 % (el mapa solo) al 100 %. El botón izquierdo arrastra la imagen, la
rueda (o un pellizco) hace zoom en torno al puntero, el botón derecho o el central desplaza la vista,
**Ajustar** vuelve a mostrar el mapa y la imagen enteros; las flechas mueven la
imagen un bloque, 16 con Shift. Bajo el lienzo, la ventana dice aproximadamente cuántas
columnas cambia la importación, y qué proporción del mapa.

**Lo que pinta cada valor** es la leyenda: a partir de qué gris se pinta el
objetivo y qué pasa por debajo (se borra o se deja como está, según dice **Con
lo que hay**), con qué densidad crece una capa dispersa, las alturas que representan el negro
y el blanco o, para una imagen en color, cada color de anotación que
contiene y cuánto de él.

**Niveles** muestra el histograma de la imagen, sus grises del negro al blanco, con
la curva por la que pasan sus valores: **Punto negro** y **Punto blanco** (que también
se arrastran sobre el histograma) estiran los grises entre ellos sobre todo el
rango, **Tonos medios** los aclara (por encima de 1) o los oscurece, y **Desenfocar**
suaviza la imagen a lo largo de esos bloques antes de que un umbral la corte, para
bordes suaves, o suaviza un mapa de alturas. **Restablecer los niveles** los devuelve a su estado inicial.
Se aplican a la propia importación, tal como la muestran las vistas.

Las vistas se calculan a partir del mapa leído una vez junto con la imagen (una columna
cada pocos bloques, 512 de ancho como mucho) y la miniatura de la imagen, sea cual sea
su tamaño: mover, escalar o cambiar un ajuste las redibuja al instante.
La importación en sí lee cada píxel y pinta cada columna.

### Una región, ida y vuelta {#a-region-out-and-back}

**Archivo ▸ Exportar región…** escribe una parte del mapa como imágenes de 1
píxel por bloque, para trabajarla en otra herramienta (World Machine, Gaea,
un editor de imágenes) y traerla de vuelta: la **selección** (su rectángulo
envolvente), **todo el mapa** o **estos bloques** (una esquina superior
izquierda y un tamaño). En una carpeta propia, con el nombre del mapa y de la
esquina de la región, van `height.png` (16 bits: negro el fondo del mundo,
blanco su techo), una imagen por cada terreno y capa que haya allí (`terrain Grass.png`,
`cover Tall grass.png`, `trees
Big oaks.png`, `under the trees …`, `pockets …`, `tree size medium.png`:
blanco donde está, negro en el resto) y, si lo pides, una por cada bioma, el
agua y las anotaciones (en sus colores, cuando las hay). Junto a ellas,
`region.txt` indica dónde está la región y qué alturas representan el negro
y el blanco:

```text
x = -512
z = -512
width = 1024
depth = 1024
black = -64
white = 320
```

**Editar ▸ Importar máscara…**, con estas imágenes (todas a la vez, o las que
han vuelto de la otra herramienta), lee el `region.txt` que tienen al lado y
las devuelve a su sitio (**Donde dice region.txt**; una imagen que entretanto
se ha agrandado o reducido se escala para ajustarse a la región), cada una
pintando lo que dice su nombre, con las alturas entre el negro y el blanco
del archivo. Solo se entiende un nombre que la otra herramienta haya
conservado; para cualquier otra imagen hay que elegir un destino, como
siempre. Las filas se escriben a medida que se leen, una fila de teselas
cada vez: una región de 16.384 × 16.384 bloques, su mapa de alturas y un
terreno, se escribe en unos 2 s en un M4.

Con **Revisarla cuando vuelva** activado (lo está salvo que lo desactives),
Exportar región también guarda una versión del mapa y escribe `zone.json`
junto a las imágenes. Al traerlas de vuelta, las imágenes se pintan sobre esa
versión y lo que cambian se muestra en el mapa para aceptarlo o rechazarlo,
como una contribución: consulta
[Una zona a través de otra herramienta](versioning.md#a-zone-through-another-tool).

**Mapa de Massif** (en lugar de Imágenes) escribe la región como un `.massif` propio, con
un borde de teselas enteras alrededor, para que alguien la trabaje en Massif;
Archivo ▸ Fusionar mapa Massif… trae de vuelta su trabajo: consulta
[Una región del mapa para otra persona](versioning.md#a-region-of-the-map-for-someone-else).

### Una parte del mapa como schematic {#a-part-of-the-map-as-a-schematic}

**Archivo ▸ Exportar la selección como schematic…** (o **Exportar como schematic…**
bajo la selección, en los ajustes de una herramienta de selección) escribe
las columnas seleccionadas como un schematic, para pegar una montaña, una
aldea o un bosque con WorldEdit o para construirlo a partir de él con
Litematica. Contiene los bloques que la exportación a Minecraft escribe ahí,
construidos de la misma manera: el suelo y sus estratos, el agua tal como la
asienta la exportación, las cuevas, las plantas de las coberturas, los
árboles y demás objetos, las estructuras con sus cofres y carteles.

- **Formato**: **WorldEdit .schem** (Sponge schematic versión 3: WorldEdit
  7.3 y posteriores, FAWE, Axiom), **WorldEdit 7.2 .schem** (versión 2,
  biomas por columna) o **Litematica** (`.litematic`, sin biomas).
- **Hasta**: un número de bloques **bajo el suelo más bajo** de la
  selección (8 al principio), o **el fondo del mundo**. La caja sube hasta
  el bloque más alto de la selección.
- **Árboles y objetos**, **Estructuras**, **Biomas**: se omiten cuando están
  desactivados.
- **Conservar el aire**: al pegarlo, el aire despeja lo que haya ahí (el
  `//paste -a` de WorldEdit lo omite). Desactivado, los bloques vacíos son
  vacíos de estructura, que Litematica y Massif dejan como están; WorldEdit
  los coloca como bloques, así que conserva el aire para él.
- **Origen**: el centro del pie de la caja, o su esquina: desde dónde se
  extiende la caja respecto al bloque sobre el que está el jugador al pegarla.

Los bloques se construyen en segundo plano al abrirse el diálogo, y de nuevo
cuando cambia un ajuste del que dependen (**Detener** lo detiene), y el
archivo se hace a partir de ellos, de modo que antes de guardar nada el
diálogo muestra el tamaño y las alturas de la caja, cuántos bloques contiene,
el tamaño del archivo, los **materiales** (cada bloque por su nombre, de más a
menos, con su icono) y los **árboles y objetos** de cada capa de objetos.
**Copiar como texto** copia el tamaño y los materiales, una línea cada uno.
Una caja puede contener 64 millones de bloques; por encima de 16 millones se
indica que es grande, ya que WorldEdit y Litematica tardan en pegarla y la
propia importación de objetos de Massif la rechaza. Una selección de
256 × 256 columnas de colinas con árboles se construye y se escribe en
alrededor de 1 s.

En la lista de objetos de una capa de objetos, **Export as .schem…** escribe
los objetos elegidos como schematics Sponge, con su ancla como origen: uno en
un archivo, varios en una carpeta, un archivo cada uno. **Hacer crecer
árboles…** escribe sus árboles de la misma manera.

## Mundos nuevos y exportación {#new-worlds-and-export}

Un mapa se crea en la pantalla de inicio y la exportación lo escribe como un mundo de Minecraft. Esta página recoge los ajustes de un mapa nuevo, cada opción del diálogo de exportación, las versiones del juego que escribe y las reglas del mundo.

### Un mapa nuevo {#a-new-map}

Un mapa nuevo (la pantalla de inicio) recibe un nombre, un tamaño (ancho ×
fondo, en múltiplos de 128 bloques, hasta 65.536: escribe cualquier número y,
en cuanto pulses Intro o salgas del campo, se convierte en el múltiplo más
cercano, con una nota debajo que lo indica — 5000 pasa a 4.992), su
**altura** — la de Minecraft (−64 a 320) o más alta, hasta 512, 1024 o 2032
(lo máximo que permite Minecraft), y tan profunda como −2032 —, su terreno —
una topografía (llana, llanuras, colinas, montañas, islas) con su altura de
relieve (hasta quince veces la de la forma del terreno en un mundo alto; las
cumbres se acercan al techo del mundo en lugar de quedar cortadas en plano),
tamaño de los rasgos y nivel del suelo, o una plantilla del generador de
terreno (cordillera alpina, continentes, archipiélago…), cuyo mapa se abre
entonces en el lado Terreno con sus nodos —, el nivel del agua, lava en lugar
de agua (opaca y luminosa, con sus orillas de basalto y piedra negra
chamuscados, nunca arena), playas (arena junto al agua, hasta seis bloques de
ella: el terreno bajo más hacia el interior sigue siendo hierba), terrenos
automáticos (hierba, arena, roca y nieve según la altura y la pendiente) o uno
solo, y una semilla; una vista previa de todo el mapa se actualiza a medida
que los cambias. Un mapa creado a partir de un mapa de alturas también recibe
una altura.

### El diálogo de exportación {#the-export-dialog}

**Archivo ▸ Exportar a Minecraft…** (⌘E) abre el diálogo de exportación. Sus tres pestañas, a lo largo de su lado derecho, configuran la misma exportación; cambia entre ellas antes de elegir **Exportar**.

#### General {#general}

- **Dónde guardarlo**: la **Carpeta saves** (tus partidas guardadas de Minecraft, que encuentra por sí solo; **Elegir la carpeta** para otra) y el **Nombre** del mundo en Minecraft.
- **Minecraft**: la versión para la que escribir, de la 1.7.10 a la 26.3 y cualquier juego más reciente instalado (los instalados aparecen marcados). Una línea indica lo que contienen los chunks de esa versión (Y −64 a 320 en los chunks actuales, 0 a 255 antes de la 1.18). Con mods en el mapa, una nota avisa cuando la versión no les conviene, con un botón para exportar para la suya.
- **Partida**: **Permitir trucos**, **Estructuras más allá del mapa** (Minecraft genera aldeas, fortalezas y similares en el terreno que crea alrededor del mapa) y **Solo la selección** cuando la hay (solo se escriben las teselas de 128 × 128 bloques que toca).
- **Borde del mundo**: su **Centro** y su **Tamaño**, y **Ajustar al mapa** para centrarlo en el mapa, justo lo bastante grande.
- **Paquetes de datos**: zips o carpetas que se copian en el mundo y se activan (**Añadir paquetes de datos**, **Añadir una carpeta de paquete de datos**, **Quitar**).

[![Pestaña General con la carpeta saves, el nombre del mundo, la versión de Minecraft, el borde del mundo y los paquetes de datos.](assets/workspaces/export-general.webp)](assets/workspaces/export-general.webp)

#### Mundo {#world}

- **Alrededor del mapa**: lo que encuentra un jugador más allá de los bordes: **Terreno vanilla de la semilla del mundo**, o **Nada: el mapa flota en el vacío**.
- **Minerales**: **Colocar minerales** en la roca como los coloca Minecraft (Minecraft no añade ninguno a los chunks terminados del mapa); dónde, cuántos y de qué tamaño se configura en **Editar ▸ Minerales…** (consulta [Minerales](#ores)).
- **Punto de aparición**: dónde aparecen los jugadores la primera vez, para esta exportación.

[![Pestaña Mundo con el terreno de la semilla elegido, la colocación de minerales activada y las coordenadas de aparición del jugador.](assets/workspaces/export-world.webp)](assets/workspaces/export-world.webp)

#### Reglas {#rules}

**Modo de juego** (Supervivencia, Creativo, Aventura, Espectador), **Dificultad** (Pacífico, Fácil, Normal, Difícil), **Extremo**, y las **Reglas del mundo**: un preajuste o cada regla (consulta [Reglas del mundo](#world-rules)).

[![Pestaña Reglas con el modo Creativo, la dificultad Normal y el preajuste de reglas del mundo Vanilla.](assets/workspaces/export-rules.webp)](assets/workspaces/export-rules.webp)

#### Exportación de prueba {#test-export}

**Exportación de prueba…** escribe una parte del mapa en un mundo propio junto a la exportación ("*nombre* test"), para probarla rápidamente en el juego: **La selección**, **Alrededor de la vista** (384 × 384 bloques alrededor del centro de la vista del mapa), **Estos bloques** (una esquina, un ancho y un fondo escritos a mano) o **Regiones**: **Elegir en el mapa…** muestra sobre el mapa la cuadrícula y los nombres de los archivos de región; un clic toma una región de 512 × 512 bloques, un arrastre toma o deja varias, y **Hecho** vuelve al diálogo. **Ajustar a regiones** redondea las demás opciones a archivos de región enteros. El diálogo enumera los archivos de región que escribirá (`r.0.-1.mca`…), y **Exportar la prueba** los escribe.

![La Exportación de prueba del diálogo de exportación con Regiones elegido y los archivos de región enumerados](images/export-test-regions.png)

### Versiones del juego {#versions-of-the-game}

**Archivo ▸ Exportar** escribe el mundo en una carpeta saves de Minecraft
para la versión del juego que elijas — al principio, la más reciente
instalada en el ordenador — con sus trucos, estructuras más allá del mapa,
borde del mundo, punto de aparición, lo que rodea el mapa (terreno vanilla o
vacío), paquetes de datos (copiados y activados) y, en su pestaña **Reglas**,
su modo de juego, dificultad, modo extremo y reglas del mundo (consulta
[Reglas del mundo](#world-rules)). Las versiones anteriores a la 1.18 tienen
256 bloques de altura: el mapa se corta por debajo de 0 y por encima de 255,
y el diálogo lo indica. El agua se escribe de modo que el juego la deje tal
como está (consulta [El agua en el juego](#water-in-the-game)).
**Exportación de prueba…** pregunta qué parte del mapa probar: la selección
(dibuja antes un rectángulo, una elipse o un lazo con las herramientas de
selección), los 384 × 384 bloques alrededor del centro de la vista del mapa,
o bloques escritos a mano; las teselas de 128 bloques que toca se escriben en
un mundo propio junto a la exportación ("… test"), para comprobar el
resultado rápidamente en el juego. **Regiones** prueba archivos de región
enteros, como hace la exportación de prueba de WorldPainter: **Elegir en el
mapa…** deja paso al mapa, con la cuadrícula y los nombres de los archivos de
región encima; un clic toma una región de 512 × 512 bloques (otro la deja),
un arrastre sigue tomándolas o dejándolas, y **Hecho**, al pie de la ventana,
vuelve al diálogo (Esc cancela). Para las demás opciones, **Ajustar a
regiones** las redondea a los archivos de región enteros que tocan, tal como
los quiere la fusión de mapas región por región. En ambos casos el diálogo
enumera los archivos de región que escribirá (`r.0.-1.mca`…), y el mundo de
prueba contiene esos archivos y ningún otro.

Las versiones que se ofrecen van de la 1.7.10 a la 26.3, más cualquier juego
más reciente instalado en el ordenador. Desde la 1.18.2 (1.19, 1.20, 1.21
hasta la 1.21.11, 26.1, 26.2, 26.3), los chunks se escriben como los escribe
esa misma versión, con su propia versión de datos: el juego los abre tal
cual, sin convertirlos antes, así que la primera carga es más rápida y no se
pierde nada en una conversión. Un bloque o un bioma que la versión aún no
tiene se convierte en el más parecido que sí tiene — un tronco de cerezo o de
roble pálido en uno de abedul o de roble oscuro, una arboleda de cerezos en
una pradera, un jardín pálido en un bosque oscuro; un bloque sin nada
parecido se omite en árboles y plantas, y es piedra en el suelo — y un bloque
renombrado desde entonces toma el nombre de la versión (la hierba baja es
hierba antes de la 1.20.3, una cadena de hierro es una cadena antes de la
1.21.9). Los bloques de mods se escriben tal cual.

Los ajustes del mundo también son los propios de esa versión: `level.dat`
toma la forma que le da la versión (el punto de aparición y el borde como los
escribe la 1.21.9, el borde en un archivo propio desde la 1.21.11), y en la
26.1 y posteriores el mundo se organiza como lo organiza la 26.1 — las
regiones en `dimensions/minecraft/overworld/`, la generación del mundo, el
clima, la hora del día y el borde en archivos propios. El juego abre el mundo
tal cual, sin la pregunta de "hacer una copia de seguridad" y sin convertir
nada.

### Reglas del mundo {#world-rules}

La pestaña **Reglas** del diálogo de exportación define lo que ocurre por sí
solo en el mundo, escrito en él para que se abra tal como se configuró: nada
de escribir `/gamerule` después de cada exportación.

![Las Reglas del diálogo de exportación, con Creativo / Congelado elegido y las reglas en gris donde la versión no las tiene](images/export-rules.png)

- **Partida**: el modo de juego, la dificultad, el modo extremo.
- **Preajuste**: **Creativo / Congelado** (nada aparece, se propaga, crece ni
  se descompone: sin criaturas, patrullas, vendedor ambulante ni phantoms,
  ticks aleatorios a 0, fuego que no se propaga, criaturas que no rompen
  bloques, sin clima ni paso del día, mediodía para siempre — para recorrer un
  mapa tal como se construyó), **Supervivencia segura** (el fuego no se
  propaga y las criaturas no rompen bloques, el resto como lo tiene el juego)
  y **Vanilla** (las reglas del propio juego). En **Tuyos**, los preajustes
  que hayas guardado: cambia una regla y **Guardar como preajuste…** conserva
  las reglas con un nombre propio. **Ajustes ▸ Exportar** los enumera, para
  renombrarlos o quitarlos.
- **Criaturas**: aparición de criaturas, patrullas de saqueadores, el
  vendedor ambulante, phantoms, criaturas que cambian bloques (creepers,
  endermans…).
- **Bloques y jugadores**: propagación del fuego, **Ticks aleatorios** (los
  bloques que reciben un tick al azar en cada sección de chunk en cada tick
  del juego, 3 en el juego: los cultivos y la hierba crecen, las hojas se
  descomponen, el hielo se derrite; 0 lo detiene todo), conservar el
  inventario.
- **Hora y clima**: el paso del día y la noche, la hora del día con la que
  empieza el mundo (o en la que se queda: mañana, mediodía, atardecer, noche),
  el cambio de clima y el clima con el que empieza (o que mantiene:
  despejado, lluvia, tormenta).

Las reglas se escriben como las guarda cada versión: como `GameRules` en
`level.dat` hasta la 1.21.10 (`doMobSpawning`, `randomTickSpeed`…), con los
nombres nuevos desde la 1.21.11 (`minecraft:spawn_mobs`, `minecraft:random_tick_speed`,
la propagación del fuego como `minecraft:fire_spread_radius_around_player`…), y en
`data/minecraft/game_rules.dat` desde la 26.1. Una regla que una versión no
tiene (las patrullas y el vendedor ambulante antes de la 1.15.2, los phantoms
antes de la 1.15, el ciclo del clima antes de la 1.11) aparece en gris y se
omite en su mundo; solo se escriben las reglas que difieren de las del juego.
El mapa conserva las reglas, el modo de juego y la dificultad de su última
exportación, y el diálogo los vuelve a ofrecer.

## Minerales {#ores}

La exportación escribe los chunks del mapa terminados, así que Minecraft no
les añade ningún mineral: la exportación coloca los suyos, en la roca, como
los coloca el juego desde la 1.18. **Editar ▸ Minerales…** los configura —
para cada mineral, bandas de alturas donde empiezan sus vetas: pocas en los
extremos de una banda, la mayoría sobre su pico (un trapecio: un triángulo
cuando el pico es una sola altura, un reparto uniforme cuando es toda la
banda), tantas vetas por chunk, tantos bloques por veta.

![Editar ▸ Minerales…: el corte del mapa con las velas de cada banda, y el gráfico](images/ores-dialog.png)

- **Arriba**, cada mineral con lo que se espera que el mapa contenga de él
  (un clic lo elige; un embudo marca uno limitado a algunos biomas), y el
  mapa en pequeño: haz clic o arrastra sobre él para elegir la fila por la
  que se corta el mapa. El **+** del final vuelve a añadir un mineral quitado,
  o un mineral de cualquier bloque (ver más abajo).
- **El corte**: el mapa a lo largo de esa fila, su roca, su agua y su cielo,
  con los minerales exactamente donde los colocará la exportación, y encima
  una **vela** por cada banda — la mecha desde la altura más baja hasta la
  más alta, el cuerpo sobre el pico, su anchura el tamaño de una veta.
  Arrastra los extremos de la mecha o los bordes del cuerpo para mover esas
  alturas, el cuerpo para mover toda la banda, su lado para hacer las vetas
  más grandes o más pequeñas; la rueda sobre un cuerpo ajusta las vetas por
  chunk. Arrastrar en otro sitio recorre el corte.
- **El gráfico**: el mineral que se espera a cada altura del mapa, mineral a
  mineral, en **Bloques**, en escala **Log**, o como **Proporción** del suelo
  sólido a esa altura (la roca del mapa leída en una de cada dieciséis
  columnas); al señalarlo, la cantidad de cada mineral a esa altura.
- **Abajo**, los detalles del mineral elegido, con su color a lo largo de su
  lado: los biomas a los que se limita (ver más abajo), sus bandas en números
  (desde, máximo desde … hasta, hasta, vetas por chunk, bloques por veta),
  **Añadir una banda**, **Colocado** para omitir ese mineral, y **Quitar**. La
  banda elegida aparece rodeada con el color de acento, igual que su vela en
  el corte; la banda sobre cuya vela está el puntero se ilumina, y señalar la
  fila de una banda ilumina su vela.

**Supr** (Retroceso en un teclado de Mac) quita el mineral elegido, como hace
**Quitar**, y se elige el siguiente; **⌘Z** (Ctrl+Z) devuelve lo que se quitó
— un mineral o una banda — a su sitio, se haya cambiado lo que se haya
cambiado desde entonces. Mientras se escribe un número, las teclas editan el
número. El **+** vuelve a añadir un mineral tal como estaba al quitarlo, o
como lo tiene el preajuste para las alturas del mapa.

**Minerales de cualquier bloque.** **+ ▸ Mena de cualquier bloque…** añade un
mineral de un bloque que tú elijas — de un mod (`create:zinc_ore`, una mena de
estaño o de plata) o del juego (un bloque del panel Bloques, o uno del mapa) —,
colocado como los del juego: en vetas, en sus propias bandas, biomas y
tamaños, ocupando solo el lugar de la roca. La búsqueda recorre los bloques
del juego y de los mods y packs que ha leído **Juego y mods…** (las menas
primero; sin escribir nada, solo las menas); **En pizarra profunda y toba** es
el bloque que coloca ahí, encontrado como el juego nombra los suyos
(`deepslate_zinc_ore` para `zinc_ore`), o **El mismo bloque**. Empieza como
una banda alrededor de y 16, seis vetas por chunk de ocho bloques, para
ajustarla como cualquier otra. Se guarda con el mapa, se cuenta en las
cantidades, el corte y la comprobación de supervivencia (una fila propia bajo
los minerales del juego), y se escribe con el id de su bloque: el juego debe
tener el mod para que aparezca. Sin ninguno, un mapa y su exportación son los
mismos que antes.

**Biomas.** Un mineral puede colocarse **Solo en** algunos biomas, o en todos
los biomas **Excepto en** algunos, igual que un pincel se limita a lo que hay
en el mapa: marca la casilla y **Añadir** abre los biomas (con una búsqueda)
para marcarlos y desmarcarlos, cada uno marcado se muestra como una etiqueta
que un clic quita. Solo en sin ningún bioma marcado no coloca el mineral en
ninguna parte. El bioma es el que la exportación escribe en el bloque — el de
su celda de 4 × 4 × 4 (antes de la 1.15, el de su columna). Las vetas se
trazan como antes, solo que sus bloques no se colocan fuera de esos biomas,
así que los demás minerales siguen donde estaban (y ocupan la roca que
sobra); el corte lo muestra, y las cantidades y el gráfico cuentan solo la
roca de esos biomas. Sin elección, una exportación es la misma que antes.

**Minecraft 1.18+** (el valor predeterminado de todo mapa, nuevo o abierto)
sigue las vetas y alturas del propio juego, con los números ajustados para que
la proporción de cada mineral en la roca a cada altura se acerque a la de los
mundos que crea el juego — el carbón en toda la altura, la mayor parte arriba;
el hierro a 16 y en las montañas; el cobre alrededor de 48; el oro, la
redstone, el lapislázuli y los diamantes en lo profundo, los diamantes sobre
todo en pizarra profunda; las esmeraldas en lo alto de las montañas y nada
más. **Antes de la 1.18** los coloca como lo hacían las versiones antiguas, de
0 a 128. Son aproximaciones del juego, no su generador exacto. **Riqueza**
multiplica las vetas de cada banda; **Colocar minerales** los desactiva todos.
**Grandes vetas** añade las grandes vetas de mineral del juego desde la 1.18:
cintas de mena de cobre en granito entre y 0 y 50, de mena de hierro en toba
entre y −60 y −8, con un bloque de metal en bruto de vez en cuando; los mapas
nuevos las tienen, y los mapas creados antes conservan sus minerales como
estaban hasta que se active.

Los minerales solo ocupan el lugar de roca natural — piedra, granito, diorita
y andesita; la pizarra profunda y la toba reciben las menas de pizarra
profunda — y nunca el de un bloque al aire libre (uno sin suelo sólido justo
encima): ninguno en la superficie, aunque los acantilados y las cuevas
muestran algunos, como en el juego. Una veta empieza en un chunk y puede
llegar al siguiente; la primera veta que alcanza un bloque se lo queda. Las
vetas salen de la semilla, el chunk y la banda: la exportación, el corte y la
comprobación de supervivencia coinciden bloque a bloque. Las versiones
anteriores a la 1.17 reciben menas normales en lugar de las de pizarra
profunda (y hierro en lugar de cobre). Los ajustes se guardan con el mapa; la
pestaña Mundo de la exportación puede omitir los minerales en una
exportación, y también `massif-cli export --no-ores`.

## Comprobación de supervivencia {#survival-check}

**Editar ▸ Analizar el mapa…** comprueba todo el mapa para una partida de
supervivencia. Cada bloque se cuenta tal como lo escribe la exportación — las
capas del terreno de cada columna, la piedra y la pizarra profunda bajo ellas,
el suelo de piedra base, el agua, el agua y la lava de las cuevas (la lava de
una capa Cuevas cuenta como lava para un portal al Nether), las plantas de las
coberturas, los bloques de los objetos — y se mide el terreno: la altura a la
que están los jugadores, el escalón de cada columna a sus vecinas, el agua que
tiene encima, su bioma, el terreno alrededor del punto de aparición. En un
mapa de WorldPainter de 5.888 bloques de lado (4.300 millones de bloques)
tarda unos segundos, en segundo plano. Los minerales se cuentan donde los
coloca la exportación, bloque a bloque.

![Editar ▸ Analizar el mapa…: los hallazgos de la comprobación de supervivencia](images/survival-check.png)

Lo que encuentra viene en tres tonos, tal como lo leería un jugador de
supervivencia:

- **Rojo, rompe la supervivencia**: riquezas tiradas por ahí (bloques de
  diamante, esmeralda o netherita, menas en la superficie, o un mineral mucho
  más común de lo que Minecraft lo hace bajo tierra), piedra base por encima
  de las cinco capas del fondo o en la superficie, bloques que ningún jugador
  puede romper (barreras, bloques de comandos), agujeros al vacío, nada de
  madera, nada de piedra para herramientas, un punto de aparición en lava o
  sobre el vacío.
- **Ámbar, falta**: minerales — la exportación escribe los chunks del mapa
  terminados, así que Minecraft no les añade ningún mineral, árbol, aldea ni
  fortaleza; los minerales son los que coloca la exportación (consulta
  [Minerales](#ores)), y la tarjeta lleva allí —, lava para un portal al
  Nether, agua, hierba (los animales solo aparecen sobre ella), árboles cerca
  del punto de aparición, hojas para volver a obtener madera, un punto de
  aparición en el agua o fuera del mapa, cumbres cortadas en plano por el
  techo del mundo, muchas caídas de 23 bloques o más (una caída que mata con
  la salud completa).
- **Lo que se sostiene**: los árboles, los minerales que extraer, el agua, la
  hierba, el suelo, el punto de aparición y sus alrededores.

Encima de ellos, el camino de una partida: madera, piedra, hierro, diamantes,
el Nether (diez de obsidiana, creada a partir de lava con un cubo de agua o
extraída con un pico de diamante). Debajo, **Cómo arreglarlo** reúne qué
hacer con cada uno. **Relieve** dibuja las alturas a las que están los
jugadores en tierra firme, con el mar marcado (las columnas bajo el agua se
omiten, y su proporción se indica bajo el gráfico, para que el mar no aplane
el terreno), y los escalones entre columnas: ninguno, un bloque (se camina),
dos o tres (se trepa), de 4 a 22 (una caída que hace daño), 23 y más (una
caída que mata); el agua y la forma del terreno (salientes, aire bajo la
superficie, columnas en el techo del mundo o abiertas al vacío). **Bloques**
enumera los minerales (bloques, bloques de almacenamiento, al aire libre, por
chunk), los bloques de la superficie y del subsuelo, las plantas y los
objetos; **Biomas**, los biomas tal como los da la exportación. La tarjeta de
al lado lo resume: minerales, árboles, agua, lava, hierba, aparición; los
chunks del mapa, sus alturas y su proporción transitable; su superficie.

**Ver en el mapa** desliza el mapa hasta el lugar de un hallazgo (el más
cercano al punto de aparición) y lo señala. **Copiar informe** copia toda la
comprobación como Markdown, para pegarla donde se hable del mapa; el menú
**…** la guarda en un archivo. Cerrada y vuelta a abrir sobre el mismo mapa,
la comprobación reaparece al instante. Desde la línea de comandos,
`massif-cli analyse <map.massif>` imprime el mismo informe.

## Render {#render}

[![Render anotado de una aldea con los controles de la cámara, los ajustes de sol y cielo, y una línea de tiempo de animación.](assets/workspaces/render.webp)](assets/workspaces/render.webp)

Encuadra la aldea con la cámara, ajusta la luz en Sol y cielo y luego usa la línea de tiempo para preparar un movimiento de cámara. [Ver a tamaño completo](assets/workspaces/render.webp).

El lado **Renderizar** (Beta, arriba a la izquierda, después de Terreno y
Mundo) dibuja el mapa abierto con trazado de rutas en la tarjeta gráfica: la
luz del sol y del cielo rebota en el terreno, las sombras son suaves, el agua
refleja el cielo y deja ver el fondo marino en los bajíos, y los bloques
luminosos (piedra luminosa, faroles, antorchas, lava…) iluminan lo que tienen
alrededor. El mapa se construye como lo recibiría el juego en una exportación
(sus niveles, coberturas, árboles y objetos, minerales y agua), con las
texturas y los modelos del juego, empezando por lo más cercano a la vista: la
imagen se completa desde el centro hacia fuera. Mientras la vista está quieta,
añade una muestra por píxel en cada fotograma y se va limpiando; en
movimiento, dibuja una cuarta parte de los píxeles y vuelve a empezar.

Sus paneles son editores como cualquier otro, en la sección **Renderizar** del
selector de un área: **Vista del render**, **Sol y cielo**, **Cámara**,
**Salida del render** y **Línea de tiempo**. **Imagen fija** muestra la vista
con el cielo, la cámara y la salida al lado; **Animación**, la vista sobre la
línea de tiempo. Las áreas se dividen, se intercambian, flotan y cambian como
en los otros lados. Solo un área dibuja la vista a la vez; una segunda indica
dónde está.

- El lado Renderizar carga el mapa alrededor de la cámara, hasta la
  distancia de visión de las vistas (Ajustes): un mapa dentro de ella se
  carga entero una vez y se queda, gire como gire la cámara; en un mapa más
  grande, cuando la cámara se aleja, la parte que la rodea se construye en
  segundo plano mientras el terreno que ya estaba sigue a la vista, y ocupa
  su lugar una vez completa.
- **Arrastrar** agarra el terreno: la cámara se mueve sobre él, a nivel, y el
  punto que estaba bajo el puntero al empezar el arrastre se queda bajo él,
  como al arrastrar un mapa. El **botón central**, o **Alt** con el
  izquierdo, gira alrededor de ese punto, como en Blender; **Mayús y
  arrastrar** desplaza a lo ancho de la vista, con el punto agarrado
  siguiendo al puntero; la **rueda** (o un pellizco) se acerca al punto bajo
  el puntero, una parte del camino en cada paso, de modo que dos bloques
  sobre la hierba y dos kilómetros sobre el mapa están igual de a mano.
  **Doble clic** (o **.**) se acerca mucho al punto señalado; sobre el
  cielo, a todo el mapa. **Numpad 1, 3, 7** miran desde delante, la derecha
  y arriba (con **Ctrl**, desde el otro lado); **Mayús y clic** enfoca la
  lente ahí. El arrastre izquierdo mueve la cámara sea cual sea el modo
  activo: caminando, con la cámara desbloqueada, después de un doble clic o
  mirando alrededor. Mover la cámara a mano detiene la reproducción de una
  trayectoria de cámara.
- El botón **mapa**, arriba a la derecha de la vista, muestra un minimapa de
  todo el mapa (se recuerda): la cámara sobre él con lo que ve, y la
  trayectoria de la Línea de tiempo. Un clic en él pone la cámara sobre ese
  lugar, conservando su altura y su dirección; un arrastre la desliza. No se
  dibuja mientras se guarda una imagen o una animación.
- Camina como con la navegación de paseo de Blender: mantén pulsado el
  **botón derecho** para mirar alrededor desde donde está la cámara, **W A S
  D** (por su posición: Z Q S D en un teclado AZERTY) para moverte hacia
  donde miras, **E** o **Espacio** para subir y **Q** o **C** para bajar,
  como al volar en el juego, a una velocidad que depende de la distancia a lo
  que hay delante, **Mayús** cuatro veces más rápido, **Alt** cuatro veces
  más lento, y la **rueda** con el botón derecho pulsado para ajustarla.
  Mientras se muestra una Línea de tiempo, **Espacio** reproduce y pausa en
  su lugar; un campo en el que se está escribiendo conserva sus teclas.
  La vista se mantiene sin ruido a la mitad de su resolución mientras se
  mueve.
- **Cámara** ▸ **Posición**: la **Location** del ojo, a la décima de bloque,
  su **Girar** e **Inclinación**. **Bloquear cámara a la vista** (activado al
  principio): desactivado, la vista se mueve sola y las imágenes fijas, los
  fotogramas clave y el vídeo se atienen a la cámara; **Alinear cámara a la
  vista** (Ctrl+Alt+Numpad 0) la pone donde está la vista, y **Ver a través de
  la cámara** (Numpad 0) pone la vista donde está ella.
- **Sol y cielo**: un **Look** de partida (Clear noon, Fair weather, Golden
  hour, Hora azul, Foggy morning, Noche, Niebla en el valle: una niebla fina y
  clara en las zonas bajas al amanecer, con el aire despejado por encima; la
  niebla y la bruma se posan en el fondo de los valles del mapa, medidos a
  partir de la escena, sea cual sea la altura del mapa); después, la **Hora**,
  el **Day** del año y la **Latitud** sitúan el sol; **North** gira el mapa
  bajo él. **Sol** y **Sky** ajustan su luz. De noche, una luna.
- Un **Look** fija todo lo del cielo que le corresponde: la hora, la fuerza
  del sol y del cielo, el aire, la bruma, la niebla, las nubes y la exposición
  (la Hora azul y la Noche expuestas para su luz tenue, como lo estaría una
  cámara); la lente, los rebotes y la hierba se quedan como estaban. Tocar
  después uno de sus ajustes convierte el look en **Personalizado**. Cuando la
  trayectoria de la cámara tiene fotogramas clave, un look o la **Hora**
  movida a mano desplazan sus horas en la misma medida, para que la
  trayectoria no vuelva a poner la hora antigua.
- Mientras la vista se mueve, se dibuja a la mitad de la resolución y se le
  quita el ruido en cada fotograma; en una pantalla Retina la vista dibuja un
  píxel por punto, como el tamaño de píxel automático de Blender, una cuarta
  parte de los rayos; a la tarjeta gráfica se le envía una muestra cada vez, y
  ninguna mientras Massif está en segundo plano, para que el resto de la app
  siga fluido.
- **Atmosphere**: el azul del **Air**, la **Bruma**, una **Niebla** (definida
  por su **Visibilidad**, hasta dónde se ve a través de ella, de 40 a 4000
  bloques) que llena primero las zonas bajas (su **altura** y lo rápido que
  se **desvanece** por encima), **Shafts of light** a través de ella, y un
  **Sea around the map** hasta el horizonte.
- **Nubes**: su **Cobertura** (0: ninguna), **Altura**, **Grosor**,
  **Densidad**, **Tamaño**, y cuánto las ha movido el **Wind**; dan sombra al
  terreno.
- **Cámara** ▸ **Lente**: el **Ángulo** de visión, la **Aperture** (0: todo
  nítido) y la distancia de **Focus**, para una profundidad de campo.
  **Posición**: el punto al que **mira**, su **Girar**, **Inclinación** y
  **Distancia**, y **Encuadrar todo el mapa**.
- **Image**: cuánto **Resplandor** dan los bloques luminosos, los **Bounces**
  de la luz, **Limitar indirecta** (lo máximo de luz que aporta un rebote, 10
  al principio: se recortan los caminos brillantes poco frecuentes, para que
  la imagen se asiente antes con menos motas brillantes, a cambio de un poco
  menos de luz; 0 para no limitar), y **Eliminar ruido**.
- **Gestión del color**, como en Blender: el **Dispositivo de pantalla**
  (sRGB), la **Transformación de vista** (Standard, Khronos PBR Neutral,
  **AgX** al principio, Filmic, Filmic Log, False Color, Raw), su **Look**
  (AgX: None, Punchy, Greyscale y siete contrastes de Very High a Very Low;
  Filmic: sus contrastes), la **Exposición** en pasos y la **Gamma** de la
  pantalla. AgX y Filmic llevan cada color por una curva en S sobre 16,5
  pasos de luz, para que las sombras sigan suaves y los colores brillantes
  vayan hacia el blanco en lugar de quemarse en un tono; Khronos PBR Neutral
  mantiene los colores tal cual y solo comprime los más brillantes; False
  Color muestra la exposición en bandas (el gris es el gris medio, el verde un
  paso por debajo, el amarillo dos por encima, el rojo lo más brillante).
  Escrito a partir de las descripciones públicas de las transformaciones.
- **Eliminar ruido** (activado al principio) suaviza el grano de las primeras
  muestras mientras se acumulan, como lo hace la eliminación de ruido de la
  vista de Cycles: un filtro que evita los bordes, guiado por lo primero que
  encuentran los rayos de cada píxel (su color, hacia dónde mira, a qué
  distancia está), que mantiene nítidas las texturas y los bordes de los
  bloques. Las muestras en sí se conservan tal cual: el filtro solo dibuja a
  partir de ellas la imagen que se muestra, y cuantas más muestras, menos
  suaviza, hasta que, pasadas unas 128 muestras por píxel, las deja en paz.
  **Open Image Denoise** de Intel (el eliminador de ruido que usa Cycles de
  Blender, versión 2.5.1, Apache-2.0, con su licencia y los avisos de
  terceros en la carpeta de la app) viene con las compilaciones de Massif (en
  un Mac, solo para Apple silicon: los Mac con chip Intel se quedan con el
  filtro anterior, o usan la copia de Blender cuando Blender está instalado);
  toma el relevo a medida que se asientan las muestras: después de 1, 4, 16,
  64, 256 y 1024 muestras y en la última, sin frenar la vista, y quita el
  ruido de la imagen guardada. Medido en un mapa con colinas al final del
  día, frente a 1024 muestras: 1 muestra pasada por él está más cerca del
  resultado final que 4 sin procesar (un error de 0,026 frente a 0,043);
  tarda unos 0,2 s a 1920 × 1080.
- La imagen tiene antialiasing como Cycles filtra un píxel, las texturas se
  promedian donde son más pequeñas que un píxel (conservando de cerca los
  píxeles nítidos del juego), y las hojas y el cristal lejanos suman lo que
  tienen de sólido, para que los bosques vistos de lejos se asienten suaves
  en lugar de parpadear en un patrón de píxeles.
- **Hierba** (lo primero en Salida del render): como los **Bloques** del
  juego, o como **Briznas** de hierba: sobre cada bloque de hierba (no
  nevado), en lugar de la hierba baja y los helechos, una pradera de briznas
  finas generadas al dibujar la imagen. El campo está peinado, como por el
  viento, en la dirección que indica un ruido amplio del lugar, y crece más
  alto o más bajo por zonas; la hierba alta y los helechos grandes se
  convierten en briznas más altas. Cada brizna se curva hasta una punta fina,
  redondeada de lado a lado, más oscura y fría en la base y más clara y
  amarilla hacia la punta, cada una con un tono algo propio, con unas pocas
  secas entre ellas; el sol las atraviesa por detrás, y el suelo entre ellas
  toma el tono de la hierba, no sus píxeles. Las flores se quedan como están.
  **Densidad**: briznas por bloque (45 al principio); **Altura** (0,8 de
  bloque al principio). A lo lejos, menos briznas y más anchas cubren lo
  mismo. Las briznas cuestan tiempo: una muestra a la altura de la hierba
  tardó unas cuatro veces más que con la hierba del juego en este Mac.
  Cambiar entre Bloques y Briznas vuelve a construir la escena.
- **Image to save**: un **Tamaño** (el de la vista, HD, 4K u 8K), las
  **Samples a pixel** (más: más limpia y más lenta) y **Eliminar ruido** (para
  una imagen de pocas muestras: pasadas unas 128 no cambia nada); luego
  **Guardar imagen…** pregunta dónde y dibuja la imagen por bandas de filas, y
  la vista la va mostrando a medida que llega, con su progreso y
  **Cancelar**; se escribe como PNG, o como **OpenEXR** cuando se elige ese
  formato en el diálogo: la luz tal como se ha trazado, lineal y antes de la
  vista, el look y la exposición de la Gestión del color, en medios flotantes
  (`R`, `G`, `B`, `A`), por encima de 1 donde es más brillante que el blanco,
  con las guías del eliminador de ruido como capas del mismo archivo:
  `Depth.Z` (bloques desde la cámara, 32 bits), `Normal.X/Y/Z` y
  `Albedo.R/G/B`. Open Image Denoise le quita el ruido cuando **Eliminar
  ruido** está activado y está disponible. Se rechaza un tamaño mayor del que
  puede dibujar la tarjeta gráfica.
- **Escena**: las teselas construidas, los chunks, el tiempo que llevaron, la
  memoria gráfica y las muestras por segundo.

- **Línea de tiempo**: fotogramas clave de la cámara (dónde está, a qué mira,
  su ángulo) y de la hora, a lo largo del tiempo. Pon el cabezal en algún
  sitio (haz clic o arrastra a lo largo de la pista), coloca la cámara y
  luego **Añadir fotograma clave** (sobre un fotograma clave: **Actualizar
  fotograma clave**); **Quitar** elimina el elegido. Arrastra un fotograma
  clave para moverlo en el tiempo. Entre fotogramas clave, la cámara sigue
  una trayectoria suave que pasa por ellos, y el ángulo y la hora pasan
  gradualmente de uno al siguiente (cruzando la medianoche por el camino
  corto). Mover el cabezal pone la vista ahí; **Reproducir** la ejecuta (no
  con menos movimiento: en ese caso, desliza el cabezal); los botones de al
  lado van al principio, al fotograma clave anterior o siguiente y al final.
  **Duración** e **Imágenes por segundo** indican cómo se dibujará la
  animación. Los fotogramas clave se guardan con el mapa.
- Los ajustes se animan con claves como en Blender: un pequeño rombo junto al
  sol, el cielo, el aire, la bruma, la niebla, las nubes (cobertura, altura,
  densidad, tamaño, viento), la hora, la exposición, la apertura y el enfoque
  de la lente; un clic en él, o **I** con el puntero sobre el ajuste, guarda
  su valor en el cabezal (el rombo se rellena), y un clic en uno relleno o
  **Alt+I** quita la clave; un rombo con contorno indica que el ajuste está
  animado. Entre sus claves, un ajuste pasa gradualmente de un valor al
  siguiente; antes de la primera y después de la última se mantiene; mover
  el cabezal pone ahí los valores, y el vídeo los dibuja. Sus claves aparecen
  en la Línea de tiempo como pequeños rombos bajo los de la cámara.
- Los paneles de Renderizar están en las secciones de Blender, cada una
  plegable con un clic en su título: **Muestreo** (las **Muestras de la
  vista** en las que se detiene la vista, **Eliminar ruido**, **Limitar
  indirecta**), **Rutas de luz** (rebotes, resplandor), **Gestión del
  color**, **Hierba**, **Salida: imagen** y **Salida: animación**.
- La Línea de tiempo responde a las teclas de Blender (no mientras se escribe
  en un campo): **Espacio** reproduce y pausa, **I** (o **K**) guarda un
  fotograma clave en el cabezal, **Alt+I** quita el que hay ahí, **←** y
  **→** retroceden o avanzan un fotograma, **↓** y **↑** van al fotograma
  clave anterior o siguiente, **Mayús+←** y **Mayús+→** al principio o al
  final, **Inicio** encuadra todo el mapa.
- **Animation to save** (Salida del render): **Renderizar animación…**
  dibuja fotograma a fotograma la trayectoria de cámara de la Línea de
  tiempo, cada fotograma una imagen fija del **Tamaño** fijado para las
  imágenes y de tantas **Muestras por fotograma**, sin ruido como las
  imágenes fijas, y la guarda como **Vídeo MP4** (H.264, con el codificador
  propio de macOS; en Windows y Linux, por ahora solo imágenes PNG) o como
  **Imágenes PNG** en una carpeta que elijas (`name_00001.png` en adelante).
  El progreso muestra los fotogramas hechos y el tiempo restante;
  **Cancelar** detiene, conservando los fotogramas dibujados hasta entonces:
  un MP4 cerrado con ellos, e imágenes PNG pedidas de nuevo en la misma
  carpeta siguen desde la primera que falta.

Un mapa más grande que los búferes de la tarjeta gráfica se dibuja en parte,
y lo indica. Con menos movimiento (Ajustes ▸ Accesibilidad), la vista se
detiene en 64 muestras por píxel.

![El espacio Imagen fija del lado Renderizar: la Vista del render con Sol y cielo, Cámara y Salida del render](images/render-still.png)

## Puntos de guardado {#save-points}

Un punto de guardado conserva el mapa tal como está ahora con un nombre —
"antes de los ríos", "versión 2" — para volver a él, abrirlo o comparar el
mapa con él más adelante. **Archivo ▸ Punto de guardado…**, o **Punto de
guardado…** en la parte superior del panel **Versiones** (en Mundo, en la
lista de editores de un área), pide su nombre.

![El panel Versiones con tres puntos de guardado](images/versions-panel.png)

El panel Versiones enumera los puntos del mapa, el más reciente primero, cada
uno con una pequeña imagen suya vista desde arriba, su nombre y cuándo se
creó:

- **Restaurar** devuelve el mapa a como estaba entonces: su terreno, niveles,
  chunks esculpidos, selección, bloques y ajustes (conserva su nombre y sus
  puntos). Es un solo paso que deshacer: ⌘Z devuelve el mapa a como estaba
  antes.
- **Comparar** dibuja sobre el mapa 2D dónde difieren el mapa y el punto: en
  el color de acento donde el terreno está más alto o más bajo, más intenso
  cuantos más bloques; en gris donde solo difiere su pintura (terreno, bioma,
  cobertura del suelo, objetos o agua). Bajo el punto, el panel cuenta las
  columnas más altas, más bajas y pintadas de otra forma, y lo máximo que el
  terreno subió y bajó. La comparación sigue al mapa a medida que lo cambias.
  **Dejar de comparar** la quita.
- En el menú **…** de un punto, **Abrir como copia** abre el punto como un
  mapa propio, nunca guardado, para cambiarlo y guardarlo con otro nombre;
  **Abrir en solo lectura** lo abre para mirarlo: cualquier cambio se
  deshace al instante, y **Guardar como…** lo convierte en un mapa propio.
  Ambas opciones cierran el mapa abierto, preguntando antes si tiene cambios
  por guardar. **Renombrar…** y **Eliminar…** hacen lo que dicen.

Los puntos de guardado se guardan en el archivo `.massif` del mapa, así que
van con él cuando el archivo se copia, se envía o se respalda, y el
autoguardado también los conserva. Ocupan poco: un punto comparte cada tesela
que tiene en común con el mapa y con los demás puntos, así que solo cuesta
las teselas cambiadas desde que se creó (128 × 128 bloques cada una,
comprimidas): en un mapa de 8.192 bloques de lado (un archivo de 50 MB),
treinta puntos con un cambio de unos cientos de bloques entre uno y otro
añadieron 4 MB, y guardar tardó lo mismo que sin ellos. Crear un punto,
renombrarlo o eliminarlo es un cambio que guardar; eliminar uno saca sus
teselas del archivo en el siguiente guardado. Las versiones de Massif
anteriores a la 0.6 abren un archivo con puntos de guardado como el mapa
solo, y guardarlo desde ellas descarta los puntos. Los puntos de guardado no
se exportan.

Los puntos de guardado son también las **versiones** del mapa: cada uno sabe
de cuál se creó y quién lo creó, para que las copias del mapa enviadas a
otras personas puedan volver a unirse. Para trabajar en un mapa con otras
personas, o para traer de vuelta una zona editada en otra herramienta,
consulta [Trabajar juntos en un mapa](versioning.md) (beta).

## Autoguardado {#autosave}

Mientras el mapa tiene cambios sin guardar, Massif guarda una copia de él: en
cuanto lleva con cambios el tiempo fijado en **Ajustes ▸ Autoguardado** (5
minutos por defecto), y luego de nuevo cada vez que pasa ese mismo tiempo. La
copia va a una carpeta propia de Massif, nunca sobre tu archivo: `Autosave`,
junto a `startup.log` (`~/Library/Logs/Massif/Autosave` en un Mac,
`%LOCALAPPDATA%\Massif\Autosave` en Windows, `~/.local/state/massif/Autosave`
en Linux). Se toma entre dos trazos y se escribe en segundo plano, en hilos
que ceden el paso al resto de Massif: en un mapa de 44.544 × 33.536 bloques
(91.176 teselas, un archivo de 1 GB), el editor se detiene de 3 a 8
milisegundos para tomarla, y los fotogramas mantienen su ritmo mientras se
escribe (de 5 a 12 segundos).

![La ventana ¿Restaurar los cambios sin guardar? tras un cierre forzado](images/restore-unsaved.png)

Si Massif se cierra sin guardar — un fallo, un cierre forzado, un corte de
luz —, la próxima vez que arranque muestra **¿Restaurar los cambios sin
guardar?**: cada mapa que quedó así, por su nombre, cuándo se tomó su copia,
su archivo y su tamaño. **Restaurar** abre la copia como ese mapa, con cambios
por guardar (⌘S la guarda en su propio archivo; un mapa nunca guardado
pregunta dónde); **Descartar** elimina la copia; **Más tarde** la conserva para
ofrecerla en el siguiente arranque.

Si Massif se topa con un error mientras trabajas, guarda el mapa en ese mismo
momento: escribe una copia al instante, sea cual sea el tiempo fijado, y
muestra **Massif encontró un error**, con el error. **Guardar como…** guarda
el mapa con un nombre propio; **Continuar** vuelve al trabajo; **Salir**
cierra Massif y conserva la copia, que se ofrece en el siguiente arranque
como tras un fallo. Un error en una tarea en segundo plano (abrir, guardar,
exportar, excavar cuevas…) solo detiene esa tarea, y el mapa queda como
estaba.

Guardar nunca daña el archivo que ya existe: Massif escribe en un archivo
nuevo a su lado y solo lo pone en su lugar una vez que está completo y en el
disco. Un disco lleno, una carpeta en la que no se puede escribir, o un
archivo retenido por OneDrive, un antivirus o una herramienta de copias de
seguridad dejan el archivo antiguo como estaba, y el mensaje dice cuál fue la
causa y qué hacer. Las exportaciones, los packs, los mapas de alturas, las
imágenes y los propios ajustes de Massif se escriben de la misma manera.

Guardar el mapa elimina su copia, y cerrarlo también: al salir, o al abrir o
crear otro mapa, se hayan guardado sus cambios o se hayan descartado. Se
conservan como máximo 5 copias, de 4 GB en total como máximo, eliminando
primero la más antigua; nunca se elimina una copia que está conservando
Massif en ejecución en otra ventana.

## Trabajar juntos {#working-together}

Varias personas pueden trabajar en un mismo mapa, y una parte de un mapa puede pasar por otra herramienta y volver:

- **Los puntos de guardado son versiones.** Cada punto de guardado sabe de cuál se creó y quién lo creó (consulta [Puntos de guardado](#save-points)); el panel **Versiones** los dibuja como una línea de tiempo, con la línea del mapa y un carril por cada rama.
- **Una región para otra persona**: **Archivo ▸ Exportar región…** escribe una parte del mapa como un mapa de alturas y máscaras (o como un mapa propio), para trabajarla en otra herramienta o para que la trabaje otra persona; **Archivo ▸ Fusionar mapa Massif…** trae de vuelta el trabajo hecho en una copia o una región de este mapa, revisado sobre el mapa antes de que cambie nada.
- **Contribuciones**: un colaborador trabaja en una copia y devuelve sus cambios como un pequeño archivo `.massifpatch`; el propietario ve en el mapa lo que cambia cada contribución, la acepta o la rechaza zona por zona, resuelve los lugares donde ambos cambiaron el mismo terreno y la aplica como un solo paso que deshacer y una nueva versión.
- **Una zona a través de otra herramienta**: Exportar región con **Revisarla cuando vuelva** escribe un `zone.json` junto a las imágenes; editarlas en World Machine o Gaea e importarlas de vuelta (**Importar una contribución…** en el panel Versiones) las revisa como una contribución.
- **Una carpeta compartida** (Dropbox, una unidad de red) puede contener las versiones para todos.

Todo ello se explica en [Trabajar juntos en un mapa](versioning.md) (beta).

![La revisión de una contribución: su zona cambiada y el conflicto en el mapa, con el panel Versiones al lado](images/review.png)

## Scripts {#scripting}

**Archivo ▸ Ejecutar script…** ejecuta un script sobre el mapa abierto, y `massif-cli script` ejecuta uno desde la línea de comandos. Massif ejecuta tres tipos de texto:

- **Los scripts JavaScript de WorldPainter** (`.js`), tal cual: la API `wp`, sus argumentos y parámetros, el descriptor del script. Los scripts escritos para WorldPainter se ejecutan sin cambios, en un motor de JavaScript moderno; cualquier cosa que Massif aún no sepa hacer detiene el script indicando su línea, nunca en silencio.
- **La API propia de Massif, en Lua** (`.lua`): lee y escribe rectángulos de columnas de una vez (alturas, agua, terrenos, biomas, capas, anotaciones, tamaños de árbol, la selección), pinta máscaras a partir de imágenes, ejecuta las pasadas de Todo el mapa, y abre, crea, guarda y exporta mapas.
- **MassifScript** (`.mscript`), algo distinto: el grafo de nodos del Generador de terreno escrito como texto, en el panel **Script** del grafo. Con **Copy for AI** le da a cualquier chat de IA lo que necesita para escribirte un grafo.

El diálogo de Ejecutar script… muestra los parámetros del script (de su descriptor), lo ejecuta con una barra de progreso y **Detener**, y muestra lo que imprime. Un script solo lee y escribe archivos de su propia carpeta y los que tú le des, y no tiene acceso a la red. Cada ejecución es un solo paso que deshacer.

- [Scripts](scripting.md): el diálogo, los scripts de WorldPainter y cada función de la API de Lua, con ejemplos.
- [MassifScript](massifscript.md): el lenguaje, el editor, Copy for AI y [la referencia de cada nodo](massifscript-reference.md).
- Un **servidor MCP** para MassifScript, para que un asistente de IA pudiera construir y cambiar grafos directamente en Massif, está previsto pero aún no publicado: hoy, el camino es Copy for AI y pegar de vuelta la respuesta.

![Archivo ▸ Ejecutar script…: el parámetro de un script Lua y su salida tras una ejecución](images/run-script.png)

## Línea de comandos {#command-line}

`massif-cli`, que viene en los archivos de las versiones junto a la app, hace desde un terminal lo que hace la app, para lotes, servidores y scripts. Ejecútalo sin argumentos para ver la lista completa.

| Comando | Qué hace |
|---|---|
| `massif-cli new <out.massif> [--size WxD] [--landform NAME] [--seed N] [--name TEXT] [--limits MIN..MAX] [--relief BLOCKS]` | Un mapa nuevo (tamaño en teselas de 128 bloques, 8x8 por defecto; forma del terreno flat, plains, hills, mountains o islands). |
| `massif-cli info <world.massif>` | Lo que contiene el mapa. |
| `massif-cli verify <world.massif>` | Comprueba el archivo. |
| `massif-cli export <world.massif> <folder> [--version V] [--void] [--survival] [--no-ores] [--overwrite] [--rules frozen\|survival-safe\|vanilla\|map] [--regions x,z:x,z]` | Exporta a Minecraft (1.18.2 por defecto). |
| `massif-cli rules <preset> [--version V]` | Imprime las reglas del juego que escribe un preajuste. |
| `massif-cli import <old.world> <out.massif>` | Importa un mundo de WorldPainter. |
| `massif-cli import-minecraft <world folder> <out.massif> [--above keep\|trees\|drop] [--area X0,Z0,X1,Z1] [--nether\|--end] [--mixes] [--caves] [--no-covers]` | Importa un mundo de Minecraft. |
| `massif-cli probe <world.massif> [<x> <z>…] [--random N]` | Lo que escribe la exportación en unas columnas, como JSON. |
| `massif-cli analyse <world.massif>` | La comprobación de supervivencia, como informe. |
| `massif-cli water`, `rivers`, `lakes`, `spring` | Agua: un informe, ríos y lagos en todo el mapa, un río desde un manantial. |
| `massif-cli crop <world.massif> <out.massif> <x0> <z0> <x1> <z1>` | Una parte del mapa como mapa propio. |
| `massif-cli caves <world.massif> <out.massif> [--biomes] [--seed N] [--keep]` | Cuevas en todo el mapa. |
| `massif-cli cut <world.massif> <y> <out.png> [--rect …]` | Una imagen del mapa cortado a una altura. |
| `massif-cli structure …`, `village …` | Coloca una estructura o una aldea. |
| `massif-cli village-check <pack>`, `village-pack-from-world <world> <dir>` | Comprueba un pack de aldeas; extrae uno de un mundo. |
| `massif-cli script [--world <map>] [--out <map.massif>] [--allow <folder>] [--param name=value] <script> [arguments…]` | Ejecuta un script `.js` de WorldPainter o `.lua` de Massif. |
| `massif-cli terrain schema\|catalog\|validate\|patch\|render\|stream\|migrate\|build` | Trabaja con grafos del Generador de terreno (JSON): su esquema, cada nodo, comprobaciones, ediciones, imágenes, y su construcción en un mapa. |
| `massif-cli mscript guide\|build\|check\|decompile` | MassifScript: la guía para una IA, de script a grafo, comprobaciones, de grafo a script. |

## Ajustes {#settings}

**Ajustes** (⌘, —en el menú **Massif**, el primero, en todos los sistemas— o
la barra lateral de la pantalla de inicio) tiene diez secciones, en una ventana
propia:

- **Apariencia**: el tema (**Seguir al sistema**, el predeterminado, **Claro**
  u **Oscuro**; también en el menú **Ver**), el color de acento (el color de lo que está
  elegido, de los botones principales y del arte de la pantalla de inicio: ocho colores, o
  cualquier otro), el **Indicador de carga** que se muestra mientras Massif trabaja (ocho cuadrículas de puntos
  que se encienden siguiendo patrones —Órbita, Ondas, Barrido, Lluvia, Barras, Espiral, Barrido circular,
  Destello—, cada una animada en su recuadro, quieta con Reducir movimiento; las barras de progreso
  son dos filas de los mismos puntos, que se llenan con el color de acento con la parte
  hecha al lado, unos cuantos destellando en el borde, o una onda que las recorre
  mientras no se sabe el final, un relleno simple con Reducir movimiento), los **Iconos de
  herramientas** (**Línea**, el predeterminado, con el estilo de los demás iconos de la
  interfaz, o **Clásico**, los primeros dibujos de Massif), la **Retícula** de la vista del jugador: un **Punto**, una
  **Cruz** (la predeterminada: cuatro trazos cortos alrededor de un centro abierto), un
  **Círculo**, un signo más de **Minecraft** simple, o **Ninguno**, con su **Tamaño** (de 6
  a 32 puntos) y su **Opacidad**, junto a una vista previa sobre fondo claro y oscuro.
  Se dibuja en blanco con un suave contorno oscuro, para que se vea sobre la nieve igual que sobre
  aguas profundas, con más fuerza en alto contraste. El mapa 2D también la dibuja en el
  centro del mapa (el centro de su extensión, el origen en un mapa creado
  a su alrededor), fija al mapa: se mueve cuando el mapa se desplaza o se amplía, y
  no se dibuja mientras el centro está fuera de la vista; el puntero conserva la
  cruz del sistema, con un punto blanco. Por último, el **Fondo de inicio** (**Crestas**, **Olas**, **Píxeles**
  o **Prisma**, animado en una imagen encima de sus pocos ajustes, y **Animar el
  fondo**; ver [la pantalla de inicio](#the-home-screen)).
- **Accesibilidad**: **Alto contraste** —texto negro o blanco, texto atenuado
  por encima de 7 a 1 en las fichas, líneas y bordes de los controles por encima de 3 a 1, el
  acento oscurecido o aclarado hasta que se lee, enlaces subrayados, y las
  crestas de la pantalla de inicio reducidas a sus cumbres, ninguna detrás de su texto—; **Reducir movimiento** —el mapa
  y las vistas 3D se detienen donde se sueltan y van directamente adonde se
  envían (sin seguir deslizándose, sin inercia, sin suavizado), las crestas de la pantalla de inicio y
  las fichas de herramientas y pinceles se quedan quietas, los interruptores cambian al instante (el
  tamaño de la interfaz está en Apariencia). En macOS
  los dos primeros siguen al sistema por defecto (Ajustes del Sistema ▸
  Accesibilidad ▸ Pantalla: Aumentar contraste, Reducir movimiento), y se pueden
  desactivar o activar diga lo que diga.
- **Tipografía**: con qué letra se compone la interfaz —la propia del sistema (SF Pro en
  macOS, Segoe UI en Windows), o una de las cuatro integradas en Massif: **Inter**,
  dibujada para pantallas, **Geist**, una grotesca geométrica nítida, **IBM Plex
  Sans**, de aire técnico, y **Manrope**, abierta y redondeada. Todas son fuentes
  variables bajo la SIL Open Font License, así que el medio y el seminegrita de
  títulos y valores son pesos reales. Cada una se muestra en sí misma, y un clic
  compone toda la interfaz con ella, al instante.
- **Sonidos**: pequeños sonidos, sintetizados al reproducirse —mazos suaves,
  clics y aire, como los crea [Cuelume](https://cuelume.dev/), así que no hay
  ningún archivo de sonido en la app: tres notas ascendentes cuando termina una tarea larga,
  dos cuando se guarda el mapa, un par grave cuando algo falla, una trémula
  cuando algo se rechaza o se detiene; con **Todos**, suaves tics para
  elecciones, interruptores, ventanas que se abren y se cierran, espacios de trabajo. **No**,
  **Esenciales** (lo que termina y lo que falla) o **Todos**, un volumen, y cada
  sonido para escucharlo. La salida de sonido solo está abierta mientras suena un sonido (y dos
  segundos después): en silencio, Massif no retiene ni los altavoces ni los auriculares
  inalámbricos, que pueden pasar a otro dispositivo.
- **Notificaciones**: las propias del sistema (el Centro de notificaciones, un aviso en
  Windows, las del escritorio en Linux) cuando termina una tarea de más de dos segundos
  —una exportación, una importación, una conversión, una pasada por todo el mapa—:
  nunca, mientras Massif no está en primer plano, o siempre; y un botón para probarlo.
- **Memoria**: un límite (automático, 1, 2, 4 u 8 GB) para lo que se guarda descodificado
  —tres quintos para las teselas del mapa, medidas por el tamaño que ocupan, el
  resto para los datos de columnas y las imágenes de la vista del mapa—, más allá del cual lo que
  menos se ha usado se aparta, comprimido; y lo que está en uso ahora.
- **Autoguardado**: activado o desactivado, y con qué frecuencia: cada 1, 2, 5 (el predeterminado), 10
  o 15 minutos de cambios sin guardar (ver [Autoguardado](#autosave)).
- **Actualizaciones**: **Buscar versiones nuevas**, activado por defecto (ver
  [Versiones nuevas](#new-versions)), y la versión omitida, para que se vuelva a
  avisar de ella.
- **Gráficos**: cuánto se le pide a la tarjeta gráfica. **Bajo**,
  **Medio** y **Alto** lo ajustan todo de una vez; un cambio en cualquier ajuste
  lo convierte en **Personalizado**, y cada cambio se aplica al instante, sin reiniciar.
  Las vistas 3D: su **Escala de renderizado** (dibujadas al 50, 67, 85 o 100 % de
  sus píxeles y estiradas para encajar: lo que más ahorra, cerca de la mitad del
  tiempo al 67 %), **Suavizar bordes** (cuatro muestras por píxel; en cuanto la vista ha
  estado quieta un momento, el suelo trazado se vuelve a dibujar con un rayo
  por cada muestra, con los bordes de sus escalones también suavizados, por unas tres veces
  el tiempo de esa imagen), **Niebla**, **Reflejos del
  agua**, **Texturas del juego en las vistas 3D** (cada bloque dibujado con
  su textura del juego o de su mod, en la Vista 3D y en Esculpir 3D como en
  la vista del jugador; desactivado, un color plano por bloque, como los dibuja Bajo; cuando no se
  encuentra Minecraft, o la tarjeta gráfica no puede dibujarlas, las vistas dibujan
  los colores planos y una línea bajo el interruptor dice por qué, también escrito en
  `startup.log`), y
  cuánto del mapa guarda la vista 3D en la tarjeta gráfica (unos 320 MB, 800 MB o
  2 GB): un mapa más grande se dibuja con una columna cada 2, 4 u 8 bloques, entero,
  más tosco —en un mapa enorme con mucha agua, muchísimo más rápido que cada bloque—.
  Baja a poca altura sobre la tierra (a menos de 1,500 bloques de ella), y las vistas 3D dibujan
  cada bloque, con texturas, en unos 3 km alrededor de los ojos, preparado fuera de
  las imágenes en un segundo más o menos y preparado de nuevo a medida que los ojos avanzan, y
  la tierra más lejana como antes; la línea de estado lo dice (cada bloque cerca de
  los ojos). El agua ahí se dibuja como en un mapa más pequeño, más clara sobre los
  bajíos, mientras que más lejos es una superficie lisa.
  **Cargar**: **Alrededor de la vista** (el predeterminado) o **Todo el mapa**. Alrededor
  de la vista, una vista 3D construye cada bloque dentro de la **Distancia de visión** de
  su cámara (512, 1,024, 2,048, 4,096 u 8,192 bloques; 512 para un ordenador
  más lento), primero lo más cercano, y el resto del mapa en anillos de
  detalle más tosco hasta su borde, como hace el mod Distant Horizons en el
  juego: una columna cada 2 bloques hasta el doble de la distancia de visión, cada 4 hasta
  el cuádruple, luego 8, 16, 32 y 64. Cada anillo cuesta más o menos lo que el
  de dentro, así que todo el mapa se alza en el horizonte por poco más
  que la tierra alrededor de la cámara (en un mapa de 108,000 teselas, en unos
  12 segundos). Cada bloque dentro de la distancia de visión se construye primero, lo
  más cercano antes, sin nada más tosco en su lugar mientras tanto; los anillos vienen
  después. Lo construido se queda: una tesela solo se vuelve a construir cuando
  cambia, o más fina cuando la cámara se acerca, nunca más tosca cuando se
  aleja, así que la tierra no aparece y desaparece mientras vuelas. Con **Niebla**
  activada, la tierra más allá de la distancia de visión se funde un poco en la bruma (también en la
  vista del jugador, y con Shaders), aún visible hasta el borde del mapa. El
  Diorama construye las teselas a la vista y un cuarto de la vista a su alrededor,
  dentro de la distancia de visión de su centro, y muestra cada una de las demás teselas
  del mapa como una pequeña imagen de sus columnas. El Render guarda y construye
  solo la parte del mapa dentro de la distancia de visión del punto al que mira su
  cámara, y la vuelve a preparar alrededor del nuevo lugar en cuanto la cámara
  se ha alejado la mitad de la distancia (para una trayectoria de cámara que vuela lejos, elige
  todo el mapa); no dibuja tierra más tosca más allá: lo que renderiza es el
  mapa tal como es. Una vez construido lo que muestran, descansan, y al moverse se construye el nuevo lugar.
  En un mapa enorme
  están listas mucho antes, y el procesador descansa. Todo el mapa construye
  cada tesela, como antes de 1.2, para volar largo rato sobre todo él.
  La vista de Terreno: su **Luz y sombras** (los pasos de sus
  sombras, nubes y luz del cielo; las imágenes guardadas siempre toman el máximo) y sus
  **Nubes**, lo que más cuesta ahí. Después, las imágenes de la vista del mapa guardadas en
  la tarjeta gráfica (128 MB, 512 MB o 2 GB) y cuántas imágenes por segundo
  dibuja la ventana mientras no se toca nada pero algo se mueve (20, 30, 60
  o sin límite). En su primerísimo arranque, Massif elige el preajuste para la
  tarjeta gráfica que encuentra (Bajo con OpenGL, gráficos integrados antiguos o un
  renderizador por software; Medio con gráficos integrados recientes; Alto con una
  tarjeta gráfica dedicada) después de dibujar unas cuantas imágenes de la vista 3D como
  prueba, y escribe la elección en `startup.log`; un preajuste que elijas tú
  nunca se cambia. Cuando las vistas 3D siguen lentas un rato mientras las mueves
  (no mientras sus teselas aún se están construyendo), una nota discreta sugiere el
  preajuste un paso más bajo, con un botón que lo aplica; su × detiene la
  sugerencia para siempre.
- **Exportar**: **Nombres de archivo**, el nombre con que se propone cada exportación
  (mundos, schematics, mapas de alturas, imágenes y animaciones de render, imágenes de Share
  Image): una plantilla de tokens —`{name}` (el del mapa), `{kind}`
  (World, Render, Height map…), `{date}`, `{time}`, `{timestamp}`,
  `{counter}` (las exportaciones hechas hasta ahora, `007`), `{size}` (`1920x1080`, en
  píxeles o bloques) y `{version}` (la de Massif)— escrita o elegida entre las
  **Plantillas**, `{name} {kind}` al principio. La **Fecha** se escribe en ISO
  (2026-11-27, el predeterminado), europeo (27-11-2026) o EE. UU. (11-27-2026);
  la **Hora** en 24 h (14.05) o 12 h (2.05 PM). Debajo, el nombre que recibiría un render
  ahora. Los caracteres que Windows o macOS rechazan se convierten en un guion, y el
  diálogo de guardar se abre en la carpeta de la última exportación con un nombre libre
  allí (si no, `-2`, `-3` detrás). Debajo, las reglas del mundo guardadas
  como preajustes, para renombrarlas o eliminarlas.
- **Desarrollador**: el modo desarrollador añade un panel **Desarrollador** al menú de cada
  zona, como los pinceles o las capas: imágenes por segundo y el tiempo que tarda cada una
  (y cuánto de él es trabajo propio de Massif), la memoria que el sistema
  cuenta para Massif y el tiempo de procesador, en gráficos en directo; después,
  lo que se guarda descodificado, el mapa, las tareas en curso, la tarjeta gráfica, y
  por qué Massif vuelve a dibujar.
  **Imágenes por segundo** fija cómo dibuja la ventana: **VSync** (el predeterminado)
  sigue el ritmo de la pantalla; 60, 120, 144 o 240 imágenes por segundo como
  máximo, o **Sin límite**, muestran cada imagen en cuanto se dibuja (el
  modo Immediate de la tarjeta gráfica, si no Mailbox; si no tiene ninguno, la
  pantalla sigue marcando el ritmo). **Dibujar cada imagen** mantiene la ventana
  dibujando cuando nada cambia, para que los gráficos muestren cuántas imágenes
  produce el ordenador. Ambos se aplican al instante, y solo en modo desarrollador.
- **Experimental**: funciones que funcionan pero aún no son rápidas ni están probadas en
  todos los ordenadores. **Mapas más grandes** permite que un mapa nuevo tenga hasta 262,144 bloques de
  lado en lugar de 65,536. Un mapa ocupa unos 12 KB de memoria por cada tesela
  de 128 × 128 bloques, comprimida: 131,072 bloques de lado son unos 12 GB,
  262,144 unos 47 GB. Bajo el tamaño, la pantalla de inicio dice lo que ocupará el mapa,
  en rojo cuando es más de la mitad de la memoria del ordenador. Crearlo
  lleva minutos, y la vista del mapa, la vista 3D y la exportación van más lentas
  con él; los mapas guardados así se abren, se guardan y se exportan como cualquier otro. Si se vuelve a
  desactivar, un tamaño por encima de 65,536 vuelve a ese valor. **Pinceles más grandes** permite que un
  pincel tenga hasta 10,000 bloques de radio en lugar de 4,096, y que la **Velocidad** de Subir /
  Bajar llegue a 2,000 bloques por segundo en lugar de 120. Un pincel
  tan grande cambia unos 300 millones de columnas en cada movimiento: en un mapa de 24,576
  bloques de ancho, un tercio de segundo cada vez y 1.7 GB más de memoria a lo largo de un
  trazo. Un pincel cuya aplicación tarda más que una imagen se aplica
  cada pocas imágenes en lugar de en cada una, una vez que el tiempo mantenido es el doble de lo que
  tarda, por todo ese tiempo y todo el recorrido desde su última aplicación: el
  mapa sigue fluido entre medias (unas nueve imágenes de cada diez libres con un radio de
  10,000), el pincel sigue al puntero a saltos, y un trazo sube,
  suaviza, aplana o pinta tanto en un segundo como uno pequeño; lo que
  queda se aplica al soltar el botón. Si se vuelve a desactivar, la rueda
  devuelve el pincel por debajo de 4,096.

![Ajustes ▸ Gráficos: los preajustes Bajo · Medio · Alto encima de los ajustes de las vistas 3D](images/settings-graphics.png)

## Controles {#controls}

Massif sigue los valores predeterminados de WorldPainter. Estas son las teclas de serie;
**Ajustes ▸ Teclado** cambia cualquiera de ellas.

![Ajustes ▸ Teclado: los atajos en grupos que se pliegan, y la búsqueda](images/settings-keyboard.png)

### Tus propios atajos {#your-own-shortcuts}

[![Ajustes de teclado con el preajuste Massif seleccionado. La fila Guardar de General muestra ⌘S y un botón de más.](assets/workspaces/keyboard-massif.webp)](assets/workspaces/keyboard-massif.webp)

Para cambiar **Guardar**, haz clic en su atajo **⌘S** (**Ctrl+S** en Windows y Linux) y pulsa las teclas que quieras usar. Haz clic en **+** en esa fila para conservar el atajo original y añadir un segundo.

[![Ajustes de teclado con WorldPainter seleccionado en Partir de. Rehacer muestra ⌘Y primero.](assets/workspaces/keyboard-worldpainter.webp)](assets/workspaces/keyboard-worldpainter.webp)

Selecciona **WorldPainter** en **Partir de** para usar sus combinaciones: en macOS, el preajuste Massif muestra primero **⇧⌘Z** para **General ▸ Rehacer**, y el preajuste WorldPainter, **⌘Y**.

Ajustes ▸ Teclado enumera cada atajo en grupos —las herramientas como las agrupa el
panel Herramientas (Esculpir terreno, Pintar, Seleccionar, Decoración, Agua,
Subsuelo, Niveles, Navegar), Esculpir 3D, luego General, Mapa, Pinceles,
Vista 3D, Jugador—, dispuestos en tantas columnas como quepan en la ventana.

- Haz clic en el nombre de un grupo para plegarlo. **Buscar** encuentra una acción por su nombre,
  sus teclas o el nombre de su grupo, y abre todos los grupos mientras busca;
  **Solo con teclas** oculta las acciones que no tienen teclas. El nombre de cada grupo
  dice cuántas de sus acciones tienen teclas.
- Las teclas que comparten dos acciones allí donde ambas se escuchan aparecen en rojo, y el
  nombre del grupo lleva un ⚠: el puntero sobre las teclas nombra la otra acción.

- Haz clic en un atajo y pulsa las nuevas teclas. Una acción puede tener dos; el
  `+` junto a sus teclas añade una, un clic derecho quita una. Para lo que se mantiene pulsado
  (Mover el mapa, volar, caminar, añadir a una selección), los modificadores solos
  cuentan: pulsa Shift y suéltalo.
- Las teclas que ya tiene otra acción, allí donde ambas se escuchan, se consultan
  primero: **Sustituir** se las quita a esa acción, **Cancelar** deja ambas como
  estaban. W es Adelante tanto en la vista 3D como en Jugador, que nunca
  escuchan a la vez.
- **Partir de** las teclas de Massif o las de WorldPainter: con estas, ⌘Y rehace primero,
  y ⌘ con +, − y 0 amplía el mapa en lugar de la interfaz (⌃ con
  ellas cambia el tamaño de la interfaz en un Mac). Tus cambios
  se mantienen sobre el preajuste elegido; ↺ junto a una acción, o **Restablecer todo**, los
  deshace.
- **Exportar…** escribe todos los atajos en un archivo de combinaciones (JSON, igual en
  macOS, Windows y Linux: `Cmd` es ⌘ en un Mac y Ctrl en los demás);
  **Importar…** lee uno. Una acción que el archivo no nombra conserva las teclas
  del preajuste; un nombre que Massif no conoce se deja de lado.
- Los menús, también la barra de menús de macOS, muestran las teclas tal como están ahora.
- Mientras se escribe en un campo de texto, los atajos esperan, salvo los que llevan ⌘ (Ctrl)
  que no sirven para escribir: Nuevo, Abrir, Guardar, Guardar como, Exportar, Ajustes,
  Ayuda y el tamaño de la interfaz.
- El ratón conserva los suyos: la rueda y sus modificadores, los botones.

### De serie {#out-of-the-box}

| Entrada | Acción |
|---|---|
| Botón izquierdo / derecho | Aplicar la herramienta / su inversa (bajar, borrar, drenar…) |
| Alt + clic | Tomar lo que hay bajo el cursor: el terreno, o el bioma, la cubierta del suelo o la capa de objetos de la herramienta en mano (también en 3D) |
| Herramienta Cuentagotas (⌥Y), clic | Lo que hay bajo el cursor para pintar con ello, como el de WorldPainter: su terreno, su bioma o una capa, en una lista junto al puntero; se pinta con el elegido, con su herramienta en mano (si solo hay un terreno: se toma al instante). Shift + clic: el terreno, la altura y el agua a la vez, y vuelta a la herramienta anterior (también en 3D) |
| Rueda | Tamaño del pincel (Shift: de bloque en bloque) |
| Alt + rueda | Girar el pincel, como en WorldPainter, 5° por muesca (Shift: 1°); también ⌘ + rueda en un Mac, Ctrl + Shift + rueda en Windows y Linux |
| Ctrl + rueda, pellizcar | Ampliar o reducir el mapa |
| Botón central, Espacio + arrastrar | Mover el mapa |
| Inicio, Ver ▸ Ver todo el mapa, el botón junto al zoom | Todo el mapa a la vista (un mapa abierto se encuadra así por sí solo) |
| `−` `+` (también `=`) | Tamaño del pincel, una décima cada vez, los mismos pasos en ambos sentidos (Shift: un bloque) |
| `1` … `9`, `0` | Intensidad 10 % … 100 % |
| `[` `]` | Girar el pincel |
| `R` `L` | Girar la luz del mapa |
| ⌥H ⌥A ⌥S ⌥P ⌥R ⌥F ⌥Y | Altura, Aplanar, Suavizar, Pintar, Spray, Inundar, Cuentagotas |
| ⌘Z / ⇧⌘Z, ⌘S, ⌘O, ⌘N, ⌘E | Deshacer / rehacer, guardar, abrir, nuevo, exportar |
| ⌘A, ⌘D, ⇧⌘I | Seleccionar todo el mapa, deseleccionar, invertir la selección |
| ⌘+ (⌘=), ⌘−, ⌘0 | Interfaz más grande, más pequeña; volver a su tamaño (también ⌃ en un Mac) |
| Ctrl + Espacio | Llenar la ventana con la zona bajo el puntero |
| Shift o ⌘ (Ctrl) / Alt + arrastrar (herramientas de selección) | Añadir a la selección / quitar de ella (ambos: intersecar) |
| Clic derecho, Esc (herramientas de selección) | Borrar la selección |
| Esc | Cancelar el trazo o la selección que se está dibujando |

En la vista 3D:

| Entrada | Acción |
|---|---|
| Arrastrar con el izquierdo / con el derecho | Girar / mover la vista |
| Rueda, pellizcar | Acercarse / alejarse |
| W A S D o flechas, Q / E | Volar sobre el mapa, bajar / subir (Shift: más rápido) |
| Doble clic | Mirar al punto bajo el cursor |
| Botones de la cabecera | Mirar al centro de la vista del mapa; mostrar todo el mapa |
| El punto en el mapa 2D | Dónde está la vista 3D (el punto alrededor del que gira, o el jugador, rodeado por un anillo), con una cuña hacia donde mira; sigue a la vista en directo, y arrastrarlo mueve la vista 3D allí. Con la cuadrícula visible, un pequeño signo más tenue marca el origen del mundo, x 0, z 0 |
| En Esculpir 3D, con la herramienta del panel Herramientas | El izquierdo la usa donde apunta el cursor, el derecho la invierte; arrastrar con el central o Alt + arrastrar gira, Shift + arrastrar con el central mueve |
| **Jugador** de Esculpir 3D, cursor libre (el editor de Axiom) | Arrastrar con el izquierdo mira alrededor; el derecho usa la herramienta bajo el cursor (Alt: la invierte); el central toma el bloque; Ctrl (⌘) + izquierdo gira alrededor del punto, Ctrl + derecho mueve, Ctrl + central cambia el tamaño del pincel; la rueda ajusta la velocidad de vuelo |
| **Jugador** de Esculpir 3D, ratón capturado (un clic) | El ratón mira alrededor; el derecho usa la herramienta en la retícula, el izquierdo la invierte; Esc devuelve el ratón |
| **Jugador** de Esculpir 3D, teclas | W A S D caminan, Ctrl o W dos veces esprinta, Espacio salta (dos veces: vuela, sube), Shift o Q se agacha (volando: baja), G activa y desactiva Fantasma (vuela a través del suelo) |

### Moverse con suavidad {#moving-smoothly}

El mapa y la vista 3D están hechos para seguir a la mano:

- Una vista 3D que el espacio de trabajo ya no muestra (otro espacio de trabajo, o su zona
  dada a otro editor) deja de construir sus teselas al instante, y tras 20
  segundos fuera de la vista devuelve sus teselas y la memoria que ocupa en la
  tarjeta gráfica; mostrada de nuevo, las vuelve a construir. Abierta en un mapa grande,
  primero lo muestra entero de una vez a partir de lo que el mapa 2D ha leído de cada
  tesela (unas pocas columnas por tesela), y luego lee cada columna, primero las más cercanas;
  una parte aún no construida nunca se dibuja en negro. Sus hilos para las
  teselas son como mucho 16, por debajo de la prioridad de la interfaz en Windows.
- Un arrastre del mapa soltado en movimiento sigue deslizándose, frenando en
  un cuarto de segundo (cualquier clic lo detiene); los botones y teclas de zoom y
  **Ver todo el mapa** se deslizan hasta donde van en unos 150 ms, alrededor del
  centro de la vista, y llegan exactamente allí.
- En 3D, un giro o un movimiento soltado en movimiento continúa un momento, el vuelo
  con W A S D arranca y se detiene en una décima de segundo, y un doble clic y
  el *mirar a la vista del mapa* de la cabecera se deslizan hasta allí.
- Mientras la vista 3D se mueve se dibuja al 60 % de su tamaño en una pantalla
  Retina (80 % en otras) y se estira, y vuelve a ser nítida 150 ms después de que
  se detiene: trazar millones de píxeles por imagen era lo que hacía pesado el giro.
- Las imágenes del mapa se preparan unas pocas teselas cada vez, dentro de un presupuesto por
  imagen —5 ms mientras una vista se mueve, 12 ms si no, con las imágenes más toscas
  haciendo de sustitutas mientras tanto—, y mientras una vista se mueve, la vista 3D aplaza
  la construcción de sus teselas (una tesela puede tardar más que una imagen) hasta que se detiene.
  En un mapa de WorldPainter de 5,888 bloques de lado, a 60 imágenes por segundo en una
  pantalla Retina, ampliar el mapa pasó de 32 ms de trabajo por imagen a 6, y
  moverlo de 12 a 2.

**Ajustes ▸ Desarrollador** muestra las imágenes por segundo, el tiempo de cada imagen y
de su trabajo, en directo.

## Versiones nuevas {#new-versions}

Como mucho una vez al día, un momento después de arrancar y sin retrasarlo,
Massif pregunta a GitHub cuál es la última versión publicada de Massif. La petición
lleva la versión de Massif y nada más: nada sobre ti, tu ordenador
ni tus mapas. La respuesta se guarda un día en `update.json`, junto a
`startup.log`; sin conexión, o si GitHub no responde, Massif no dice nada.

Cuando la última versión publicada es más reciente que la que se está ejecutando, una pequeña píldora,
**Ha salido la 0.6.1**, aparece a la derecha de la barra superior, y una línea, **Ha salido Massif
0.6.1**, encima de **Ajustes** en la pantalla de inicio. Cualquiera de las dos abre las
notas de la versión: lo nuevo en cada versión desde la tuya. **Open the
release page** la abre en tu navegador, para descargar la nueva versión e
instalarla como instalaste esta; Massif nunca descarga ni instala nada
por sí mismo. **Omitir esta versión** deja de avisar de esa (de una más reciente
se vuelve a avisar), y **Más tarde** mantiene la píldora. **Ajustes ▸ Actualizaciones** desactiva
la comprobación, o vuelve a avisar de una versión omitida.

## En el Finder y el Explorador {#in-the-finder-and-explorer}

Un archivo `.massif` muestra su mapa como icono: Massif guarda una pequeña imagen del
mapa en el archivo, que el sistema lee sin abrir el mapa —como
hace la bifurcación de WorldPainter con los archivos `.world`—.

- **macOS**: la extensión de Vista Rápida que viene con la app
  (`tools/macos`) la dibuja, en el Finder y en Vista Rápida. Un doble clic
  en un `.massif` lo abre en Massif; Abrir con ▸ Massif importa un
  `.world` de WorldPainter.
- **Windows**: `MassifThumbnails.dll`, junto a `Massif.exe`
  (`crates/massif-thumbnails`), la dibuja en el Explorador. Massif la registra
  para el usuario actual cada vez que arranca (sin instalador, sin derechos de
  administrador), con los archivos `.massif` abriéndose en Massif con un doble clic; mover
  su carpeta y volver a arrancarlo traslada el registro.

Los mapas guardados antes de esto no tienen imagen hasta que se vuelven a guardar.

## Informar de un problema {#reporting-a-problem}

**Ayuda ▸ Informar de un problema…** crea un archivo `.zip` para enviarnos cuando Massif
se bloquea o va lento: en `#bug-reports` en el [Discord de Massif](https://discord.gg/2dP7xJb655), o con
una [incidencia en GitHub](https://github.com/M-U-C-K-A/Massif/issues). Massif no
envía nada: guardas el archivo donde quieras y lo envías tú. El
diálogo enlaza a ambos. Contiene:

![Ayuda ▸ Informar de un problema…: lo que adjunta](images/report-problem.png)

- `report.txt`: lo que pasó, con tus palabras si las escribes; la
  versión de Massif y el commit a partir del que se compiló; el sistema, el procesador y
  sus hilos, la memoria, la tarjeta gráfica, su API gráfica y su controlador,
  el tamaño y la escala de la ventana; los ajustes que cambian cómo dibuja Massif
  (tema, tipografía, escala de la interfaz, accesibilidad, memoria, un
  `WGPU_BACKEND` si está definido); el tamaño, las alturas y los niveles del mapa; y las
  cifras del panel Desarrollador durante el último minuto (imágenes por segundo, tiempos
  de imagen, memoria, procesador, lo que guarda Massif);
- `startup.log`, `startup.previous.log` y `graphics.txt` (ver más abajo);
- `last-minute.csv`: cada imagen del último minuto, con la memoria y
  el procesador;
- `map.massif`, el mapa tal como está ahora, solo si **Incluir el mapa** está activado.

El diálogo enumera cada archivo con su tamaño, y **Mostrar** abre cada uno tal como
se escribirá. Tu carpeta personal se escribe `~` en todos ellos, y los
nombres de la carpeta de cualquier otra cuenta se omiten. **Copiar resumen** pone
unas líneas en el portapapeles para un mensaje: la versión, el ordenador, la
tarjeta gráfica, cómo fue el último minuto y el último error del registro.

**Grabación de rendimiento** es para lo que va lento: **Empezar a grabar**, haz lo
que va lento y luego **Detener** en la píldora de arriba de la ventana (se detiene
sola a los diez minutos). El informe contiene entonces también `recording/`, los
archivos de una grabación de rendimiento (ver más abajo).

## Grabar el rendimiento {#recording-performance}

Cuando Massif da tirones, **Ayuda ▸ Grabar el rendimiento…** (también **Grabar…** en
**Ajustes ▸ Desarrollador**) lo graba para nosotros. **Empezar a grabar** y luego usa
Massif como cuando se ralentiza: mueve el mapa, esculpe, pinta, abre las vistas
que dan tirones. Un punto rojo y el tiempo grabado aparecen a la derecha de la barra
superior; haz clic en él, o en **Ayuda ▸ Detener la grabación de rendimiento**, para detenerla. La
grabación se guarda en tu escritorio como `Massif performance <date>.zip`, mostrada
en el Finder (el Explorador en Windows), para enviarla en `#bug-reports`. Se detiene
sola a los diez minutos, y cuesta demasiado poco como para notarse mientras se ejecuta.

Contiene:

- `summary.txt`: las imágenes, las más lentas y lo que se llevó su tiempo,
  en qué se fue el tiempo de la interfaz durante toda la grabación, el trabajo de los demás
  hilos, y por qué se dibujaron imágenes cuando no pasaba nada;
- `frames.csv`: cada imagen, su tiempo, cuánto tiempo mantuvo ocupada la interfaz
  y el trabajo propio de la app en ella, el tiempo de sus partes principales (el mapa 2D y
  sus teselas, las vistas 3D, el Diorama, el lado Render, los paneles,
  la disposición, la teselación, el dibujo, la espera a la pantalla), la memoria,
  el procesador, las teselas descodificadas, la memoria de la tarjeta gráfica, la herramienta en
  mano, la entrada, por qué se dibujó y las tareas en curso;
- `trace.json`: una línea de tiempo de cada parte de cada imagen en cada hilo,
  de Massif y de sus bibliotecas (egui, wgpu), con la entrada, la memoria y
  el procesador, para abrir en `chrome://tracing` o
  [ui.perfetto.dev](https://ui.perfetto.dev);
- `inputs.jsonl`: el puntero, las teclas y la herramienta en mano, imagen a
  imagen: lo que hiciste, para reproducirlo sobre el mismo mapa;
- `system.txt`: la versión de Massif, el ordenador, su tarjeta gráfica y
  su controlador, los ajustes que cambian cómo dibuja Massif (preajuste gráfico,
  imágenes por segundo), el tamaño y los niveles del mapa, lo que guarda Massif, los
  espacios de trabajo y sus zonas, incluidos los paneles flotantes;
- `layout.json`: los espacios de trabajo, para la reproducción.

Nunca el propio mapa, ni lo que escribes (solo cuántos caracteres), ni
dónde están tus archivos: la carpeta personal se escribe `~`.

La reproducción vuelve a reproducir una grabación sobre un mapa, fuera de pantalla, y cronometra sus imágenes
como lo hace el grabador (ver [desarrollo](development.md#performance)).

Después de que Massif se cierre sin guardar, el diálogo que ofrece restaurar tu
mapa también tiene **Informar del problema…**.

## Si Massif no arranca {#if-massif-does-not-start}

Massif anota cada paso de su arranque en un registro propio, con el
tiempo que llevó cada uno, la tarjeta gráfica que encontró y cualquier error o fallo, sin
enviar nada a ninguna parte:

| Sistema | Registro |
|---|---|
| Windows | `%LOCALAPPDATA%\Massif\startup.log` |
| macOS | `~/Library/Logs/Massif/startup.log` |
| Linux | `~/.local/state/massif/startup.log` |

El registro del arranque anterior se guarda a su lado como `startup.previous.log`, así que
volver a arrancar después de un arranque que se colgó no lo pierde. Si Massif vuelve a
arrancar, **Ayuda ▸ Informar de un problema…** pone ambos en un archivo para enviar, con el
ordenador y la tarjeta gráfica (ver más arriba); si no, envía los dos registros:
la última línea dice dónde se detuvo Massif.

Un arranque que falla antes de que aparezca la ventana lo dice en un cuadro de mensaje,
con dónde está el registro: ninguna tarjeta gráfica que DirectX 12, Vulkan u OpenGL
puedan usar, o un fallo (en un controlador gráfico, por ejemplo). En Windows, Massif no necesita
nada instalado aparte, ni siquiera el Visual C++ Redistributable: si
no muestra nada en absoluto y no escribe ningún `startup.log`, Windows no lo dejó
ejecutarse (un antivirus, o un zip no extraído del todo).

- Las primeras imágenes se siguen paso a paso hasta que una llega a la pantalla:
  la interfaz dispuesta, parte por parte (las crestas de la pantalla de inicio, su barra
  lateral, los ajustes del mapa nuevo), sus formas y texturas enviadas a la tarjeta gráfica,
  la imagen que da la ventana para dibujar en ella (`get_current_texture`), la imagen
  dibujada y presentada. Una imagen para la que la ventana no da imagen se anota
  con el motivo.
- Si Massif no puede arrancar (ninguna tarjeta gráfica que pueda usar, un controlador que
  se niega), o se detiene por un error, un mensaje lo dice y dónde está el registro. En
  Windows, un fallo, en un controlador gráfico por ejemplo, se anota con su
  excepción y el archivo del que vino.
- La ventana permanece oculta hasta que se dibuja su primera imagen, para que no
  destelle en blanco; en Windows se muestra antes, ya que dibujar en una ventana
  nunca mostrada es lo que peor llevan algunos controladores.
- Cuando el arranque se queda 12 segundos en un paso de la tarjeta gráfica (abrirla,
  tomar las formas y texturas de la imagen, dar la imagen de la ventana,
  presentarla), el controlador gráfico está atascado: la API gráfica con la que Massif
  dibujaba se aparta en este ordenador, y los siguientes arranques dibujan con
  otra —en Windows, DirectX 12 después de Vulkan, luego OpenGL—. En Windows, un
  mensaje ofrece volver a arrancar con ella enseguida. Un arranque que murió
  sin decir nada en uno de esos pasos lo detecta el siguiente, que aparta su API
  de la misma manera. Las API apartadas se enumeran en `graphics.txt`
  junto al registro: borra el archivo para que Massif las vuelva a probar (tras una
  actualización del controlador, por ejemplo).
- Un arranque lento en su propio trabajo (disponer la interfaz, por ejemplo) solo
  se anota en el registro, con la parte en la que está: otra API gráfica
  no lo ayudaría. Las imágenes de la pantalla de inicio, la vista previa del mapa nuevo
  y las fechas de los mapas recientes se preparan en hilos propios, y los
  pinceles y las texturas del juego se cargan en hilos reservados para ellos, para que la
  primera imagen no espere a nada de eso. Massif 0.5.1 apartaba todas las API cuando su
  primera imagen se retrasaba por ellas; esas líneas de `graphics.txt` (terminan
  con "the first frame did not come") se eliminan, y las API se vuelven a probar.
- La ventana de Massif sigue respondiendo mientras arranca: nada de lo que hace en su
  camino espera al disco, a la red ni al Explorador. El registro lo escribe un
  hilo propio, la carpeta de las copias guardadas mientras trabajas se lee en
  segundo plano (la oferta de restaurar una llega en cuanto se ha leído), los
  tipos de archivo `.massif` se registran en paralelo al arranque, y el trabajo de la
  pantalla de inicio y de las cargas se ejecuta por debajo de la prioridad de la ventana, para que un
  ordenador con pocos núcleos siga dibujándola. La creación de la app se
  anota parte por parte, con el tiempo que llevó cada una.
- Mientras Massif se ejecuta, una imagen que lo mantiene ocupado más de cinco
  segundos (cuando Windows diría que la ventana «no responde») se anota
  en el registro, con dónde está Massif; en Windows, el código en el que está, por archivo
  y posición (`massif.exe+0x…`, o el archivo de un controlador). Se vuelve a anotar
  a los 15 segundos, al minuto y a los tres, y, una vez que la ventana vuelve a responder,
  cuánto tardó.
- Massif dibuja con Vulkan, DirectX 12 u OpenGL en Windows, Metal en macOS,
  y Vulkan u OpenGL en Linux. Actualizar el controlador gráfico suele ayudar.
  Para elegir uno, define `WGPU_BACKEND` como `dx12`, `vulkan` o `gl` allí donde
  se arranca Massif; `WGPU_POWER_PREF=low` elige los gráficos integrados
  de un portátil en lugar de la tarjeta dedicada. En Windows, escribe `cmd` en
  la barra de direcciones de la carpeta de Massif y luego, en la ventana que se abre:

  ```
  set WGPU_BACKEND=dx12
  Massif.exe
  ```

  Massif arrancado después desde el Explorador no lo ve. El registro dice
  qué API se le pidió.
