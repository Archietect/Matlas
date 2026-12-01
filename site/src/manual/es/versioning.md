<!-- source: 95c4bc354e6785ed402fd6aaef236a49baae7c5a -->
# Trabajar juntos en un mapa (beta) {#working-on-one-map-together-beta}

Varias personas pueden trabajar en el mismo mapa y juntar su trabajo, como
los programadores juntan su código: una persona, el **propietario**, conserva el mapa; las
demás, los **colaboradores**, parten de una versión de él, trabajan en su propia
copia y devuelven sus cambios en un archivo pequeño. El propietario ve en el mapa
lo que cambia cada contribución, la acepta o la rechaza zona por zona, y
resuelve los lugares donde ambos cambiaron el mismo terreno. Nada cambia en el
mapa hasta que el propietario aplica lo que aceptó, y aplicarlo es un paso que se puede
deshacer y una nueva versión, así que el mapa siempre puede volver atrás.

La misma revisión sirve para traer de vuelta una **zona editada en otra herramienta**: una parte del
mapa enviada a World Machine o a Gaea como mapa de alturas y máscaras, y devuelta
a su sitio.

Todo ocurre en el panel **Versiones** (en Mundo, en la lista de editores de un
área). Esto es una beta: los archivos y los pasos aún pueden cambiar
antes de Massif 1.1.

## Versiones {#versions}

