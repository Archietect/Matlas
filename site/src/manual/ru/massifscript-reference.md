<!-- source: 67217e1ffb7fba607fb3ef1dc47d0d28b3020177 -->
<!-- Written by massif-terrain (mscript::reference); do not edit by hand: `MASSIF_WRITE_DOCS=1 cargo test -p massif-terrain --lib mscript` writes it again. -->

# MassifScript {#massifscript}

MassifScript — это текстовая форма графа узлов местности в Massif. Запуск скрипта строит ровно те узлы, связи, настройки, группы (рамки), композиты, вынесенные настройки и выходы, которые создаёт визуальный редактор: результат открывается как редактируемый граф. Циклы, условия и константы лишь решают, что будет построено (они выполняются один раз, когда скрипт применяется).

## Грамматика {#grammar}

- Скрипт — это `project "Name" { … }`, содержащий инструкции. `seed = 4268;` задаёт сид местности; `size = 8192;` — её сторону в блоках (если не указано, берётся сторона карты); `sea_level = 62;`.
- Комментарии: `// to the end of the line` и `/* between */`.
- Узел: `name = NodeType(input, other_input, setting: value, …);`. Сначала идут входы — в порядке, указанном в каталоге, или по имени (`mask: m`). Настройки всегда указываются по имени. `name` становится id узла: другие узлы используют его как вход (`eroded` или `eroded.flow` для его выхода `flow`). Неуказанные настройки принимают значения по умолчанию.
- Узлы можно писать прямо внутри аргумента: `forest = Blend(a, b, mask: InvertMask(slope));`.
- Значения: числа с арифметикой (`2400 * 1.5`, `-3`, `(a + b) / 2`, `^`, `%`), функции `min max abs sqrt floor ceil round pow clamp lerp sin cos`, `pi`; тексты `"ridged"`; логические значения `true`/`false`; цвета `#347a52`; списки `[1, 2]`; объекты `{ x: 0.3, z: 0.6 }` (для точек и кривых позиции задаются долями местности от 0 до 1).
- Настройка, отмеченная * в каталоге, может следовать за полем: передайте ей узел (`height: mask_node`).
- `const k = 3;` и `let x = 1;` (`x = x + 1;` изменяет `let`). `if cond { … } else { … }`, `for i in 0..4 { … }`, `for v in [100, 300] { … }`. В цикле давайте узлам имена с индексом: `peak[i] = …;` создаёт `peak_0`, `peak_1`…, к которым обращаются как `peak[i - 1]`.
- `group "Title" { color = #347a52; description = "…"; … }` обводит рамкой узлы, написанные внутри; группы могут быть вложенными.
- Узел может заканчиваться атрибутами: `x = Blur(a) { name: "Soft hills"; note: "…"; bypass: true; };`.
- Выходы карты: `output height = eroded;` и так же `water`, `albedo`, `terrain` (материалы блоков), `biome`, `temperature`, `humidity`, `cover`, `objects`, `understory`, `pockets`, `caves`, `cave_biomes`, `annotations`, `structures`, `roads`, `volume.carve`, `volume.add` и любая маска как `mask.<name>`. Это входы узла Map Output.
- Компонент — это узел, составленный из узлов: `component Name(input: height, mask_in: mask?, size: float = 800) { … output result; }`. Параметры с типом сокета (height, mask, color, vector, terrain, biome, layer, points, splines, footprints, instances, density; `?` — необязательный) — его входы; параметры с типом float, int, bool, seed, choice, string или value — вынесенные им настройки, которые его узлы получают как значения (`height: size`). `expose size { label: "Size"; min: 0; max: 2000; unit: "blocks"; }` задаёт, как одна из них отображается. `label = "…"; category = "…"; summary = "…";` описывают компонент. Используйте его как любой узел: `m = Name(relief, size: 900);`, `m.result` — для одного из его выходов.
- `import "lib.mscript";` читает другой скрипт (его компоненты, константы и узлы).
- Тип можно вызвать и по его id: `noise.fbm(…)`, `"massif:mountain"(…)`; вызов создаёт последнюю версию типа, а более старую — через `@`: `Erosion@1(…)`, `Transform@1(…)`.

## Сокеты {#sockets}

Каждый вход и выход несёт тип. Высота и маска подаются друг в друга как есть; цвет подаётся в число своей яркостью, число в цвет — как оттенок серого; любой другой тип подаётся только в свой собственный. Высоты измеряются в блоках (1 блок = 1 м; Minecraft строит от y −64 до 320, море на 62); маски — от 0 до 1.

- `height` подаётся в height, mask, color
- `mask` подаётся в height, mask, color
- `color` подаётся в height, mask, color
- `vector` подаётся в vector
- `terrain` подаётся в terrain
- `biome` подаётся в biome
- `layer` подаётся в layer
- `points` подаётся в points
- `splines` подаётся в splines
- `footprints` подаётся в footprints
- `instances` подаётся в instances
- `density` подаётся в density

## Узлы {#nodes}

Каждая строка: `Name(inputs) -> outputs — what it makes. Settings: name: kind range unit = default`. `?` отмечает необязательный вход; `*` — настройку, которой может управлять поле.

### Входы {#inputs}

- MapInput() -> height: height, water: mask, level: height, terrain: terrain, biome: biome, color: color — Карта такой, какая она есть: её поверхность, вода, местности и биомы, перечитываемые при каждом изменении карты.
- Heightmap() -> height: height, mask: mask — Изображение карты высот, превращённое в рельеф: чёрное на уровне «Низкое», белое на уровне «Высокое», наложенное на прямоугольник местности. Настройки: file: file (.png, .tif, .tiff, .jpg, .jpeg, .bmp, .raw, .r16, .exr); low: float -2048..4096 блоков = 40; high: float -2048..4096 блоков = 200; x: float -4..4 стороны = 0; z: float -4..4 стороны = 0; width: float 0.001..16 стороны = 1; depth: float 0.001..16 стороны = 1; rotation: float -180..180° = 0; fit: "stretch"|"contain"|"cover" = "stretch"; edge: float 0..16000 блоков = 0; tile: bool = false; invert: bool = false.
- Image() -> mask: mask, color: color — Изображение, прочитанное как маска (один из его каналов в заданном диапазоне) и как цвета: карта температур или осадков, нарисованная маска, спутниковая цветовая карта. Настройки: file: file (.png, .tif, .tiff, .jpg, .jpeg, .bmp, .exr); channel: "luminance"|"red"|"green"|"blue"|"alpha" = "luminance"; low: float -1000..1000 = 0; high: float -1000..1000 = 1; invert: bool = false; x: float -4..4 стороны = 0; z: float -4..4 стороны = 0; width: float 0.001..16 стороны = 1; depth: float 0.001..16 стороны = 1; rotation: float -180..180° = 0; fit: "stretch"|"contain"|"cover" = "stretch"; tile: bool = false; outside: float 0..1 = 0.

### Примитивы {#primitives}

