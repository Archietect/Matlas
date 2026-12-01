<!-- source: 6c409afa69bbf61cf70229a2fa14abe051e47727 -->
# MassifScript {#massifscript}

MassifScript es el grafo de terreno escrito como texto. Un script construye exactamente lo que construye el editor del Generador de terreno (nodos, enlaces, ajustes, marcos, compuestos, ajustes expuestos y las entradas del Map Output) y el resultado se abre en el editor como un grafo normal, para moverlo, cambiarlo y ampliarlo a mano. Cualquier grafo se puede volver a escribir como script.

No es el scripting en Lua de **Archivo ▸ Run Script…** (consulta [scripting.md](scripting.md)), que actúa sobre el mapa. MassifScript solo describe el grafo de nodos que crea el terreno.

```text
project "Alpine Mountains" {
    seed = 4268;

    group "Base Terrain" {
        color = #347a52;
        base = FractalNoise(scale: 2600, height: 700, base: 40, octaves: 9);
        ridges = RidgedNoise(scale: 1400, height: 500, seed: 7);
        mountains = Add(base, ridges, strength: 0.8);
    }

    group "Geology" {
        eroded = StreamErosion(Warp(mountains));
    }

    slope = SlopeMask(eroded);
    output height = eroded;
    output mask.steep = slope;
}
```

## En el editor {#in-the-editor}

El botón **script** de arriba a la derecha del grafo (una página con `<>`) muestra el panel **Script** junto al grafo (en su lugar cuando la ventana es estrecha).

- Empieza siendo el grafo escrito como script, y sigue al grafo mientras no hayas escrito nada en él.
- Lo que escribes se comprueba a medida que escribes: los errores se subrayan en rojo y los avisos en gris, y cada uno aparece en una lista bajo el texto con su línea y su columna.
- **Aplicar** crea el grafo a partir del script, como un solo paso que deshacer. Los nodos que ya estaban conservan su sitio; los nuevos se colocan de izquierda a derecha, cada grupo en un marco propio.
- **Grafo → script** (la flecha circular) escribe el grafo tal como está ahora y reemplaza lo escrito.
- **Copiar para la IA** (los destellos) copia una guía para pegar en cualquier chat de IA (ChatGPT, Claude, Mistral…): qué es MassifScript, su gramática, cada nodo con sus entradas, salidas y ajustes, ejemplos, y el grafo abierto ahora como script. Pégala y di lo que quieres («una cordillera alpina alrededor de un valle glaciar, con ríos»); pega en el panel el script que te responda y pulsa Aplicar.
- El menú de archivo del panel abre y guarda archivos `.mscript`. Un script que importa otros (`import "lib.mscript";`) los lee junto a él.

## El lenguaje {#the-language}

### Proyecto y terreno {#project-and-terrain}

Un script es un único `project "Name" { … }`; las instrucciones también pueden ir en el nivel superior sin él. Dentro, `seed = 4268;` es la semilla del terreno, `size = 8192;` su lado en bloques (el del mapa si se omite) y `sea_level = 62;` su nivel del mar.

Los comentarios son `// to the end of the line` y `/* between these */`.

### Nodos {#nodes}

```text
name = NodeType(input, other_input, setting: value, …);
```

- Las **entradas** van primero, en el orden en que las lista el catálogo, o por su nombre (`mask: m`).
- Los **ajustes** siempre llevan nombre. Los omitidos conservan sus valores por defecto.
- **`name`** se convierte en el id del nodo. Otros nodos lo toman como entrada: `eroded` (su primera salida), o `eroded.flow` para otra de sus salidas.
- Un nodo se puede escribir dentro de los argumentos de otro: `forest = Blend(a, b, mask: InvertMask(slope));`. Recibe el nombre de ambos: `forest_invert_mask`.
- Un ajuste que un campo puede controlar (marcado con * en el catálogo) acepta un nodo: `FractalNoise(height: mountains_mask)`.
- Los atributos tras la llamada dan al nodo un nombre que se muestra en el editor, una nota, o lo desactivan (bypass):

  ```text
  soft = Blur(hills) { name: "Soft hills"; note: "for the coast"; bypass: true; };
  ```