Los puntos de guardado de un mapa son sus **versiones** (consulta [Puntos de guardado](guide.md#save-points)).
Cada versión conoce la versión de la que se hizo, quién la hizo y cuándo, para
que las copias de un mapa enviadas a otras personas se puedan distinguir y volver a
juntar. La primera versión da al mapa un identificador propio, el mismo en
todas sus copias. Los puntos de guardado hechos con Massif 0.6 a 1.0 se convierten en versiones
cuando se abre su mapa: cada uno se apoya en el anterior.

El panel Versiones dibuja las versiones como una **línea de tiempo**, la más reciente arriba:
la línea propia del mapa a la izquierda, un carril en el color de acento por cada rama, una
curva donde una rama sale de una versión y donde se vuelve a fusionar, un anillo
en una fusión. Cada versión dice quién la hizo y cuándo; **Actual** marca
aquella sobre la que está el mapa (la última hecha o restaurada), y el nombre de su rama
la rama en la que está. Haz clic en una versión para ver su imagen y lo que puedes hacer con
ella: **Restaurar**, **Comparar**, **Abrir como copia**, **Abrir en solo lectura**,
**Renombrar…**, **Eliminar…**.

El botón **Versiones**, a la derecha de la barra superior, nombra la versión sobre la que
está el mapa (con su rama) y abre el panel; un punto en él indica que
una contribución espera en la carpeta compartida del mapa o está en revisión.

Un mapa que aún no tiene versión muestra de qué va trabajar juntos, con
**Crear una versión** (su primera versión), **Importar una contribución…** y
**Exportar una zona…**.

## Una zona a través de otra herramienta {#a-zone-through-another-tool}

1. **Archivo ▸ Exportar región…** (o **Exportar una zona…** en el panel Versiones)
   escribe una parte del mapa como imágenes: el mapa de alturas y una imagen por cada
   terreno y capa que haya allí (consulta [Importar máscara](guide.md#import-mask)).
   Con **Revisarla cuando vuelva** activado, como está salvo que lo desactives,
   Massif también guarda una versión del mapa tal como está (si cambió desde su
   última versión) y escribe `zone.json` junto a las imágenes: qué mapa, qué
   versión, qué bloques.
2. Edita las imágenes en la otra herramienta: erosión en World Machine, una máscara de
   roca o de árboles redibujada, conservando sus nombres y su tamaño.
3. Tráelas de vuelta con **Importar una contribución…** en el panel Versiones
   (elige el `zone.json`, o cualquier archivo de la carpeta), o con
   **Editar ▸ Importar máscara…** y las imágenes. El diálogo muestra las imágenes como
   lo hace Importar máscara, con **Revisarla como una contribución** activado: **Revisar…**
   las pinta sobre la versión de la que salió la zona, no sobre el mapa, y
   compara el resultado con esa versión.
4. Se abre la revisión (ver más abajo). Lo que la otra herramienta no cambió vuelve
   a través de un mapa de alturas de 16 bits que se desvía como mucho un pelo; esas teselas se
   dejan fuera, para que solo se muestre el terreno que de verdad cambió.

Sin `zone.json`, o con la revisión desactivada, Importar máscara pinta las
imágenes sobre el mapa de inmediato, como un paso que se puede deshacer.

## Una región del mapa para otra persona {#a-region-of-the-map-for-someone-else}

La forma más sencilla de trabajar con otros en un mapa grande no necesita una lista
de versiones compartida ni un formato de archivo adicional: envía a cada persona la parte en la que trabaja,
como un mapa propio.

1. **Archivo ▸ Exportar región…**, **Mapa de Massif** (en lugar de Imágenes): la selección (o el
   mapa entero, o los bloques que escribas) y un **Borde** de teselas de 128 bloques
   a su alrededor (1 por defecto) se escriben como un `.massif` propio, en
   sus coordenadas, con los terrenos, las capas, los objetos, los ajustes y las
   versiones del mapa, recortados a esas teselas. Massif guarda una versión del mapa tal como está
   (si cambió desde la última): el trabajo se compara con ella cuando
   vuelve. Una región de 1.000 × 1.000 bloques con su borde son 81
   teselas, unos pocos megabytes.
2. El colaborador la abre como cualquier mapa (Archivo ▸ Abrir…), trabaja en ella, añade
   terrenos, capas u objetos propios, la guarda y devuelve el
   archivo. Su trabajo nunca se exporta a Minecraft para esto: el archivo contiene
   todos los cambios que el mapa puede guardar.
3. El propietario elige **Archivo ▸ Fusionar mapa Massif…** y el archivo. La revisión
   se abre en el panel Versiones (ver más abajo), con **The map shows: Antes /
   Después**: Después dibuja el terreno del colaborador sobre las teselas que
   traería, cada una con un contorno del color de lo que es (verde nueva, el acento
   cambiada, rojo en conflicto donde el propietario cambió la misma tesela desde
   que salió la región). **Aplicar** fusiona lo aceptado como un paso que se puede
   deshacer y una versión, **Merged from** el archivo.

Solo vuelven las teselas propias de la región: las teselas de fuera se dejan como
están, aunque el archivo de la región no tenga ninguna de ellas. El borde está ahí para
ver lo que rodea el trabajo y para unir el terreno con él; las teselas del
borde que quedaron como estaban no son cambios.

**Fusionar mapa Massif…** acepta cualquier `.massif`:

- una región del mapa, como arriba;
- una copia entera del mapa en la que alguien trabajó: sus cambios desde la versión más
  reciente que tienen ambos mapas, cada tesela, como una contribución;
- otro mapa, hecho aparte: las teselas donde difiere del mapa tal como
  está, ninguna en conflicto, y ninguna quitada.

Los nuevos terrenos, biomas, cubiertas del suelo, capas y objetos del mapa fusionado
entran en el mapa con las teselas que los usan (si hay uno con el mismo nombre, se usa el del
mapa); su paleta y sus ajustes se enumeran aparte, cada uno con un interruptor.

## Contribuciones desde otras copias {#contributions-from-other-copies}

Un colaborador abre el mapa (una copia del archivo del propietario, con sus versiones),
trabaja en él y hace sus propias versiones. Después, **Export my changes…**
(**Send my changes…** con una carpeta compartida) escribe un `.massifpatch`: las
teselas cambiadas desde una versión que elige (por defecto la última que hizo otra
persona), cada una con lo que era en esa versión, los chunks esculpidos sobre
ellas, los ajustes cambiados, los terrenos y capas que usan, un nombre y un
mensaje. En un mapa real de 5.888 × 5.888 bloques hecho en WorldPainter (un
archivo de 22,6 MB), remodelar 1.000 × 1.000 bloques cambió 96 teselas: una
contribución de 2,0 MB, escrita en 7 ms, leída y clasificada en 9 ms.

El propietario la trae con **Importar una contribución…**. Una contribución para
otro mapa se rechaza. Los terrenos, biomas, cubiertas del suelo y capas que el
colaborador añadió se añaden al mapa; si hay uno con el mismo nombre, se usa el del mapa.

## La revisión {#the-review}

El panel muestra la contribución (quién, la versión de la que parte —**En
este mapa** cuando el mapa la tiene—, cuántas teselas, el mensaje) y sus
**zonas**: las teselas cambiadas que se tocan entre sí, numeradas desde el norte.
Sobre el mapa 2D, sus teselas se dibujan en color:

- verde: **nueva**, donde el mapa no tenía nada;
- el acento: **cambiada**, solo por el colaborador, desde la versión de la que
  partió;
- rojo: **en conflicto**, cambiada tanto por el colaborador como en el mapa
  desde entonces.

Haz clic en una zona de la lista para verla en el mapa. **Aceptar** o **Rechazar** una
zona; **Aceptar todo lo que no tiene conflicto** acepta todas las zonas sin conflicto.
**Deshacer**, junto a una zona, anula la elección. **Resolver…** abre una zona en
conflicto: tres imágenes, las teselas del mapa (**La mía**), las de la contribución
(**La suya**) y el resultado, y **Mantener**: La mía, La suya o **Tesela a tesela**,
una elección por cada tesela en conflicto. Las demás teselas de la zona, cambiadas solo por el
colaborador, también se toman salvo que lo desactives.

Los ajustes del mapa que cambia la contribución (nivel del mar, semilla, minerales,
degradados…) se enumeran aparte, cada uno con su valor antiguo y el nuevo y un interruptor:
un ajuste solo cambia si se activa.

**Aplicar** fusiona lo aceptado como un paso que se puede deshacer, y luego crea una
versión: **Merged: mensaje** (con dos padres, la versión del mapa y la del
colaborador), o **Zona traída de vuelta**. Si el mapa cambió durante la
revisión, lo aceptado se vuelve a clasificar primero, y la revisión muestra
los nuevos conflictos. **Cancelar** o **Cerrar** deja el mapa como está.

## Una carpeta compartida {#a-shared-folder}

Una carpeta compartida con Google Drive, Dropbox, iCloud o una copia de trabajo de Git puede
contener el mapa y sus contribuciones, para que nadie tenga que enviar archivos a mano:

1. El propietario elige la carpeta con **Carpeta compartida ▸ Elegir…** y
   con **Publicar** pone el mapa en ella: el mapa, con sus versiones, en la versión
   sobre la que está (o en una nueva, **Publicado**, si cambió desde entonces).
2. Un colaborador abre el mapa desde la carpeta (Archivo ▸ Abrir…). Massif conoce
   la carpeta; su trabajo se guarda como un mapa propio, nunca sobre el del
   propietario, y las versiones que hace van a una rama con su nombre (el
   nombre con el que firma sus contribuciones).
   **Send my changes…** pone su contribución en la carpeta.
3. El propietario ve las contribuciones que esperan en la sección Compartir del panel,
   con **Revisar** y **Apartar**. Una contribución fusionada o apartada
   deja de esperar; se queda en la carpeta.

Cada archivo de la carpeta tiene un solo escritor: el propietario escribe `depot.json` y
el mapa, los colaboradores solo añaden archivos a `contributions/`, y una contribución
nunca se reescribe. Un servicio de sincronización nunca tiene que elegir entre dos versiones de un mismo archivo.
Con Git, guarda el archivo `.massif` en Git LFS: es grande, y
Git no puede juntar dos de ellos.

```text
Alpes/                    the shared folder
  depot.json              the map, its owner, the version published, the contributions merged
  Alpes.massif            the map as published
  contributions/
    Jack 3f9a12c0.massifpatch
```

## Los archivos {#the-files}

- **`.massifpatch`**: una contribución, en el contenedor del archivo
  `.massif`: las teselas cambiadas (cada una distinta una sola vez), un manifiesto (mapa,
  versión, autor, mensaje, ajustes), el registro al que remiten sus números y
  los chunks esculpidos. Un archivo dañado o falsificado se rechaza entero.
- **`zone.json`**: junto a las imágenes de una región, el mapa, la versión, la
  dimensión y los bloques de los que se tomó.
- **`depot.json`**: en una carpeta compartida.

Cada tesela se reconoce por su **huella**, 128 bits del hash BLAKE3 de
sus bytes comprimidos: una contribución registra, para cada tesela que cambia, la
huella de lo que era. Si la tesela del propietario aún tiene esa huella,
solo la cambió el colaborador; si no, la cambiaron ambos. Las huellas se calculan
cuando hacen falta, nunca se guardan: las de todas las teselas de un mapa de 16.384 ×
16.384 bloques (16.384 teselas, 105 MB) tardan 0,014 s en un M4 (0,13 s de
procesador).

Las cifras de arriba proceden de
`cargo test --release -p massif-format --test patch_perf -- --ignored --nocapture`
(`MASSIF_PATCH_WORLD` nombra el `.massif` de un mapa real).

## Límites de la beta {#limits-of-the-beta}

- Un solo propietario fusiona; los colaboradores no fusionan el trabajo de los demás.
- Un conflicto se resuelve por teselas enteras (128 × 128 bloques): la mía, la suya o
  tesela a tesela. La mezcla en las costuras, y unir las columnas que cada lado
  cambió dentro de una tesela, llegarán más adelante; una costura se puede suavizar con un pincel.
- Volver a ejecutar el grafo de terreno cambia todas las teselas: una contribución debería
  llevar cambios hechos a mano.
- Los colaboradores necesitan esta versión de Massif o una posterior.
