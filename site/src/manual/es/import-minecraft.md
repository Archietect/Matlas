<!-- source: 074669a6053ab517c8d772a6c58355db2a3a204b -->
# Importar un mundo de Minecraft {#importing-a-minecraft-world}

**Archivo ▸ Importar mundo de Minecraft…** (o **Importar un mundo de Minecraft…** en la pantalla de inicio) convierte un mundo de Minecraft Java en un mapa de Massif, como hace *Import ▸ Existing Minecraft map* de WorldPainter. Elige la carpeta del mundo (la que contiene `level.dat` y `region/`). También puedes soltar en la ventana la carpeta, su `level.dat` o uno de sus archivos de región (`r.X.Z.mca`). El mundo solo se lee: guarda tu trabajo como `.massif`.

Se lee cada formato de chunk que Massif exporta: de 1.18 a 26.x (incluida la estructura `dimensions/` de 26.1 y las claves `id`/`properties` de 26.3), de 1.13 a 1.17, y los bloques numerados de 1.12 y anteriores. Se leen los chunks comprimidos con gzip, zlib, LZ4 o sin comprimir, y los chunks demasiado grandes para su archivo de región (`c.X.Z.mcc`).

## El diálogo {#the-dialog}

- **Dimensión**: el Mundo superior, el Nether o el End, los que tenga el mundo.
- **Zona**: **El mundo entero**, o **Dibujada en el mapa**: el mapa muestra cada chunk que contienen los archivos de región del mundo; arrastra sobre él para dibujar la zona, o haz clic para elegir una región (512 × 512 bloques). La línea de debajo dice cuántos chunks y qué bloques.
- **Alturas**: el bloque más bajo y el más alto que se conservan (al principio, las alturas propias de la dimensión). Un mundo construido más alto o más profundo que los −64 a 320 del juego lo indica en el `dimension_type` de un paquete de datos (como hacen las exportaciones de Massif y la mayoría de los paquetes de mundos altos, como carpeta o `.zip` en su carpeta `datapacks`) o en su `level.dat`: Massif lo lee, los paquetes que el mundo tiene activados en su orden y no los que tiene desactivados, y conserva los límites de construcción del mundo, hasta −2032 y 2032, para que entren sus montañas por encima de 320 y sus profundidades por debajo de −64.
- **Sobre el suelo**: qué pasa con lo que hay sobre la tierra.
  - **Mantener**: los edificios, los árboles, los salientes y todo lo demás sobre el suelo se conservan bloque a bloque, con sus estados, como chunks esculpidos (como los que hace Esculpir 3D): exportados de nuevo, vuelven sin cambios. Cada bloque recibe un terreno propio en el grupo **Imported blocks**.
  - **Árboles como capas**: cada tipo de árbol (roble, abeto, los árboles de un mod…) se convierte en una capa de objetos hecha de hasta doce de los propios árboles del mundo, recortados de él, pintada donde crecía ese tipo con la densidad con que crecía; los edificios se dejan fuera.
  - **Descartarlo**: solo entra la tierra.
- **Plantas, nieve y alfombras como cubiertas del suelo**: una planta, una pila de caña de azúcar, pasto marino o algas, nieve, una alfombra o un bloque de capas de un mod que crece sobre el suelo se convierte en una cubierta del suelo de ese bloque a densidad completa (la nieve de una capa de grosor es Escarcha), así que vuelve donde estaba. Las cubiertas de bloques de capas pueden convertirse luego en suelo en el informe de importación, como con los mundos de WorldPainter.
- **Suelo de bloques mezclados como terrenos que los mezclan**: donde el suelo de un chunk mezcla varios bloques (piedra y andesita, los suelos tramados de Conquest), se convierten en un terreno que los mezcla según sus proporciones (o el terreno del mapa que ya los mezcla) en lugar de un terreno por bloque. Al exportar de nuevo, la mezcla se dibuja otra vez, así que los bloques no quedan donde estaban.
- **Biomas**: se leen por columna, en la superficie (las celdas de bioma de 4×4×4 de 1.18 y posteriores, las columnas de los mundos antiguos). El bioma de un mod o de un paquete de datos conserva su id.
- **Caves and the underground, as sculpted chunks**: las cuevas, los acuíferos, las menas y todo lo demás bajo el suelo también se conservan. Requiere mucha memoria en un mundo grande.

