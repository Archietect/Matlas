<!-- source: 20640fa4d89d5915709821e940af5d59f3c76a3a -->
# Desarrollo {#development}

[← Volver al README](../README.md)

Cómo compilar Massif, sus pruebas y cómo comprobar una exportación en el propio juego. Los
crates se enumeran en el [README](../README.md#project-layout).

## Compilar {#building}

Massif necesita una cadena de herramientas de Rust. La versión exacta está fijada en
`rust-toolchain.toml` y `rustup` la instala automáticamente.

```bash
cargo run --release -p massif-app
```

En un Mac, `tools/install-macos.sh` lo compila e instala **Massif.app** en
Aplicaciones (o en la carpeta indicada), para abrirla como cualquier otra app; vuelve a ejecutarlo
después de traer cambios para actualizarla.

## Pruebas {#testing}

```bash
cargo test --workspace
```

Dos variables de entorno activan las pruebas más pesadas:

- `MASSIF_SNAPSHOT_DIR=<folder>` renderiza fuera de pantalla toda la ventana (con
  egui_kittest y wgpu), el mapa, la vista 3D, los paneles de pinceles, los
  diálogos, el grafo de terreno y su vista (una luna con cráteres, un cañón
  desértico, picos nevados bajo las nubes, cada plantilla) y los bloques reales en archivos PNG de esa carpeta, y
  maneja el editor con trazos de ratón simulados, escultura 3D, división de
  zonas, conversión de un grafo de terreno al mapa y pintura de un bloque
  real. Los bloques
  reales solo se prueban cuando se encuentra una instalación de Minecraft.
- `MASSIF_WORLD_SAMPLES=<file.world>` además importa un mundo real de WorldPainter
  a través del editor, lo renderiza entero en la vista 3D y mide lo que
  cuesta.
- `MASSIF_RIVER_WORLD=<world.massif>` (con `MASSIF_SNAPSHOT_DIR`) ejecuta los
  ríos en un mapa real como lo hace un usuario —la plantilla Ríos en este mapa,
  un río trazado desde las montañas hasta el mar, otro soltado en un manantial— y
  los renderiza desde arriba y en 3D.
- `MASSIF_CONQUEST_DIR=<instance>` lee Conquest Reforged desde su propia
  instancia (o la mejor de una carpeta de instancias, como la carpeta
  `Instances` de CurseForge): cada bloque con sus texturas, sus estados girados y
  reflejados frente a su lista para WorldPainter, una exportación para 1.20.1 releída
  y comprobada frente a cada estado que registra el juego, y la app
  de principio a fin (`Use` en el panel Bloques, un mapa pintado, las elecciones
  de la exportación). `MASSIF_CONQUEST_WORLD=<folder>` conserva ese mapa y su mundo;
  `MASSIF_CONQUEST_CHECK=<world>` comprueba de la misma manera otro mundo exportado;
  `MASSIF_CONQUEST_JAR=<jar>` renderiza el pincel de degradado con sus
  bloques.
- `MASSIF_INSTANCES_DIR=<folder>`: en las pruebas, las instancias que ofrece el panel Bloques
  son solo las de esta carpeta (si no, las de `MASSIF_CONQUEST_DIR`), nunca
  lo que tenga instalado el ordenador que ejecuta las pruebas.
- Los perfiles de mods (`crates/massif-core/assets/mods/<namespace>/`, ver su
  README) son datos: el nombre de un mod, la versión del juego para la que está hecho y
  una paleta opcional. `build.rs` empaqueta cada carpeta que encuentra; ningún mod se
  nombra en el código fuera de las pruebas.
- `MASSIF_MOD_JARS=<jar;jar…>` lee los jar de mods sobre la versión del juego
  para la que está hecho cada uno: cada archivo de bloque da un bloque, casi todos con sus
  texturas, e imprime cuántos se muestran al principio y el recuento de cada familia.
- `MASSIF_VANILLA_WORLDS=<folder>` compara el level.dat de Massif con los
  que el propio juego guardó allí (una carpeta saves, una instancia, una carpeta de
  instancias, o `auto` para la del launcher oficial y todas las instancias).
  Estas leen el juego del propio jugador, así que solo se ejecutan cuando se piden.
- `MASSIF_GRAPH_BUILD=<samples>` cronometra una compilación completa del grafo inicial
  (ejecútalo con `--release`), y con `MASSIF_GRAPH_APPLY=1` su escritura en
  un mapa de otros tantos bloques; `MASSIF_GRAPH_TEMPLATE=<word>` cronometra en su lugar una plantilla
  (`floating`, `karst`…).

## Rendimiento {#performance}

El grabador de rendimiento (`crates/massif-app/src/perf.rs`) recoge los ámbitos
del crate `profiling`: los de egui, eframe y wgpu, y los de Massif
(`profiling::scope!("map view")`; `massif-core` también tiene algunos). Massif activa
su backend `profile-with-tracing` e instala al arrancar un pequeño suscriptor de `tracing`
que responde «ahora no» a cada ámbito hasta que hay una grabación
en curso (una carga atómica por ámbito; `scopes_cost_nothing_while_off` comprueba que
se queda por debajo de 200 ns). Un ámbito nuevo de Massif aparece solo en las grabaciones;
dale un nombre corto, y uno de `Recording::COLUMNS` si debe tener una
columna en `frames.csv`.

Dos pruebas manejan toda la app fuera de pantalla con el grabador activado (ejecútalas con
`--release -- --nocapture`):

- `MASSIF_PROFILE=1 cargo test --release -p massif-app profile_a_session`: un
  mapa (`MASSIF_MOVE_WORLD=<.massif>`, si no, uno de `MASSIF_PROFILE_TILES`²
  teselas, 32 por defecto: 4,096 bloques de lado) en el espacio de trabajo Disposición con un
  Diorama y una Vista 3D flotante; luego quieto, desplazado, ampliado, un pincel grande
  (`MASSIF_PROFILE_RADIUS`, 100 bloques) subiendo y después pintando, una
  imagen de referencia de 4,096 × 3,072 añadida y arrastrada. Cada etapa imprime sus
  imágenes, su tiempo de procesador y en qué se fue el tiempo de la interfaz;
  `MASSIF_PROFILE_STAGES=raise,paint` graba solo esas,
  `MASSIF_PROFILE_PLAIN=1` deja el espacio de trabajo como está, y
  `MASSIF_PROFILE_OUT=<folder>` guarda la grabación de cada etapa como zip.
- `MASSIF_REPLAY=<recording .zip or folder> MASSIF_REPLAY_MAP=<.massif>
  cargo test --release -p massif-app replay_a_recording`: la grabación de un usuario
  reproducida sobre un mapa, en sus espacios de trabajo, tamaño de ventana y píxeles
  por punto, imagen a imagen, con su entrada y la herramienta en mano; las imágenes se
  cronometran como las cronometra el grabador. Las ventanas propias de los paneles flotantes se dibujan
  ahí dentro de la ventana, y solo se reproduce la entrada de la ventana principal.

La máquina es compartida: compara el tiempo de procesador, el mejor de varias ejecuciones, y
ejecuta los binarios de antes y de después de un cambio uno tras otro.

## En el propio juego {#in-the-game-itself}

`tools/minecraft_check.py` comprueba una exportación en Minecraft: exporta un
mundo para una versión, arranca sobre él el propio servidor de esa versión sin
ventana (el juego instalado en el ordenador: su jar de cliente, sus bibliotecas y
Java), y hace que el juego confirme, columna por columna, lo que
`massif-cli probe` dice que se escribió allí —el bloque superior, el agua encima,
el bioma—; después informa de lo que coincide, lo que no y cualquier error que el
juego registró al leer los chunks. Ejecutar un servidor implica aceptar el
EULA de Mojang: solo arranca uno con `--accept-eula`.

```bash
tools/minecraft_check.py --world my.massif --version 1.21.11 --minecraft "<game folder>" --accept-eula
```

### Chunks en el formato propio de cada versión {#chunks-in-each-versions-own-format}

Desde 1.18.2, cada chunk lleva la versión de datos de la versión para la que
se exporta, y solo contiene bloques y biomas que esa versión tiene, con sus
nombres (`massif_anvil::version`: `blocks.txt` fecha cada bloque desde 1.18.2
hasta 26.3, leído de `assets/minecraft/blockstates` en los jar de cliente y de las
páginas de versiones de la wiki; los cambios de nombre vienen de los data fixers del juego). El juego
carga entonces los chunks sin actualizarlos. Para listar los bloques o biomas
de una versión instalada:

```bash
unzip -Z1 "<versions folder>/1.21.11/1.21.11.jar" 'assets/minecraft/blockstates/*' | sed 's#.*/##;s#\.json##'
```

`chunks_are_each_versions_own` (en `crates/massif-anvil/tests/export.rs`)
exporta un mapa de bloques y biomas añadidos o renombrados desde 1.18.2 para cada
versión de 1.18.2 a 26.3, relee cada chunk con `fastnbt` y
`fastanvil`, y comprueba su versión de datos, su estado, sus claves, y que cada bloque
y bioma sea uno que la versión tiene, tal como ella lo nombra.

`level.dat` y los datos guardados también son los propios de la versión
(`massif_anvil::level_dat`): lo que cambió desde 1.18.2 se leyó de los
data fixers del juego en el jar de 26.3, que convierten un mundo antiguo en uno más
reciente y por eso dicen exactamente lo que escribe cada versión (`LegacyWorldBorderFix`,
`WorldSpawnDataFix`, `WorldBorderWarningTimeFix`, `LevelDatDifficultyFix`,
`DayTimeToClockFix`, `LevelDatToSavedDataFileFix`,
`DimensionStorageFileFix`), y de sus codecs. Desde 26.1 el jar no está
ofuscado, así que los nombres se leen tal cual en los pools de constantes de sus clases;
`javap` de Java 8 no puede leerlos, un pequeño script sobre los archivos de clase
sí. `each_version_gets_its_own_level_dat` comprueba campo a campo cada versión de 1.19 a
26.3, y `older_versions_keep_their_bytes` que
`level.dat` hasta 1.18.2 sigue siendo lo que escribía Massif 0.6. 26.3 también renombró
las claves de un estado de bloque en las paletas de los chunks (`id` y `properties`,
`BlockStateFieldNamesFix`), que da `Target::state_keys`.

Para comprobar uno en el juego a mano:

1. Exporta un mapa para la versión (uno pequeño, o **Exportación de prueba**), con
   árboles de cerezo o de roble pálido, hierba baja y un cerezal.
2. Abre el mundo en esa versión de Minecraft. Debería abrirse enseguida,
   sin pedir que hagas una copia de seguridad (el juego la pide para un mundo que tiene
   que convertir).
3. En el juego, F3 muestra el bioma bajo el jugador; los bloques deberían ser
   los que tiene la versión.
4. Sal y busca en `logs/latest.log` de la carpeta del juego líneas con
   `Recoverable errors when loading section`, `Unknown registry key`,
   `Failed to read` o `Couldn't load chunk`: no debería haber ninguna.