- Constant() -> height: height — Одна и та же высота везде. Настройки: value: float -2048..4096 блоков = 64.
- FractalNoise() -> height: height — Фрактальный шум: рельеф на всех масштабах, от самых крупных форм до мелких деталей. Настройки: style: "fbm"|"ridged"|"billow" = "fbm"; scale: float 2..65536 блоков = 1000; height*: float 0..4096 блоков = 200; base*: float -2048..4096 блоков = 40; octaves: int 1..16 = 8; roughness: float 0.05..0.95 = 0.5; lacunarity: float 1.2..4 = 2; offset_x: float -1000000..1000000 блоков = 0; offset_z: float -1000000..1000000 блоков = 0; seed: seed (из id узла, если не указан).
- ErodedNoise() -> height: height — Фрактальный шум, мелкие детали которого сглаживаются на склонах и собираются на возвышенностях: гладкие склоны, ветвящиеся долины, вид эродированного рельефа без его симуляции. Настройки: scale: float 2..65536 блоков = 1200; height*: float 0..4096 блоков = 120; base*: float -2048..4096 блоков = 62; erosion: float 0..6 = 1.5; roughness: float 0.05..0.95 = 0.5; seed: seed (из id узла, если не указан).
- CellNoise() -> height: height — Клеточный шум (Вороного): точки, разбросанные по одной на клетку, и значение, зависящее от того, где среди них лежит образец, — ямы, подушки, гребни вдоль границ или мозаика. Настройки: mode: "f1"|"f2"|"edges"|"cells" = "edges"; scale: float 2..65536 блоков = 300; jitter: float 0..1 = 0.9; height*: float -4096..4096 блоков = 1; base*: float -2048..4096 блоков = 0; seed: seed (из id узла, если не указан).
- Gradient() -> value: mask — Значение, растущее от одной точки к другой, по прямой или вокруг первой: наклонить рельеф, растушевать маску к побережью, поднять купол. Настройки: kind: "linear"|"radial" = "linear"; ends: points [{ x, z }, …] (до 2; x, z от 0 до 1); profile: profile [[x, y], …] = [[0.0,0.0],[1.0,1.0]]; height: float -4096..4096 блоков = 1; base: float -2048..4096 блоков = 0.
- Shape() -> mask: mask — Геометрическая фигура в виде маски: круг, квадрат, многоугольник или звезда с краем любой мягкости. Настройки: shape: "circle"|"square"|"polygon"|"star" = "circle"; center: points [{ x, z }, …] (до 1; x, z от 0 до 1); radius: float 1..65536 блоков = 1000; softness: float 0..16000 блоков = 200; sides: int 3..32 = 6; angle: float -180..180° = 0.

### Формы {#shapes}