## En qué se convierte cada columna {#what-each-column-becomes}

- **Altura**: la parte superior de su suelo, el bloque más alto que es tierra (piedra, tierra, arena, el suelo de un mod…), bajo lo que crece o se alza sobre él. En el Nether se salta el techo.
- **Terreno**: el bloque de encima del suelo. Un bloque que los terrenos del mapa ya tienen encima (hierba, arena, piedra…) toma ese terreno; cualquier otro recibe un terreno propio en el grupo **Importado**, con el bloque encontrado debajo como segunda capa. Los bloques de un mod conservan sus ids.
- **Agua y lava**: el agua que descansa sobre el suelo, hasta su nivel; el agua helada es agua bajo Escarcha; la lava es agua bajo la cubierta Lava.

## El informe de importación {#the-import-report}

Cuando termina la importación, el informe dice qué ha entrado (los chunks, las alturas, cuánto ha tardado), los terrenos que ha creado, las cubiertas del suelo y las capas de objetos, lo que ha conservado como chunks esculpidos y los bloques que ha dejado fuera con sus recuentos. Los chunks que el juego no había terminado de generar (en el borde del mundo) se saltan y se cuentan.

## Mundos grandes {#large-worlds}

Las regiones se leen en paralelo en todos los núcleos, cada una convertida en sus teselas en cuanto se lee y empaquetada enseguida, así que la memoria se mantiene estable con **Descartarlo** o **Árboles como capas**; con **Mantener**, los chunks esculpidos de lo que hay sobre el suelo se quedan en memoria. La importación muestra su progreso y se puede cancelar.

Un mapa contiene como máximo 80,000 chunks esculpidos (unos 80 millones de bloques de edificios y árboles): en un mundo más grande, **Mantener** conserva lo que hay sobre los primeros chunks leídos y deja fuera el resto, como dice el informe. Dibuja una zona más pequeña para conservarlo todo, o toma los árboles como capas; el diálogo elige **Árboles como capas** al principio para un mundo de más de 60,000 chunks.

Medido en un Mac con chip de la serie M, con el mundo en un SSD externo:

| Mundo | Chunks | Sobre el suelo | Tiempo | Memoria máxima |
|---|---|---|---|---|
| 1.21.11, supervivencia | 26,831 | Descartarlo | 2.4 s | 218 MB |
| 1.21.11, supervivencia | 26,831 | Árboles como capas | 2.7 s | 305 MB |
| 1.21.11, supervivencia, con un pueblo | 26,831 | Mantener (3.6 millones de bloques) | 2.6 s | 658 MB |
| 1.21.11, unos 8,200 × 8,200 bloques | 264,081 | Descartarlo | 28.8 s | 331 MB |
| 1.21.11, unos 8,200 × 8,200 bloques | 264,081 | Mantener (16.8 millones de bloques, con tope) | 32.8 s | 2.1 GB |

## Exportado de nuevo {#exported-again}

Un mapa importado y exportado de nuevo devuelve las mismas alturas, bloques superiores, agua y biomas, y con **Mantener** los mismos bloques sobre el suelo, estado por estado, para cada versión desde 1.13. Antes de 1.13 la exportación escribe los bloques por sus números sin sus estados (hacia dónde miran las escaleras, la mitad superior de las plantas altas), como para cualquier mapa. El propio juego confirma los bloques superiores, el agua y los biomas de la exportación (`tools/minecraft_check.py`); un bioma puede diferir en el borde de una celda de 4 × 4, ya que la exportación escribe un bioma por celda.