Cada nodo del registro tiene un nombre en CamelCase, sacado del catálogo en vivo: `FractalNoise` (noise.fbm), `Erosion`, `SlopeMask`, `Levels`, `MountainRange`, `AlpineRange` (el compuesto de Massif)…

Los alias se leen como las palabras que usa la gente. Algunos aportan ajustes propios:

- `Multiply`, `Add`, `Max`… son Blend en ese modo.
- `RidgedNoise` es FractalNoise en su estilo ridged.
- `Remap` es Levels; `DomainWarp` es Warp; `HydraulicErosion` y `StreamErosion` son Erosion.

Un tipo siempre se puede llamar por su id (`noise.fbm(…)`, `"massif:mountain"(…)`), y una llamada crea la última versión de un tipo: una versión anterior se llama con `@`, como `Erosion@1(…)` (la Stream erosion de la 1.2) o `Transform@1(…)`, y el panel de script la escribe así.

### Valores {#values}

- **Números**, con aritmética: `+ - * / % ^`, paréntesis, comparaciones, `&& || !`, `c ? a : b`. Las funciones son `min max abs sqrt floor ceil round pow clamp lerp sin cos tan exp ln`, y `pi`.
- **Textos**: `"ridged"`, unidos con `+`.
- **Booleanos**: `true` y `false`.
- **Colores**: `#347a52`.
- **Listas** (`[1, 2, 3]`) y **objetos** (`{ x: 0.3, z: 0.6 }`). Los puntos y las curvas son listas de objetos cuyas `x` y `z` son fracciones del lado del terreno, de 0 a 1.

Cada cálculo se hace una sola vez, cuando se aplica el script: el grafo guarda sus resultados.

### Variables, condiciones y bucles {#variables-conditions-and-loops}

```text
const ranges = 3;
let height = 400;
for i in 0..ranges {
    ridge[i] = MountainRange(height: height, seed: i);
    height = height + 150;
}
if ranges > 2 { tallest = Max(ridge[1], ridge[2]); } else { tallest = Blur(ridge[0]); }
```

- Los valores `const` no pueden cambiar; los valores `let` cambian con `name = …;`.
- `for v in 0..4` y `for v in [a, b, c]` repiten su bloque. En un bucle, los nodos se nombran con un índice: `ridge[i]` crea `ridge_0`, `ridge_1`… y `ridge[i - 1]` lee uno de ellos.
- Los bucles y las condiciones solo deciden qué se construye. El grafo no tiene bucles propios.

### Grupos {#groups}

```text
group "Geology" {
    color = #8a6a3a;
    description = "Erosion and rivers";
    …
}
```

Un grupo es un marco alrededor de los nodos escritos dentro de él. Los grupos se anidan. Un grupo se puede volver a escribir más abajo con su id (`group geology "Geology" { … }`) para añadirle nodos; los ids se forman a partir de los títulos (`geology`, `base_terrain`).

### Salidas {#outputs}

`output height = eroded;` alimenta la Altura del Map Output. El mapa acepta:

- `height` y `water`;
- `albedo`, `terrain`, `biome`, `temperature` y `humidity`;
- `cover`, `objects`, `understory`, `pockets`, `caves`, `cave_biomes` y `annotations`;
- `structures` y `roads`;
- `volume.carve` y `volume.add`;
- cualquier máscara como `mask.<name>`.

También se entienden algunas palabras comunes: `terrain` con un relieve es la altura, y `vegetation`, los objetos.

### Componentes {#components}

Un componente es un nodo compuesto escrito en el script:

```text
component MountainGenerator(relief: height?, seed: seed = 42, height: float = 800, roughness: float = 0.5) {
    label = "Mountain generator";
    summary = "Two noises, the higher of each.";
    expose height { label: "Mountain height"; min: 0; max: 2000; unit: "blocks"; }

    base = FractalNoise(seed: seed, height: height, roughness: roughness);
    ridges = RidgedNoise(seed: seed, scale: 900);
    terrain = Max(base, ridges);
    output terrain;
}

west = MountainGenerator(height: 900, seed: 1);
```