- SingleMountain() -> height: height, mask: mask — Одна гора посреди местности, вершина с гребнями, сбегающими по её склонам: лёгкая, быстрая и хорошая основа для эрозии. Настройки: scale: float 32..65536 блоков = 1500; height*: float 0..4096 блоков = 240; style: "basic"|"eroded"|"old"|"alpine"|"strata" = "basic"; bulk: "low"|"medium"|"high" = "medium"; reduce_details: bool = false; seed: seed (из id узла, если не указан).
- AlpineMountains(area?: mask) -> height: height, mask: mask — Молодые острые горы: пирамидальные вершины, гребни как лезвие ножа и глубокие долины, как в Альпах или Гималаях. Настройки: height*: float 0..4096 блоков = 220; base: float -2048..4096 блоков = 70; peak_spacing: float 64..16000 блоков = 500; coverage: float 0..1 = 0.55; profile: profile [[x, y], …] = [[0.0,0.0],[0.3,0.08],[0.65,0.5],[1.0,1.0]]; sharpness: float 0..1 = 0.8; roughness: float 0..1 = 0.55; detail: float 16..8000 блоков = 160; warp: float 0..1 = 0.35; seed: seed (из id узла, если не указан).
- RoundedMountains(area?: mask) -> height: height, mask: mask — Старые, сглаженные горы: округлые вершины, широкие плечи и пологие долины, как Аппалачи или Вогезы. Настройки: height*: float 0..4096 блоков = 120; base: float -2048..4096 блоков = 70; peak_spacing: float 64..16000 блоков = 800; coverage: float 0..1 = 0.6; profile: profile [[x, y], …] = [[0.0,0.0],[0.3,0.3],[0.7,0.82],[1.0,1.0]]; sharpness: float 0..1 = 0.12; roughness: float 0..1 = 0.4; detail: float 16..8000 блоков = 260; warp: float 0..1 = 0.35; seed: seed (из id узла, если не указан).
- MountainRange() -> height: height, mask: mask — Горный хребет вдоль линии, нарисованной на местности: гребень из вершин и седловин с боковыми отрогами, сбегающими к его подножию. Настройки: spine: curve [{ x, z, height, width }, …] (x, z от 0 до 1); height*: float 0..4096 блоков = 230; base: float -2048..4096 блоков = 70; width: float 64..32000 блоков = 1800; profile: profile [[x, y], …] = [[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]; peak_spacing: float 32..16000 блоков = 450; saddles: float 0..1 = 0.45; spurs: float 0..1 = 0.6; spur_spacing: float 32..8000 блоков = 260; asymmetry: float -1..1 = 0; sharpness: float 0..1 = 0.75; roughness: float 0..1 = 0.5; detail: float 16..8000 блоков = 150; warp: float 0..1 = 0.35; seed: seed (из id узла, если не указан).
- Peaks() -> height: height, mask: mask — Вершины, расставленные вручную, каждая со своей высотой и охватом: карлинги с гребнями (арётами), сбегающими с вершины. Настройки: peaks: points [{ x, z, height, radius }, …] (до 64; x, z от 0 до 1); base: float -2048..4096 блоков = 70; profile: profile [[x, y], …] = [[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]; aretes: int 2..8 = 4; arete_strength: float 0..1 = 0.7; sharpness: float 0..1 = 0.8; roughness: float 0..1 = 0.5; detail: float 16..8000 блоков = 120; warp: float 0..1 = 0.35; seed: seed (из id узла, если не указан).
- Volcano() -> height: height, mask: mask — Вулканы, расставленные вручную: крутые стратовулканы, широкие щитовые вулканы, кальдеры или шлаковые конусы, с кратером, промоинами на склонах и меньшими конусами на них. Настройки: volcanoes: points [{ x, z, height, radius }, …] (до 16; x, z от 0 до 1); kind: "strato"|"shield"|"caldera"|"cinder" = "strato"; base: float -2048..4096 блоков = 70; crater: float 0..0.6 = 0.1; crater_depth: float 0..1024 блоков = 35; gullies: float 0..1 = 0.5; gully_count: int 3..96 = 14; cones: int 0..16 = 3; roughness: float 0..1 = 0.4; seed: seed (из id узла, если не указан).
- Mesas(area?: mask) -> height: height, mask: mask — Столовые возвышенности, обрезанные обрывами: месы, одиночные останцы, ступенчатые стены из слоёв породы, осыпи у их подножия. Настройки: height*: float 0..2048 блоков = 60; base: float -2048..4096 блоков = 70; scale: float 32..32000 блоков = 900; coverage: float 0..1 = 0.45; cliff: float 0..1 = 0.85; layers: int 0..16 = 3; talus: float 0..1 = 0.5; dissection: float 0..1 = 0.35; roughness: float 0..1 = 0.4; seed: seed (из id узла, если не указан).
- Canyon(height?: height) -> height: height, mask: mask — Каньон, врезанный в рельеф: вдоль линии, нарисованной на местности, или сеть каньонов, извивающихся по ней, с плоским дном и ступенчатыми стенами. Настройки: path: curve [{ x, z, depth, width }, …] (x, z от 0 до 1); depth*: float 0..2048 блоков = 55; width: float 4..16000 блоков = 260; floor: float 0..0.95 = 0.22; steps: int 0..16 = 3; meander: float 0..1 = 0.4; scale: float 64..32000 блоков = 1600; branches: float 0..1 = 0.4; base: float -2048..4096 блоков = 140; seed: seed (из id узла, если не указан).
- GlacialValley(height?: height) -> height: height, mask: mask — U-образная долина, выточенная ледником, вдоль линии, нарисованной на местности: широкое плоское дно, полого спускающееся между крутыми стенами. Настройки: path: curve [{ x, z, width }, …] (x, z от 0 до 1); floor_height*: float -2048..4096 блоков = 75; drop: float -2048..2048 блоков = 20; width: float 16..16000 блоков = 700; floor: float 0..0.95 = 0.35; steepness: float 0..1 = 0.75; meander: float 0..1 = 0.2; base: float -2048..4096 блоков = 140; seed: seed (из id узла, если не указан).
- Fault(height?: height) -> height: height, mask: mask — Разлом вдоль линии, нарисованной на местности: земля с одной стороны поднята, между сторонами — уступ. Настройки: path: curve [{ x, z }, …] (x, z от 0 до 1); throw*: float -1024..1024 блоков = 30; width: float 1..4000 блоков = 40; ragged: float 0..1 = 0.4; base: float -2048..4096 блоков = 140; seed: seed (из id узла, если не указан).
- Dunes(sand?: mask) -> height: height, mask: mask — Песок, сформированный ветром: поперечные гребни, продольные гряды, серповидные барханы или звёздчатые дюны, покрытые рябью. Настройки: kind: "transverse"|"linear"|"barchan"|"star" = "transverse"; direction: float -180..180° = 20; wavelength: float 8..8000 блоков = 140; height*: float 0..512 блоков = 14; base: float -2048..4096 блоков = 70; irregularity: float 0..1 = 0.5; ripples: float 0..1 = 0.3; seed: seed (из id узла, если не указан).
- Karst() -> height: height, mask: mask — Известняк, растворённый водой: крутые башни на равнине, тесные конусы вокруг котловин или равнина, изрытая карстовыми воронками. Настройки: kind: "towers"|"cockpit"|"sinkholes" = "towers"; spacing: float 8..8000 блоков = 160; height*: float 0..1024 блоков = 70; base: float -2048..4096 блоков = 70; steepness: float 0..1 = 0.85; coverage: float 0..1 = 0.6; roughness: float 0..1 = 0.4; seed: seed (из id узла, если не указан).
- Craters(height?: height) -> height: height, mask: mask — Ударные кратеры: чаша с приподнятым валом и выбросами, центральная горка в крупных; расставленные вручную или разбросанные — много мелких и мало крупных. Настройки: craters: points [{ x, z, radius, depth }, …] (до 64; x, z от 0 до 1); count: int 0..2000 = 30; smallest: float 4..8000 блоков = 20; largest: float 4..16000 блоков = 400; depth_ratio: float 0..1 = 0.18; rim: float 0..1 = 0.35; peak_size: float 8..16000 блоков = 250; base: float -2048..4096 блоков = 70; seed: seed (из id узла, если не указан).
- Island() -> height: height, land: mask — Остров, поднимающийся из моря: изрезанный берег, пляж, мелководный шельф вокруг, суша, повышающаяся вглубь. Настройки: center: points [{ x, z }, …] (до 1; x, z от 0 до 1); radius: float 16..32000 блоков = 1400; height*: float 0..4096 блоков = 70; elongation: float 0..0.9 = 0.3; angle: float -180..180° = 30; profile: profile [[x, y], …] = [[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]; beach: float 0..2000 блоков = 40; shelf: float 0..16000 блоков = 400; depth: float 0..1024 блоков = 40; roughness: float 0..1 = 0.5; outline_scale: float 16..16000 блоков = 600; hills: float 0..1 = 0.35; seed: seed (из id узла, если не указан).
- Archipelago() -> height: height, land: mask — Россыпь островов в море, много мелких и несколько крупных, по всей местности или вдоль линии. Настройки: count: int 0..400 = 14; smallest: float 16..16000 блоков = 70; largest: float 16..32000 блоков = 700; height*: float 0..4096 блоков = 60; chain: curve [{ x, z }, …] (x, z от 0 до 1); spread: float 0..32000 блоков = 1500; islands: points [{ x, z, radius, height }, …] (до 128; x, z от 0 до 1); profile: profile [[x, y], …] = [[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]; beach: float 0..2000 блоков = 40; shelf: float 0..16000 блоков = 400; depth: float 0..1024 блоков = 40; roughness: float 0..1 = 0.5; hills: float 0..1 = 0.35; seed: seed (из id узла, если не указан).
- Coastline(shape?: mask) -> height: height, land: mask — Суша и море по всей местности: континенты и моря, изрезанный берег с мысами и заливами, пляжи, шельф и, при желании, фьорды. Настройки: land: float 0..1 = 0.5; scale: float 64..65536 блоков = 5000; height*: float 0..4096 блоков = 80; inland: float 16..32000 блоков = 1500; outline: closed curve [{ x, z }, …] (x, z от 0 до 1); profile: profile [[x, y], …] = [[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]; beach: float 0..2000 блоков = 40; shelf: float 0..16000 блоков = 400; depth: float 0..1024 блоков = 40; fjords: float 0..1 = 0; fjord_size: float 16..8000 блоков = 350; roughness: float 0..1 = 0.5; hills: float 0..1 = 0.35; seed: seed (из id узла, если не указан).

### Коррекция {#adjust}

- Levels(in: height) -> out: height — Переносит один диапазон высот на другой вдоль кривой. Настройки: in_low: float -4096..4096 блоков = 0; in_high: float -4096..4096 блоков = 256; out_low: float -4096..4096 блоков = 0; out_high: float -4096..4096 блоков = 256; gamma: float 0.05..20 = 1.
- Curve(in: height) -> out: height — Меняет форму рельефа вдоль кривой, нарисованной от его низких значений к высоким: выровнять долины, заострить вершины, поднять плато. Настройки: curve: profile [[x, y], …] = [[0.0,0.0],[0.5,0.35],[1.0,1.0]]; in_low: float -4096..4096 блоков = 62; in_high: float -4096..4096 блоков = 300; out_low: float -4096..4096 блоков = 62; out_high: float -4096..4096 блоков = 300; range: "given"|"own" = "given".
- Terraces(in: height) -> out: height — Ступени, врезанные в рельеф между двумя высотами: плоские уступы, соединённые подъёмами, как их образуют пласты породы или рисовые террасы. Настройки: steps: int 1..256 = 8; sharpness: float 0..1 = 0.7; low: float -4096..4096 блоков = 62; high: float -4096..4096 блоков = 300; strength: float 0..1 = 1; range: "given"|"own" = "given".
- Strata(in: height) -> out: height — Пласты породы неравной толщины, врезанные в рельеф: уступы на склонах, как при выветривании осадочных пород. Настройки: layers: int 1..200 = 14; strength: float 0..1 = 0.7; tilt: float -60..60° = 6; seed: seed (из id узла, если не указан).
- Clamp(in: height) -> out: height — Рельеф, удерживаемый между двумя высотами: ничего ниже «Минимум», ничего выше «Максимум». Настройки: min: float -4096..4096 блоков = -64; max: float -4096..4096 блоков = 320.
- Fold(in: height) -> out: height — Зеркально опускает вниз всё, что поднимается выше уровня: хребты складываются в гребни и впадины. Настройки: level: float -4096..4096 блоков = 120; strength: float 0..1 = 1.
- Invert(in: height) -> out: height — Переворачивает рельеф в пределах его собственного диапазона: самая высокая точка оказывается там, где была самая низкая.
- Normalize(in: height) -> out: height — Растягивает рельеф так, чтобы его самая низкая точка оказалась на «Низкое», а самая высокая — на «Высокое». Настройки: low: float -4096..4096 блоков = 0; high: float -4096..4096 блоков = 1.
- Blur(in: height) -> out: height — Сглаживает рельеф: детали меньше «Радиус» исчезают, более крупные формы остаются. Настройки: radius: float 0..8192 блоков = 32.
- Sharpen(in: height) -> out: height — Подчёркивает детали рельефа: то, что возвышается над окружением, поднимается, а то, что лежит ниже, опускается. Настройки: radius: float 1..1024 блоков = 24; amount: float 0..8 = 0.8.
- Warp(in: height) -> out: height — Смещает рельеф по шуму: прямые линии начинают блуждать, круглые формы закручиваются, всё выглядит менее рукотворным. Настройки: amount: float 0..4096 блоков = 60; scale: float 4..65536 блоков = 400; octaves: int 1..8 = 3; seed: seed (из id узла, если не указан).
- Transform(in: height) -> out: height — Перемещает, поворачивает, масштабирует и деформирует рельеф по местности с полной детализацией. Настройки: offset_x: float -1..1 стороны = 0; offset_z: float -1..1 стороны = 0; rotate: float -360..360° = 0; scale: float 0.05..20 = 1; stretch: float 0.1..10 = 1; deform: float 0..2048 блоков = 0; deform_size: float 16..65536 блоков = 600; seed: seed (из id узла, если не указан).
- Swirl(in: height) -> out: height — Закручивает рельеф вокруг точки: сильнее всего в центре, совсем не закручивает на расстоянии «Радиус». (симуляция) Настройки: angle: float -1080..1080° = 120; radius: float 0.01..2 стороны = 0.5; x: float -1..2 стороны = 0.5; z: float -1..2 стороны = 0.5.

### Симуляция {#simulate}

- Erosion(height: height, hardness?: mask, rainfall?: mask) -> height: height, flow: mask, wear: mask, deposition: mask, sediment: mask — Реки прорезают долины, ветвящиеся вверх по каждому склону и оставляющие между собой острые гребни; склоны оползают и обрушиваются, а то, что несёт вода, оседает на дне долин и конусами выноса у их подножия. (симуляция) Настройки: duration: float 0..20 = 1; downcutting: float 0..1 = 0.35; scale: float 4..4096 блоков = 64; removal: float 0..1 = 0.2; softness: float 0..1 = 0.5; base: float -64..512 блоков = -64; talus: float 10..80° = 42; steps: int 4..400 = 24; seed: seed (из id узла, если не указан).
- MicroErosion(height: height, hardness?: mask, mask?: mask) -> height: height, flow: mask, wear: mask, deposition: mask — Мелкие ручейки и промоины, прорезанные вниз по каждому склону, бок о бок и ветвясь, с обломками, сложенными у подножия склонов: последняя текстура эродированного рельефа. (симуляция) Настройки: strength: float 0..10 = 1; scale: float 2..256 блоков = 16; debris: float 0..1 = 0.5; talus: float 10..80° = 50; steps: int 1..100 = 12; seed: seed (из id узла, если не указан).
- RockSlide(height: height, hardness?: mask) -> height: height, scree: mask, rock: mask, wear: mask — Крутые стены сбрасывают камень по своим желобам и остаются голыми и острыми над шлейфами и конусами осыпей под углом естественного откоса. (симуляция) Настройки: amount: float 0..200 блоков = 6; angle: float 15..85° = 40; talus: float 10..80° = 32; chutes: float 0..1 = 0.6; removal: float 0..1 = 0.8; reach: float 8..2048 блоков = 160; seed: seed (из id узла, если не указан).
- GlacialValleys(height: height, snow?: mask) -> height: height, ice: mask, wear: mask — Долины, по которым стекало достаточно льда, выпахиваются в U-образные троги: широкое дно, крутые стены, срезанные отроги и висячие боковые долины. (симуляция) Настройки: depth: float 0..1000 блоков = 40; width: float 8..8192 блоков = 160; smallest: float 8..8192 блоков = 400; shape: float 0..1 = 0.5; walls: float 10..80° = 40; ela: float -64..2000 блоков = -64; seed: seed (из id узла, если не указан).
- ParticleErosion(height: height, hardness?: mask, rainfall?: mask) -> height: height, flow: mask, wear: mask, deposition: mask — Капли дождя стекают по склонам, вымывая промоины и ручейки там, где разгоняются, и откладывая почву там, где замедляются. (симуляция) Настройки: rain: float 0.05..16 = 1; erosion: float 0..1 = 0.3; deposition: float 0..1 = 0.3; capacity: float 0..32 = 4; evaporation: float 0..0.5 = 0.02; radius: float 1..64 блоков = 6; inertia: float 0..0.95 = 0.05; seed: seed (из id узла, если не указан).
- ThermalErosion(height: height, hardness?: mask) -> height: height, talus: mask — Рыхлый камень соскальзывает со склонов круче угла естественного откоса и собирается осыпями у их подножия. (симуляция) Настройки: angle: float 5..80° = 35; iterations: int 1..1000 = 50; strength: float 0.01..1 = 0.5; strata: float 0..128 блоков = 0; strata_hardness: float 0..1 = 0.85; strata_share: float 0.05..0.95 = 0.4; strata_warp: float 0..2 = 0.3; seed: seed (из id узла, если не указан).
- Sediment(height: height, source?: mask) -> height: height, deposition: mask, wear: mask, sediment: mask — Рыхлые камни и почва, сброшенные крутыми склонами, уносятся водой и оседают там, где она замедляется: конусы выноса у подножия гор, засыпанные долины и котловины, дельты у моря. (симуляция) Настройки: amount: float 0..200 блоков = 6; deposition: float 0..1 = 0.7; iterations: int 10..2000 = 150; creep: float 0..1 = 0.05; seed: seed (из id узла, если не указан).
- Glaciers(height: height, snow?: mask) -> height: height, ice: mask, wear: mask, deposition: mask — Лёд накапливается выше снеговой линии, стекает по долинам и выпахивает их в U-образную форму, с карами в верховьях, фьордами ниже уровня моря и моренами на концах. (симуляция) Настройки: ela: float -64..320 блоков = 170; accumulation: float 0..10 = 1; strength: float 0..10 = 1; iterations: int 10..10000 = 800; moraines: float 0..32 блоков = 3; flow: float 0..10 = 1.
- WindErosion(height: height, sand?: mask, wind?: vector) -> height: height, sand: mask, wear: mask — Ветер сдувает рыхлый песок в дюны — грядовые там, где песка много, и серповидные там, где его мало, — и истирает голую скалу, обращённую к нему. (симуляция) Настройки: direction: float 0..360° = 0; sand_depth: float 0..64 блоков = 6; hop: float 1..128 блоков = 12; iterations: int 10..10000 = 400; strength: float 0..5 = 1; abrasion: float 0..5 = 0; seed: seed (из id узла, если не указан).
- Flow(height: height, rainfall?: mask) -> flow: mask — Куда стекает дождевая вода, в виде маски: ярко в реках, угасая вверх по каждому ручейку. (симуляция) Настройки: spread: float 0..1 = 0.5; seed: seed (из id узла, если не указан).
- Rivers(height: height, water?: height) -> height: height, rivers: mask, water: height — Реки там, где с суши стекает достаточно воды, с руслами и берегами, врезанными в рельеф, шире и глубже вниз по течению, с озёрами в глубоких впадинах. (симуляция) Настройки: threshold: float 0..1 = 0.55; width: float 1..256 блоков = 14; depth: float 0.5..64 блоков = 5; banks: float 0..8 = 1; meander: float 0..3 = 0.5; lakes: float 0..1 = 0.5; sea: float -64..320 блоков = 62; seed: seed (из id узла, если не указан).
- Lakes(height: height) -> height: height, lakes: mask, water: height — Каждая впадина заполняется до того уровня, где переливается через край: водой или грунтом. (симуляция) Настройки: amount: float 0..1 = 0; sea: float -64..320 блоков = 62.
- Sea(height: height) -> height: height, water: height, shore: mask — Море до заданного уровня там, где край местности впускает его, и берег вокруг. (симуляция) Настройки: level: float -64..320 блоков = 62; shore: float 0.5..64 блоков = 4; connected: bool = true.

### Климат {#climate}

- Temperature(height?: height) -> temperature: mask, celsius: height — Насколько тепло в каждом месте: теплее к одной стороне местности, холоднее с высотой, мягче у моря. Настройки: toward: float -360..360° = 90; warm*: float -30..45 °C = 28; cold*: float -30..45 °C = -8; lapse: float 0..30 °C = 5; sea_moderation: float 0..1 = 0.3; variation: float 0..20 °C = 2; variation_scale: float 32..65536 блоков = 3000; seed: seed (из id узла, если не указан).
- Wind(height?: height) -> wind: vector — Преобладающий ветер над местностью, огибающий возвышенности. Настройки: direction: float -360..360° = 0; strength: float 0..10 = 1; deflection: float 0..1 = 0.5.
- Rainfall(height: height) -> rain: mask — Где выпадают дожди: воздух несёт влагу с моря по ветру и теряет её, поднимаясь, поэтому наветренные склоны влажные, а земли за горами сухие. (симуляция) Настройки: direction: float -360..360° = 0; moisture: float 0..4 = 1; orographic: float 0..10 = 1; refill: float 0..10 = 0.5; drying: float 0..10 = 0.5.
- Humidity(height: height, rainfall?: mask) -> humidity: mask — Насколько влажно в каждом месте: сыро у моря, суше вглубь суши, влажнее там, где идут дожди. (симуляция) Настройки: inland: float 1..65536 блоков = 1500; rain_weight: float 0..1 = 0.6; variation: float 0..1 = 0.1; irregularity: float 0..1 = 0.5; seed: seed (из id узла, если не указан).
- Biomes(temperature: mask, humidity: mask, height?: height, water?: height) -> biome: biome, color: color — Игровые биомы по климату: океаны по их температуре, пляжи, реки, пики и луга по высоте, а на суше — таблица температуры и влажности. Настройки: peaks: float 0..4096 блоков = 170; beach: float 0..64 блоков = 3; wiggle: float 0..1 = 0.5; wiggle_scale: float 16..16000 блоков = 300; seed: seed (из id узла, если не указан).

### Маски {#masks}

- HeightMask(height: height) -> mask: mask — Где поверхность лежит между двумя высотами: 1 от «Из» до «До», с плавным спадом на ширину Softness с каждой стороны. Настройки: from: float -2048..4096 блоков = 90; to: float -2048..4096 блоков = 200; softness: float 0..1024 блоков = 10.
- SlopeMask(height: height) -> mask: mask — Где поверхность крутая: 0 ниже «Из» градусов, 1 выше «До», плавный переход между ними (и снова 0 выше Upper, если задано). Настройки: from: float 0..90° = 25; to: float 0..90° = 45; upper: float 0..90° = 90.
- CurvatureMask(height: height) -> mask: mask — Где поверхность выгибается гребнями или прогибается долинами, на заданном масштабе. Настройки: mode: "convex"|"concave"|"both" = "convex"; scale: float 2..8192 блоков = 32; sensitivity: float 0..1 = 0.5.
- FacingMask(height: height) -> mask: mask — Где склоны обращены в заданном направлении: 1 на склонах, повёрнутых к нему, с плавным спадом в пределах «Разброс» градусов, 0 на ровной земле. Настройки: direction: float -360..360° = 270; spread: float 1..180° = 90; min_slope: float 0..45° = 5.
- SunlightMask(height: height) -> mask: mask — Сколько солнечного света получает поверхность от солнца с заданным направлением и высотой: 1 — обращена к нему, 0 — отвёрнута. Настройки: azimuth: float -360..360° = 90; elevation: float 0..90° = 35.
- OpennessMask(height: height) -> mask: mask — Насколько поверхность открыта небу: 1 на вершинах и равнинах, меньше в ущельях, промоинах и у подножия обрывов. Настройки: radius: float 2..4096 блоков = 64; directions: int 4..32 = 8.
- SnowMask(height: height) -> mask: mask, height: height — Где лежит снег: выше снеговой линии, ниже на северных склонах и во впадинах, куда его наметает, но никогда на склонах, слишком крутых, чтобы его удержать. Настройки: line*: float -2048..4096 блоков = 180; softness: float 0..512 блоков = 20; max_slope: float 0..90° = 40; north_bias: float 0..512 блоков = 20; drift: float 0..1 = 0.5; breakup: float 0..1 = 0.3; depth: float 0..64 блоков = 0; seed: seed (из id узла, если не указан).
- WetnessMask(height: height, flow?: mask) -> mask: mask — Где земля остаётся влажной: там, где собирается много воды и ровно (с маской Flow), или в плоских впадинах. Настройки: scale: float 2..512 блоков = 32; sensitivity: float 0..1 = 0.5.
- DistanceMask(mask: mask) -> mask: mask, distance: height — Как далеко каждое место от области маски: 1 на маске, с плавным спадом до 0 на расстоянии «Охват» блоков, и само расстояние в блоках. (симуляция) Настройки: threshold: float 0..1 = 0.5; reach: float 1..65536 блоков = 200.
- Threshold(mask: mask) -> mask: mask — Маска, сделанная резкой: 1 выше At, 0 ниже, с переходом на ширину Softness. Настройки: at: float -4096..4096 = 0.5; softness: float 0..4096 = 0.05.
- InvertMask(mask: mask) -> mask: mask — Перевёрнутая маска: 1 там, где был 0, и 0 там, где была 1.
- GrowMask(mask: mask) -> mask: mask — Маска, расширенная наружу на «Радиус» блоков или суженная внутрь при отрицательном радиусе. Настройки: radius: float -4096..4096 блоков = 8.

### Цвета {#colours}

- SatMap(height: height, flow?: mask, wear?: mask, deposition?: mask, scree?: mask, cliffs?: mask) -> color: color, rock: mask — Раскрашивает поверхность так, как выглядят горы на спутниковых снимках: по высоте и уклону, темнее в промоинах и там, где течёт вода, с отложениями в долинах, по палитре. Настройки: palette: "alpine"|"olive"|"ochre"|"desert"|"badlands"|"highlands"|"tundra"|"volcanic"|"stone"|"tropical"|"custom" = "alpine"; auto: bool = true; low: float -4096..4096 блоков = 62; high: float -4096..4096 блоков = 300; shift: float -1..1 = 0; rock_from: float 0..90° = 32; rock_to: float 0..90° = 48; cavity: float 0..2 = 0.8; cavity_size: float 1..64 блоков = 10; detail: float 0..2 = 0.6; flow_strength: float 0..1 = 0.6; wear_strength: float 0..1 = 0.5; deposition_strength: float 0..1 = 0.7; scree_strength: float 0..1 = 0.7; variation: float 0..1 = 0.4; variation_size: float 8..1024 блоков = 96; tones: float 0..1 = 0.5; seed: seed (из id узла, если не указан); ground: gradient [{ at, color }, …]; rock: gradient [{ at, color }, …]; sediment: color = "#8b8170"; gully: color = "#36332e".
- ColorRamp(height: height) -> color: color — Раскрашивает поверхность по высоте, от одного цвета на «Низкое» до другого на «Высокое». Настройки: low: float -2048..4096 блоков = 60; high: float -2048..4096 блоков = 250; color_low: color = "#5c7a3a"; color_high: color = "#e8e8ea".
- ColorGradient(in: height) -> color: color — Цвета по значению — высоте, маске, — перенесённому от «Низкое» до «Высокое» на градиент: природный или ваш собственный. Настройки: preset: "custom"|"alpine"|"desert"|"tropical"|"tundra"|"volcanic"|"badlands" = "alpine"; gradient: gradient [{ at, color }, …]; low: float -4096..4096 блоков = 62; high: float -4096..4096 блоков = 300; auto: bool = false; reverse: bool = false; variation: float 0..1 = 0.05; seed: seed (из id узла, если не указан).
- SolidColor() -> color: color — Один цвет везде. Настройки: color: color = "#7f7f7f".
- MixColors(in.<name>?: color, mask.<name>?: mask) -> color: color — Раскраски, объединённые через маски: B поверх A, C поверх обеих и так далее, каждая там, где её маска равна 1, по заданному режиму. Настройки: mode: "mix"|"multiply"|"screen"|"overlay" = "mix"; strength: float 0..1 = 1.
- AdjustColors(color: color) -> color: color — Цвета со сдвинутым тоном, более или менее насыщенные, светлее или темнее, с большей или меньшей контрастностью. Настройки: hue: float -180..180° = 0; saturation: float 0..3 = 1; brightness: float 0..3 = 1; contrast: float 0..3 = 1.
- TerrainLayers(under?: terrain, layer.<name>?: mask) -> terrain: terrain, color: color — Местность (материал блоков) каждого места по маскам: базовая местность и слои, наложенные поверх неё там, где говорят их маски, — столько, сколько нужно. Настройки: base: text = "Grass"; threshold: float 0..1 = 0.5; dither: float 0..1 = 0.3.
- SelectTerrain(terrain: terrain) -> mask: mask — Маска того, где лежит местность: 1 там, где местность — названная. Настройки: name: text = "Grass".

### Объединение {#combine}

- Mixer(in.<name>?: height, mask.<name>?: mask) -> height: height — Объединяет любое число рельефов или масок в один по заданному режиму, каждый вход через свою маску. Настройки: mode: "blend"|"add"|"subtract"|"max"|"min"|"multiply"|"average"|"difference"|"screen"|"overlay"|"power" = "max"; strength: float 0..1 = 1.
- Blend(in.<name>?: height, mask.<name>?: mask) -> height: height — Объединяет рельефы A, B, C и далее по заданному режиму, каждый через свою маску, если она задана. Настройки: mode: "add"|"subtract"|"multiply"|"max"|"min"|"average"|"difference"|"screen"|"overlay"|"replace" = "add"; strength: float 0..1 = 1.

### Геометрия {#geometry}

- Scatter(density?: mask, height?: height) -> points: points — Точки, разбросанные по местности в таком количестве, какого требует маска плотности, и никогда не ближе заданного интервала. Настройки: spacing: float 2..16384 блоков = 64; jitter: float 0..1 = 0.8; seed: seed (из id узла, если не указан).
- PointsToMask(points: points) -> mask: mask — Маска из дисков вокруг точек: 1 в пределах «Радиус» от любой из них, с плавным спадом до 0 на ширину Softness. Настройки: radius: float 0..4096 блоков = 8; softness: float 0..4096 блоков = 4.
- VillageSite(height?: height, area?: mask) -> squares: points — Где расположатся площади деревни: на ровной сухой земле области, по одной на каждый квартал. Настройки: houses: int 3..120 = 18; density: float 0.2..1 = 0.6; spread: float 0..1 = 0.5; flat: float 0..1 = 0.7; seed: seed (из id узла, если не указан).
- VillageRoads(height?: height, area?: mask, squares: points) -> roads: splines — Дороги деревни: главные, которые следуют рельефу между её площадями и ведут наружу, и боковые, отходящие от них. Настройки: pack: text = ""; road: "theme"|"dirt"|"premium"|"stone"|"planks" = "theme"; spread: float 0..1 = 0.5; width: int 0..9 = 0; theme: text = ""; seed: seed (из id узла, если не указан).
- VillageWalls(height?: height, area?: mask, roads: splines, squares?: points, buildings?: instances, fields?: footprints) -> walls: splines, towers: points, roads: splines — То, что окружает деревню в трёх блоках внутри её области: забор, живая изгородь, низкая стена или крепостные стены с башнями, с воротами там, где главная дорога пересекает ограду. Настройки: on: bool = true; style: "wooden-fence"|"spruce-fence"|"post-and-rail"|"hedge"|"flowering-hedge"|"low-stone-wall"|"dry-stone-wall"|"stone-and-fence"|"palisade"|"ramparts" = "wooden-fence"; pack: text = ""; theme: text = "".
- VillagePlots(squares: points, roads: splines) -> plots: footprints — Участки по обеим сторонам дорог деревни, каждый размером с желаемое здание и с дверью к дороге. Настройки: density: float 0.2..1 = 0.6; size_bias: float -1..1 = 0; pack: text = ""; theme: text = ""; seed: seed (из id узла, если не указан).
- VillageBuildings(height?: height, area?: mask, squares: points, roads: splines, walls?: splines, plots: footprints) -> buildings: instances, fields: footprints, roads: splines — Здание из набора на каждом участке, где для него хватает места, дверью к дороге: дома, церковь у площади, фермы с полями ближе к краю. Настройки: pack: text = ""; houses: int 3..120 = 18; size_bias: float -1..1 = 0; fields: float 0..1 = 1; mill: "auto"|"wind"|"water"|"none" = "auto"; max_slope: int 1..32 = 10; margin: int 0..8 = 1; theme: text = ""; seed: seed (из id узла, если не указан).
- VillageProps(height?: height, area?: mask, squares: points, roads: splines, walls?: splines, buildings: instances, fields?: footprints) -> props: instances, all: instances — Предметы обстановки деревни: торговые прилавки вокруг площади, фонари и скамейки вдоль дорог, сено и телеги у ферм, заборы вокруг полей. Настройки: pack: text = ""; props: float 0..1 = 0.5; theme: text = ""; seed: seed (из id узла, если не указан).
- VillageGround(height?: height, buildings: instances, fields?: footprints, roads?: splines) -> height: height, mask: mask — Рельеф, выровненный под зданиями и полями деревни, и маска того, что занимает деревня.

### Объёмы {#volumes}

- ReliefToVolume(height: height) -> volume: density — Грунт рельефа в виде объёма: вещество под его высотами, воздух над ними.
- SphereVolume(points?: points) -> volume: density — Шар или по шару вокруг каждой точки: зал, который нужно вырезать, валун, который нужно добавить. Настройки: x: float -1..2 стороны = 0.5; z: float -1..2 стороны = 0.5; y: float -2048..4096 блоков = 20; radius: float 0..4096 блоков = 16; squash: float 0.1..4 = 1; depth: float 0..4096 блоков = 0.
- BoxVolume() -> volume: density — Параллелепипед со скруглёнными рёбрами: комната, галерея, глыба камня. Настройки: x: float -1..2 стороны = 0.5; z: float -1..2 стороны = 0.5; y: float -2048..4096 блоков = 20; width: float 0..4096 блоков = 32; height: float 0..4096 блоков = 16; length: float 0..4096 блоков = 32; turn: float -180..180° = 0; rounding: float 0..4096 блоков = 2.
- TubeVolume(splines?: splines) -> volume: density — Туннель вдоль линий: пещера, повторяющая нарисованный путь, лавовая трубка, шахта. Настройки: path: curve [{ x, z }, …] (x, z от 0 до 1); y: float -2048..4096 блоков = 20; radius: float 0..4096 блоков = 4; depth: float 0..4096 блоков = 0; variation: float 0..1 = 0.3; seed: seed (из id узла, если не указан).
- NoiseVolume() -> volume: density — Сгустки трёхмерного шума, занимающие долю пространства: полости, губчатая порода, парящие острова. Настройки: share: float 0..1 = 0.2; scale: float 0..4096 блоков = 48; squash: float 0.1..4 = 0.6; seed: seed (из id узла, если не указан).
- CaveNoise(mask?: mask) -> volume: density — Шумовые пещеры игры в виде объёма — залы с колоннами, извилистые туннели, «лапша» — между двумя высотами, там, где говорит маска. Настройки: cheese: float 0..1 = 0.5; spaghetti: float 0..1 = 0.5; noodles: float 0..1 = 0.3; low: float -2048..4096 блоков = -56; high: float -2048..4096 блоков = 48; size: float 0.5..2 = 1; seed: seed (из id узла, если не указан).
- CombineVolumes(in.<name>?: density) -> volume: density — Объёмы как один: их объединение, один без остальных или их общая часть, при желании с плавным швом. Настройки: op: "union"|"subtract"|"intersect" = "union"; smooth: float 0..4096 блоков = 0.
- ShapeVolume(volume: density) -> volume: density — Объём, увеличенный или уменьшенный и сделанный шероховатым: каменные стены, которые не гладкие. Настройки: grow: float -64..64 блоков = 0; roughness: float 0..4096 блоков = 2; scale: float 0..4096 блоков = 8; seed: seed (из id узла, если не указан).
- LimitVolume(volume: density, mask?: mask, height?: height) -> volume: density — Объём, ограниченный двумя высотами или пространством под поверхностью, и там, где говорит маска. Настройки: low: float -2048..4096 блоков = -64; high: float -2048..4096 блоков = 320; fade: float 0..4096 блоков = 4; under: bool = true; cover: float 0..4096 блоков = 4.
- CaveLayer(mask?: mask) -> layer: layer — Пещеры в том виде, в каком их прорезает игра начиная с 1.18, — залы, туннели, «лапша», ущелья, вода и лава — там, где говорит маска. Настройки: amount*: float 0..1 = 1; cheese: bool = true; cheese_density: float 0..1 = 0.5; spaghetti: bool = true; spaghetti_density: float 0..1 = 0.5; noodles: bool = true; noodles_density: float 0..1 = 0.5; ravines: bool = true; ravines_density: float 0..1 = 0.3; low: float -2048..4096 блоков = -56; high: float -2048..4096 блоков = 319; chambers_high: float -2048..4096 блоков = 54; roof: int 0..64 = 6; openings: float 0..1 = 0.15; cheese_size: float 0.5..2 = 1; spaghetti_size: float 0.5..2 = 1; noodles_size: float 0.5..2 = 1; ravines_size: float 0.5..2 = 1; aquifers: bool = true; aquifer_density: float 0..1 = 0.35; aquifer_size: float 0.5..2 = 1; water_high: float -2048..4096 блоков = 56; lava: float 0..1 = 0.35; lava_under: float -2048..4096 блоков = 0; lava_floor: bool = true; lava_floor_y: float -2048..4096 блоков = -54; seed: seed (из id узла, если не указан).
- CaveBiome(mask?: mask) -> layer: layer — Пещерный биом — пышные пещеры, карстовые пещеры или глубокая тьма — между двумя высотами, там, где говорит маска. Настройки: biome: "lush"|"dripstone"|"deep_dark" = "lush"; low: float -2048..4096 блоков = -64; high: float -2048..4096 блоков = 40; amount*: float 0..1 = 1.
- MergeCaveLayers(in.<name>?: layer) -> layer: layer — Слои пещер (или пещерные биомы) как один: в каждом месте берётся самый сильный, а для пещерных биомов — все сразу, каждый на своих высотах. Настройки: mode: "stronger"|"both" = "stronger".

### Выходы {#outputs}

- MapOutput(height?: height, water?: height, albedo?: color, terrain?: terrain, biome?: biome, temperature?: mask, humidity?: mask, level.1.top?: height, level.1.bottom?: height, level.1.color?: color, level.2.top?: height, level.2.bottom?: height, level.2.color?: color, level.3.top?: height, level.3.bottom?: height, level.3.color?: color, level.4.top?: height, level.4.bottom?: height, level.4.color?: color, cover?: layer, objects?: layer, understory?: layer, pockets?: layer, caves?: layer, cave_biomes?: layer, annotations?: layer, structures?: instances, roads?: splines, volume.carve?: density, volume.add?: density, mask.flow?: mask, mask.wear?: mask, mask.deposition?: mask, mask.snow?: mask, mask.<name>?: mask) -> the map — Что граф передаёт карте: её поверхность, воду, покров, климат, жизнь, подземелье и маски; каждый вход необязателен. Настройки: active: bool = true; albedo_palette: "natural"|"rock"|"desert"|"snowy"|"every" = "natural"; paint_biomes: bool = false.

### Устаревшие (сохранены для графов первых предварительных версий 1.2; предпочтительнее узлы выше) {#legacy-kept-for-graphs-of-12s-first-previews-prefer-the-nodes-above}

- LegacyFloatingIslands() -> top: height, bottom: height, islands: mask — Острова из камня, парящие в воздухе: холмистый верх на отвесных боках над низом, свисающим вниз до острия. (симуляция) Настройки: altitude: float -64..4096 блоков = 230; spread: float 0..1000 блоков = 25; size: float 4..4000 блоков = 70; coverage: float 0..1 = 0.5; depth: float 0..10 = 1.3; seed: int 0..4294967295 = 11.
- LegacyOverhang(in: height) -> top: height, bottom: height — Карнизы, выступающие с вершин обрывов над пустотой внизу: каменная плита в виде её верха и низа. (симуляция) Настройки: reach: float 0..200 блоков = 10; thickness: float 1..200 блоков = 8; drop: float 1..400 блоков = 24; variation: float 0..1 = 0.6; seed: int 0..4294967295 = 12.
- LegacyRocks() -> out: height — Скалистые детали вокруг 0, чтобы добавить их к рельефу. (симуляция) Настройки: scale: float 2..8000 блоков = 90; height: float 0..1000 блоков = 12; sharpness: float 0..1 = 0.6; seed: int 0..4294967295 = 10.
- LegacyTectonicPlates() -> height: height, ranges: mask, faults: mask — Рельеф из тектонических плит: континенты и океаны, горы там, где плиты сталкиваются, рифты там, где они расходятся. (симуляция) Настройки: plates: text = "[]"; relief: float 0..4096 блоков = 170; width: float 1..20000 блоков = 260; roughness: float 0..1 = 0.6; sea: float -64..320 блоков = 63; seed: int 0..4294967295 = 7.
- LegacyWorldFile() -> height: height, water: mask, colour: color — Импортированный мир (.world из WorldPainter, .massif из Massif): его поверхность, вода и цвета. (симуляция) Настройки: path: file (.world, .massif, .png, .r16, .r32); low: float -4096..4096 блоков = 40; high: float -4096..4096 блоков = 220; fit: bool = true.
- LegacyErosion(in: height) -> height: height, flow: mask, deposits: mask, wear: mask — Вода, стекающая по склонам, переносит почву с высот в долины: промоины, сглаженные склоны, конусы выноса. (симуляция) Настройки: rain: float 0..20 = 1; erosion: float 0..1 = 0.3; deposition: float 0..1 = 0.3; capacity: float 0..64 = 4; evaporation: float 0..0.5 = 0.02; radius: float 1..64 блоков = 6; seed: int 0..4294967295 = 5.
- LegacyRivers(in: height, water_level?: height) -> height: height, rivers: mask, water: height — Реки, проложенные там, где течёт вода со всей местности, шире и глубже вниз по течению, врезанные в свои долины, с озёрами во впадинах, через которые они проходят. (симуляция) Настройки: threshold: float 0..1 = 0.55; depth: float 0..100 блоков = 5; width: float 1..400 блоков = 14; sea: float -10000..320 блоков = 63; banks: float 0..10 = 1; lakes: float 0..1 = 0.5.
- LegacyLakes(in: height) -> height: height, lakes: mask, water: height — Впадины, которые заполнила бы вода, заполненные: озёра и плоские днища долин. (симуляция) Настройки: amount: float 0..1 = 1; sea: float -10000..320 блоков = 63.
- LegacySea(in: height) -> height: height, water: mask, shore: mask — Уровень моря: где поверхность под водой, и её берег. (симуляция) Настройки: level: float -64..320 блоков = 62; shore: float 0..100 блоков = 4.
- LegacyFlow(in: height) -> mask: mask — Где вода местности течёт и собирается. (симуляция) Настройки: spread: float 0..1 = 0.5.
- LegacyAutoColor(height: height) -> colour: color — Естественные цвета только по рельефу: долины, луга, камень на крутых склонах, снег на вершинах. (симуляция) Настройки: palette: "temperate"|"alpine"|"desert"|"arctic"|"volcanic"|"tropical"|"lunar"|"martian" = "temperate"; snow_line: float -64..4096 блоков = 200; rock_slope: float 0..90° = 38; seed: int 0..4294967295 = 1.

### Композиты, поставляемые с Massif {#composites-shipped-with-massif}

- AlpineRange() -> height, snow, flow, wear, deposition, range, troughs, scree — Горная цепь вдоль нарисованной линии, выращенная её реками: заснеженный гребень, ветвящийся отрогами, долины, врезанные вверх по каждому склону и выпаханные в троги в вышине, промоины и осыпи на каждом склоне, равнины у подножия. Настройки: spine; seed; height 0..2000 = 220; base = 70; width = 2600; spurs; erosion 0..20 = 2; downcutting 0..1 = 0.35; glaciers 0..400 = 16; gullies 0..10 = 1; snowline = 210.
- ErodedMassif() -> height, flow, gullies, deposition, troughs, scree, rock — Горный массив, изношенный так, как изнашивает его эрозия в инструментах для рельефа: главная вершина и её гребни, большие долины, извивающиеся между ними, отроги, ледниковые троги, густые промоины и осыпи. Настройки: seed; base -64..320 = 40; height -64..2000 = 300; erosion 0..20 = 2.5; glaciers 0..400 = 20; gullies 0..10 = 1; scree 0..200 = 6.
- CanyonLands() -> height, flow, canyons, talus, scree, rock — Высокое плато, разрезанное реками на каньоны: одно главное ущелье, глубокое и широкое, его боковые каньоны сужаются, поднимаясь к столовым горам, стены со ступенями из твёрдых пластов породы, осыпи у их подножия и уцелевшие останцы. Настройки: path = [{"depth":0.6,"width":0.7,"x":0,"z":0.38},{"x":0.22,"z":0.52},{"x":0.42,"z":0.4},{"depth":1.1,"width":1.2,"x":0.62,"z":0.62},{"depth":1.2,"width":1.4,"x":0.82,"z":0.55},{"depth":1.2,"width":1.6,"x":1,"z":0.7}]; seed; plateau -64..2000 = 240; fall -1000..1000 = -40; width 16..16000 = 200; depth 0..2000 = 25; erosion 0..20 = 8; strata 0..128 = 24; scree 0..200 = 8.
- VillageGenerator(height?: height, area?: mask) -> height, structures, roads, taken, squares, plots, walls, fields — Деревня из набора строителя на местности: площади на ровной земле, дороги, следующие рельефу, здания, обращённые к ним, на выровненной земле, фермы с полями, предметы обстановки и, по желанию, стены. Настройки: pack; houses; size_bias; road; walls = false; wall_style; density; spread; flat; fields; props; mill; seed; theme; max_slope; margin; width.
- CaveSystem(height: height, area?: mask) -> caves, biomes — Игровые пещеры под рельефом — залы, туннели, «лапша», ущелья, водоносные слои и лавовое дно — с пышными пещерами под влажной землёй, глубокой тьмой под горами и карстовыми пещерами между ними. Настройки: seed; chambers; tunnels; noodles; ravines; size; low; high; entrances; aquifers; flooded; lava; lava_floor; lush; dripstone; deep_dark; mountains.

### Псевдонимы {#aliases}

`Add` = Blend(mode: "add"), `Average` = Blend(mode: "average"), `BillowNoise` = FractalNoise(style: "billow"), `Cells` = CellNoise, `ColourGradient` = ColorGradient, `ColourRamp` = ColorRamp, `Combine` = Blend, `Difference` = Blend(mode: "difference"), `DomainWarp` = Warp, `Fbm` = FractalNoise, `HydraulicErosion` = Erosion, `Max` = Blend(mode: "max"), `Min` = Blend(mode: "min"), `Multiply` = Blend(mode: "multiply"), `Noise` = FractalNoise, `Output` = MapOutput, `Overlay` = Blend(mode: "overlay"), `Perlin` = FractalNoise, `Remap` = Levels, `RidgedNoise` = FractalNoise(style: "ridged"), `Screen` = Blend(mode: "screen"), `Slope` = SlopeMask, `StreamErosion` = Erosion, `Subtract` = Blend(mode: "subtract"), `Voronoi` = CellNoise

## Примеры {#examples}

Альпийские горы: шум, эрозия, маски, группы и выходы:

```mscript
project "Alpine Mountains" {
    seed = 4268;

    group "Base Terrain" {
        color = #347a52;
        base = FractalNoise(scale: 2600, height: 700, base: 40, octaves: 9);
        ridges = RidgedNoise(scale: 1400, height: 500, seed: 7);
        mountains = Add(base, ridges, strength: 0.8);
        lifted = Levels(mountains, in_low: 40, in_high: 1200, out_low: 30, out_high: 300, gamma: 1.3);
    }

    group "Geology" {
        color = #8a6a3a;
        warped = Warp(lifted);
        eroded = StreamErosion(warped);
    }

    group "Environment" {
        color = #3a6ea5;
        slope = SlopeMask(eroded);
        flat = InvertMask(slope);
    }

    output height = eroded;
    output mask.flat = flat;
}
```

Компонент с вынесенными настройками, использованный дважды, и цикл:

```mscript
project "Twin peaks" {
    seed = 12;

    component MountainGenerator(seed: seed = 42, height: float = 800, roughness: float = 0.5) {
        label = "Mountain generator";
        expose height { label: "Mountain height"; min: 0; max: 2000; unit: "blocks"; }
        expose roughness { label: "Roughness"; min: 0.05; max: 0.95; }

        base = FractalNoise(seed: seed, height: height, roughness: roughness);
        ridges = RidgedNoise(seed: seed, scale: 900, height: 300);
        terrain = Max(base, ridges);
        output terrain;
    }

    west = MountainGenerator(height: 900, seed: 1);
    east = MountainGenerator(height: 600, roughness: 0.7, seed: 2);
    both = Max(west, east);

    // Three terraced copies, each finer than the last: loops build several nodes.
    for i in 0..3 {
        step[i] = Terraces(both, steps: 4 + i * 4);
    }
    output height = step[2];
}
```