- Los parámetros con tipo de conector son sus **entradas**: height, mask, color, vector, terrain, biome, layer, points, splines, footprints, instances, density. Un `?` hace que uno sea opcional.
- Los parámetros de tipo `float`, `int`, `bool`, `seed`, `choice`, `string` o `value` son **ajustes** que expone. Sus nodos los toman como valores. Un ajuste puede alimentar los ajustes de varios nodos, como `seed` arriba.
- `expose name { … }` indica cómo se muestra un ajuste: `label`, `help`, `min`, `max`, `soft` (el rango del deslizador, `[0, 500]`), `unit`, `control`, `category`, `advanced`, `default`. En una entrada da la etiqueta y la ayuda de la entrada.
- `label`, `category`, `summary` describen el componente en la biblioteca.
- `output name;` (o `output name = node;`) le da una salida. Úsalo como cualquier nodo, y lee otra salida con `west.name`.

Se convierte en un compuesto del documento (`project:MountainGenerator`), que el editor abre y edita como uno hecho con ⌘G.

### Importaciones {#imports}

`import "lib.mscript";` ejecuta primero otro script, con la ruta relativa al que lo importa: sus componentes, constantes y nodos pasan a ser de este. Un archivo se lee una sola vez, por muchas veces que se importe.

## Errores {#errors}

Los errores dicen dónde están y qué se quería decir:

```text
3:12: unknown node “FractalNoize” (did you mean “FractalNoise”?)
5:30: Levels has no setting “gama” (did you mean “gamma”?)
7:15: wrong type: “layers” gives a terrain, but Blur's input “in” takes a height
9:1: expected “;” at the end of the statement, found “b”
```

Un ajuste fuera de su rango es un aviso: se devuelve a su rango, como hace el editor.

## Siempre el mismo grafo {#the-same-graph-every-time}

El mismo script siempre crea el mismo grafo: los ids de los nodos son los nombres del script, y los nodos creados dentro de argumentos o bucles se nombran según dónde están escritos. Escribir un grafo como script y aplicar ese script da de nuevo el mismo grafo: sus nodos, ajustes, enlaces, nombres, notas, marcos y compuestos. Un script escrito a mano puede usar bucles, constantes e importaciones: el grafo que crea guarda sus resultados, y volver a escribir ese grafo da un script sin ellos.

## En la línea de comandos {#on-the-command-line}

```text
massif-cli mscript guide [--graph graph.json]   # the guide to paste into an AI chat
massif-cli mscript guide --reference            # the language and the catalogue alone
massif-cli mscript build in.mscript out.json    # a script made into a terrain graph
massif-cli mscript check in.mscript             # what is wrong in a script, line:column
massif-cli mscript decompile graph.json         # a graph written as a script
```

[massifscript-reference.md](massifscript-reference.md) es la referencia que contiene la guía: cada nodo por su nombre en el script, generada a partir del registro.

## Para herramientas {#for-tools}

`massif_terrain::mscript` está hecho para que lo llamen otros programas. Hay previsto un **servidor MCP** que permitiría a un asistente de IA leer, construir y cambiar directamente el grafo abierto en Massif, pero aún no está incluido: por ahora, la forma de hacerlo es **Copiar para la IA** y pegar la respuesta en el panel Script, y `massif-cli mscript` sirve a las herramientas en la línea de comandos. Lo que llamará ese servidor ya está aquí:

- `compile` da el grafo, los pasos de los que se compone y los errores con su línea y columna.
- `decompile` da el texto de un grafo.
- `guide` y `reference` dan la documentación.
- `names` relaciona los nombres en CamelCase con los tipos de nodo y viceversa.

Los pasos son las operaciones de edición de `massif_terrain::format::Op` que usan el editor y `massif-cli terrain patch`, así que un script, el editor y un modelo cambian todos el mismo grafo de la misma manera.
