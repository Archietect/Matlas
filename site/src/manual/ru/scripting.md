<!-- source: ee945e56ee17654829ccad89bf017dc4fdf1c1ee -->
# Скрипты {#scripts}

[← Назад к README](../README.md)

Massif запускает скрипты на карте: **скрипты WorldPainter на JavaScript как
есть** и скрипты, написанные для **собственного API Massif на Lua**. Скрипт
применяет сотни масок, считает суммы по высотам и рекам, проверяет карту
перед экспортом или создаёт карту с нуля — то, что делают вручную, только
повторённое.

- [Запуск скрипта](#running-a-script)
- [Скрипты WorldPainter](#worldpainter-scripts)
- [Собственный API Massif на Lua](#massifs-own-api-in-lua)
- [Примеры](#examples)
- [К чему может обращаться скрипт](#what-a-script-may-touch)
- [Скорость](#speed)
- [Как Massif проверяет, что даёт карту WorldPainter](#how-massif-checks-it-gives-worldpainters-map)

Переходите с WorldPainter? На странице [Переход со скриптов WorldPainter](coming-from-worldpainter-scripts.md)
перечислено, что совпадает, что отличается и чего Massif пока не делает.

## Запуск скрипта {#running-a-script}

**В Massif: Файл ▸ Запустить скрипт…** выбирает скрипт (`.lua` для
собственного API Massif, `.js` для WorldPainter) и открывает его в диалоге: его имя и описание, параметры, которые называет его дескриптор (см.
ниже), и аргументы, по одному на строку. **Запустить** запускает его на
открытой карте в фоне: то, что он печатает, появляется в диалоге по мере
вывода, предупреждения — серым, ошибки — красным с указанием **строки и
столбца**; полоса показывает, сколько сделано, а **Стоп** его останавливает.
Скрипт работает с копией карты: когда он закончит, то, что он изменил,
возвращается как **один шаг отмены** («Правка ▸ Отменить» откатывает весь
запуск); скрипт, который упал или был остановлен, оставляет карту как была.
**Запустить снова** перечитывает файл, так что скрипт можно править рядом с
Massif и запускать ещё раз.

Открытая карта — это `world` скрипта WorldPainter, а показанное измерение —
его `dimension`, как в «Tools ▸ Run Script» WorldPainter; в Lua это
`massif.map`.

**В командной строке:**

```bash
massif-cli script my-script.lua first-argument second-argument
```

Всё, что идёт после скрипта, — его аргументы (`arguments`, `argv`).
Параметры идут перед скриптом:

| Параметр | Что делает |
|---|---|
| `--world <map>` | открывает карту (`.massif` или `.world` из WorldPainter) как `world` скрипта |
| `--out <map.massif>` | сохраняет эту карту, если скрипт завершился успешно |
| `--param name=value` | задаёт параметр дескриптора скрипта (остальные получают значение по умолчанию) |
| `--allow <folder>` | разрешает скрипту пользоваться и файлами в этой папке |

Она печатает то, что печатает скрипт, предупреждения и ошибки — в
стандартный поток ошибок со строкой, и завершается кодом `exit(code)`
скрипта, 1 при ошибке, иначе 0.

### Дескриптор {#the-descriptor}

Скрипт называет свои параметры в комментариях в начале, как это делают
скрипты WorldPainter (`//` в JavaScript, `--` в Lua); диалог «Запустить
скрипт» запрашивает их:

```js
// script.name=Frost up high
// script.description=Frost over the land above a height.
// script.param.above.type=integer
// script.param.above.default=120
// script.param.above.description=Lowest height with frost
// script.param.mask.type=file
// script.param.mask.optional=true
// script.hideCmdLineParams=true
var high = wp.createFilter().aboveLevel(params['above']).go();
```

Типы: `string`, `integer`, `percentage`, `float`, `boolean` и `file`;
у каждого параметра могут быть `description` (показывается при наведении),
`displayName`, `default` и `optional=true`. `script.hideCmdLineParams=true`
скрывает поле аргументов.

## Скрипты WorldPainter {#worldpainter-scripts}

Скрипт WorldPainter работает как есть: его объект `wp`, его операции,
завершаемые `go()`, и объекты Java, к которым обращаются скрипты.

```js
var heightMap = wp.getHeightMap().fromFile('heightmap.png').go();
var world = wp.createWorld().fromHeightMap(heightMap).go();
var frost = wp.getLayer().withName('Frost').go();
wp.applyHeightMap(heightMap)
    .toWorld(world)
    .applyToLayer(frost)
    .fromLevels(0, 119).toLevel(0)
    .fromLevels(120, 255).toLevel(1)
    .go();
var river = wp.getLayer().fromFile('River.layer').go();
var mask = wp.getHeightMap().fromFile('rivermask.png').go();
wp.applyHeightMap(mask).toWorld(world).applyToLayer(river).fromLevels(1, 255).toLevel(1).go();
wp.saveWorld(world).toFile('output.world').go();
```

Что есть в Massif из API WorldPainter:

| Вызов | В Massif |
|---|---|
| `wp.getHeightMap().fromFile(f)[.selectRedChannel() …].go()` | PNG (любая разрядность, палитры — как их индексы, как читает Java), TIFF, BMP, JPEG |
| `wp.applyHeightMap(hm)`, `wp.applyLayer(l)`, `wp.applyTerrain(i)` с `toWorld`, `applyToLayer`, `applyToTerrain`, `fromLevel(s)`, `fromColour`, `toLevel(s)`, `toTerrain`, `setAlways`/`setWhenHigher`/`setWhenLower`, `scale`, `shift`, `withFilter`, `applyToSurface`/`Nether`/`End` | все, так же как их отображает WorldPainter |
| `wp.createFilter()` с `aboveLevel`, `belowLevel`, `feather`, `aboveDegrees`, `belowDegrees`, `onlyOn…`/`exceptOn…` (местность, слой, `withValue`, `orHigher`, `orLower`, биом, автоматические биомы, вода, суша), `inSelection`, `outsideSelection` | все, кроме `onlyOnAutoBiome(id)` и `exceptOnAutoBiome(id)` |
| `wp.getLayer()` `.withName(n)` (Frost, Lava, Void, Deciduous, Pine, Jungle, Swamp, Annotations, Biomes, Caverns, Chasms, Caves, деревья из набора деревьев), `.fromFile(f)` (`.layer`), `.fromWorld(w).withName(n)` | такими, какими их делает импорт `.world` |
| `wp.getTerrain().fromFile(f)`, `wp.installCustomTerrain(t).toWorld(w)[.inSlot(n)]` | свои местности |
| `wp.createWorld().fromHeightMap(hm)` с `scale`, `shift`, `fromLevels`, `toLevels`, `withWaterLevel`, `withMapFormat`, `withLowerBuildLimit`, `withUpperBuildLimit` | как импортёр WorldPainter |
| `wp.getWorld().fromFile(f)` | `.world` из WorldPainter или `.massif` |
| `wp.saveWorld(w).toFile(f)` | записывает `.massif` (рядом с указанным именем) |
| `wp.exportWorld(w)[.toDirectory(d)]` | экспортирует в Minecraft |
| `wp.getMapFormat()`, `wp.getBiomeId()`, `wp.version`, `wp.interrupted`, `wp.checkForInterrupt()` | да |
| `world` и `dimension`: высоты, уровни воды, местности, значения слоёв, уклон, протяжённость, тайлы | те вызовы, которые делают скрипты (`getHeightAt`, `setHeightAt`, `getWaterLevelAt`, `getTerrainAt`, `setLayerValueAt`, `getExtent`, `isTilePresent`…) |
| `org.pepsoft.worldpainter.Terrain`, `….layers.Annotations.INSTANCE` и другие стандартные слои, `Java.type(…)` от них | да |
| `print`, `console.log`/`warn`/`error`, `arguments`, `argv`, `argc`, `params`, `scriptDir`, `exit(code)` | да |

Обо всём остальном сообщается, когда скрипт это вызывает, — `wp.mergeWorld() is not
supported yet`, `dimension.getLayersAt() is not supported yet`, `The Java
class java.io.File is not supported yet` — и скрипт останавливается на этом
месте с указанием строки: ничего не пропускается молча.

Язык — современный JavaScript (QuickJS), на котором без изменений работают
старые скрипты WorldPainter (написанные для ECMAScript 5.1 из Nashorn).

## Собственный API Massif на Lua {#massifs-own-api-in-lua}

Скрипты для самого Massif пишутся на **Lua** (Luau, Lua из Roblox:
Lua 5.1 с типами, которые можно добавлять, `--!strict`, и ещё несколькими
удобствами). Скрипт `.lua` запускается так же, как `.js`: «Файл ▸ Запустить
скрипт…» или `massif-cli script my.lua arguments…`. Там, где API WorldPainter
идёт столбец за столбцом, API Massif читает и пишет **сразу прямоугольник
столбцов**, сетку, так что скрипт по всей карте делает несколько вызовов, а
не миллионы.

```lua
-- Frost over the high land of the open map.
local map = massif.map
local frost = map:layer("Frost")
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    local cover = map:get("cover", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] and h[i] > 150 then
            cover[i] = frost.id
        end
    end
    map:set("cover", x0, z0, x1, z1, cover)
    if massif.cancelled() then return end
end
```

### Карты {#maps}

| | |
|---|---|
| `massif.map` | карта, открытая в Massif (в «Файл ▸ Запустить скрипт…»), `nil` в командной строке, если её не задаёт `--world` |
| `massif.open(file)` | `.massif` или импортированный `.world` из WorldPainter |
| `massif.create{ width, depth, landform, seed, seaLevel, minY, maxY, … }` | новая карта, как её делает «Файл ▸ Новый мир» (`landform`: `"flat"`, `"plains"`, `"hills"`, `"mountains"`, `"islands"`) |
| `map.name`, `map.seed`, `map.sea_level` | чтение и запись |
| `map.spawn` | где появляются игроки, `{ x, y, z }`: чтение и запись (`map.spawn = { x = 0, y = 80, z = 0 }`) |
| `map:bounds()` | `x0, z0, x1, z1`: блоки, которые покрывает карта, `x1` и `z1` — за последним |
| `map:tiles()` | для `x0, z0, x1, z1 in map:tiles()`: каждый тайл размером 128 × 128 блоков |
| `map:dimension("nether")` | Нижний мир той же карты (или `"end"`, `"surface"`) |
| `map:info()` | таблица: имя, зерно, уровень моря, точка появления, измерения и их границы |
| `map:save(file)` | записывает `.massif` |
| `map:export(folder, { version = "1.21.11" })` | экспортирует в Minecraft |

### Столбцы прямоугольниками {#columns-by-rectangles}

`map:get(kind, x0, z0, x1, z1)` даёт **сетку** столбцов прямоугольника;
`map:set(kind, x0, z0, x1, z1, values)` записывает её обратно (сетку,
таблицу чисел или одно число для всех). Сетка читается и пишется как `g[i]`
(от 1 до `#g`, ряд за рядом, сначала `x`) или `g:at(x, z)` и `g:set(x, z, v)`
в координатах карты; `nil` — столбец, которого на карте нет (а при записи —
столбец, который надо оставить как есть). `g.width`, `g.depth`, `g.x0`,
`g.z0`; и, без цикла в скрипте, `g:sum()`, `g:min()`, `g:max()`,
`g:count(v)`, `g:fill(v)`, `g:copy()`.

| Вид | Значения |
|---|---|
| `"height"` | y верхнего блока (в том числе дробный) |
| `"water"` | y верхнего блока воды; `nil` там, где воды нет (запишите `-math.huge`, чтобы убрать воду) |
| `"terrain"` | номера местностей карты: `map:terrain_id("Grass")`, `map:terrains()` |
| `"biome"` | номера биомов (0 — автоматический): `map:biome_id("plains")`, `map:biomes()` |
| `"cover"`, `"trees"`, `"understory"`, `"pockets"` | слой этого слота (0 — нет): `map:layer("Frost")` даёт `{ kind = "cover", id = … }`, `map:layers()` — все слои |
| `"annotations"` | от 0 до 15, цвета WorldPainter |
| `"sizes"` | размер дерева, от 0 (любой) до 4 |
| `"selection"` | от 0 до 255, только чтение |

`map:height(x, z)` и `map:set_height(x, z, h)` читают и пишут один столбец.

### Местности, покровы и слои объектов {#terrains-ground-covers-and-object-layers}

Скрипт создаёт собственные местности и слои карты, как это делают панели
«Местность» и «Слои». Каждый из них определяется по имени: если у карты уже
есть элемент с таким именем, он переопределяется, его номер сохраняется, а
то, что скрипт не указал, остаётся как было.

```lua
local map = massif.map
local floor = map:add_terrain{ name = "Forest floor", group = "Forest", strata = {
    { blocks = { "podzol", { "grass_block", 3 }, "coarse_dirt" }, depth = 1, mix = "patches", size = 6 },
    { blocks = { "dirt" }, depth = { 3, 5 } },
} }
local meadow = map:add_cover{ name = "Meadow", plants = { { "short_grass", 8 }, { "poppy", 1 } }, density = 0.6 }
local oaks = map:add_objects{ name = "Oaks", files = { "trees/oak1.schem", "trees/oak2.schem" }, density = 0.5 }
map:add_objects{ name = "Pine", spacing = 9, density = 0.8 }   -- retunes the map's Pine
local x0, z0, x1, z1 = map:bounds()
map:set("terrain", x0, z0, x1, z1, floor)
map:set("cover", x0, z0, x1, z1, meadow.id)
map:set("trees", x0, z0, x1, z1, oaks.id)
```

Блоки называются по их ID, `minecraft:` подставляется, если пространство
имён не указано (`"podzol"`, `"minecraft:snow[layers=2]"`, `"conquest:silt"`),
по отдельности (с весом 1) или как `{ block, weight }`. Цвет — это
`{ r, g, b }`.

`map:add_terrain{ … }` даёт номер местности для `map:set("terrain",
…)`:

| | |
|---|---|
| `name` | её имя (обязательно) |
| `strata` | её слои от поверхности вниз, каждый `{ blocks = …, depth = n or { least, most }, mix = …, size = … }`; под последним идёт природный камень |
| `mix` | `"grain"` (каждый блок сам по себе, по умолчанию), `"patches"` (пятна размером около `size` блоков, по умолчанию 4) или `"beds"` (горизонтальные пласты, каждый блок толщиной в свой вес) |
| `group` | её категория в панели «Местность» (по умолчанию `"Custom"`) |
| `color` | её цвет на карте (по умолчанию — цвет её верхнего блока) |

`map:add_cover{ … }` даёт `{ kind = "cover", id = … }` для
`map:set("cover", …)`:

| | |
|---|---|
| `name`, `plants` | его имя и его блоки с весами (для нового покрова обязательны оба) |
| `density` | доля столбцов, где что-то растёт, от 0 до 1 (0.5) |
| `height` | как высоко он растёт, `{ least, most }` блоков (тростник, кактус) |
| `soil_only` | только на почве, как нужно растениям (true) |
| `underwater` | под водой, а не в воздухе (false) |
| `color` | его цвет на карте |

`map:add_objects{ … }` даёт `{ kind = "trees", id = … }` для
`map:set("trees", …)` или `"understory"`:

| | |
|---|---|
| `name` | его имя (обязательно) |
| `files` | его объекты, прочитанные из файлов `.schem`, `.schematic`, `.bp`, `.litematic` или `.nbt`, которыми скрипту можно пользоваться; если не указано, слой с этим именем перенастраивается и сохраняет свои объекты (в том числе из набора деревьев) |
| `density` | доля мест, где стоит объект, от 0 до 1 |
| `spacing` | `"canopy"` (по кронам, как у импортированных объектов) или сторона квадратов сетки в блоках |
| `gap` | при расстановке по кронам — наименьшее расстояние между двумя стволами |
| `rotate`, `mirror` | поворот на случайную четверть оборота, отражение |
| `soil_only`, `underwater` | только на почве; под водой |
| `sink` | на сколько блоков они уходят в землю |
| `replace` | их блоки заменяют землю, до которой достают |
| `understory` | слой подлеска, растущий под деревьями |
| `color` | его цвет на карте |

### Маски из изображений {#masks-from-images}

`map:import_mask(file, options)` рисует там, где изображение «включено»: то,
что скрипты WorldPainter делают через `applyHeightMap`, но в терминах самого
Massif и так же быстро (600 масок 4096² на карте 4096² менее чем за 3 секунды).

```lua
local map = massif.map
local x0, z0 = map:bounds()
map:import_mask("rock.png", { paint = "terrain", value = map:terrain_id("Rock"), x = x0, z = z0 })
map:import_mask("pines.png", { paint = "trees", value = map:layer("Pine").id, threshold = 0.25 })
map:import_mask("relief.png", { paint = "height", black = 40, white = 200 })
```

| Параметр | |
|---|---|
| `paint` | `"terrain"`, `"biome"`, `"cover"`, `"trees"`, `"understory"`, `"pockets"`, `"sizes"`, `"annotations"`, `"water"` или `"height"` |
| `value` | что рисуется: номер местности, биома или слоя, цвет пометки (от 1 до 15), уровень воды |
| `threshold` | с какого значения пиксель считается включённым: с этой доли белого (от 0 до 1, по умолчанию 0.5) |
| `invert` | вместо этого включены тёмные пиксели |
| `black`, `white` | для `"height"`: высоты, которые дают чёрный и белый, серые — между ними |
| `x`, `z` | куда попадает левый верхний угол изображения (по умолчанию 0, 0, как в WorldPainter) |
| `scale` | блоков на пиксель (по умолчанию 1) |
| `channel` | `"red"`, `"green"` или `"blue"` цветного изображения (по умолчанию первый) |

Маски ждут, пока карту не прочитают, не сохранят или пока скрипт не
закончится, а затем читаются параллельно, так что сотни масок занимают
секунды.

### Вся карта {#the-whole-map}

`map:whole_map(name, settings)` запускает один из проходов «Правка ▸ Вся
карта»: `"erosion"`, `"thermalErosion"`, `"smooth"`, `"sharpen"`,
`"terraces"`, `"strata"`, `"lakes"`, `"rivers"`, `"scaleAndRaise"`, с
настройками его диалога по имени (`{ rain = 1.5 }`, `{ radius = 4 }`,
`{ scale = 1.2, shift = 10 }`); неуказанные сохраняют значения диалога.
`map:select(x0, z0, x1, z1)` выделяет прямоугольник (`map:select(nil)` —
снимает выделение).

### Выполнение {#the-run}

`print(…)` пишет в вывод диалога; `massif.warn(…)` — предупреждение.
`massif.progress(fraction, label)` двигает полосу прогресса;
`massif.cancelled()` сообщает, нажата ли кнопка «Стоп» (цикл всё равно
будет остановлен). `massif.args` — аргументы, `massif.params` — параметры
дескриптора, который в Lua пишется через `--`:

```lua
-- script.name=Frost up high
-- script.param.above.type=integer
-- script.param.above.default=150
local above = massif.params.above
```

Скрипты на Lua выполняются в песочнице: нет `io`, нет `os.execute`, нет
`require` файлов, глобальное окружение только для чтения; к файлам — только
через Massif и только к тем, к которым скрипту можно обращаться.

### Примеры {#examples}

Песок вдоль моря, не выше трёх блоков над ним:

```lua
local map = massif.map
local sand = map:terrain_id("Sand")
local sea = map.sea_level
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    local t = map:get("terrain", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] and h[i] >= sea - 2 and h[i] <= sea + 3 then t[i] = sand end
    end
    map:set("terrain", x0, z0, x1, z1, t)
end
```

Какая часть карты лежит выше заданной параметром высоты:

```lua
-- script.name=Land above
-- script.param.above.type=integer
-- script.param.above.default=200
local map, above = massif.map, massif.params.above
local high, all = 0, 0
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] then
            all += 1
            if h[i] > above then high += 1 end
        end
    end
end
print(string.format("%.1f %% of the land is above y %d", 100 * high / all, above))
```

Карта, созданная, размытая эрозией, сохранённая и экспортированная из командной строки (`massif-cli script make.lua`):

```lua
local map = massif.create{ width = 2048, depth = 2048, landform = "mountains", seed = 42 }
map.name = "Eroded range"
map:whole_map("erosion", { rain = 1.5 })
map:whole_map("rivers", {})
map:save("eroded.massif")
map:export(".", { version = "1.21.11" })
```

Столбцы, помеченные одним цветом пометок, превращаются в породу, а затем пометка стирается (цвета пронумерованы от 1 до 15 в порядке списка WorldPainter):

```lua
local map = massif.map
local rock = map:terrain_id("Rock")
local MARK = 1
for x0, z0, x1, z1 in map:tiles() do
    local a = map:get("annotations", x0, z0, x1, z1)
    local t = map:get("terrain", x0, z0, x1, z1)
    local changed = false
    for i = 1, #a do
        if a[i] == MARK then t[i] = rock; a[i] = 0; changed = true end
    end
    if changed then
        map:set("terrain", x0, z0, x1, z1, t)
        map:set("annotations", x0, z0, x1, z1, a)
    end
end
```

## К чему может обращаться скрипт {#what-a-script-may-touch}

Скрипт читает и пишет только:

- файлы в своей папке (и во вложенных папках);
- файлы и папки, которые ему переданы: параметр `file`, выбранный в диалоге,
  путь, переданный аргументом в командной строке, папка, разрешённая через
  `--allow`, а в командной строке — папка, из которой он запущен;
- папку `saves` Minecraft, чтобы экспортировать в неё карту.

Любой другой путь отклоняется с сообщением о том, как его разрешить. У
скриптов совсем нет доступа к сети, и они не могут запускать программы.

## Скорость {#speed}

Massif держит отображения скрипта, пока карту не прочитают, не сохранят или
пока скрипт не закончится, затем параллельно декодирует их изображения и
применяет их тайл за тайлом на всех ядрах, пропуская тайлы, на которые
изображение ничего не отображает. Измерено на карте 4096 × 4096, созданной
из карты высот, с 600 масками по 4096² пикселей на местности, лесами на
суше, инеем наверху и пометками:

| | Время | ЦП |
|---|---|---|
| WorldPainter 2.27 | 5 мин 55 с | 124 с |
| Massif, тот же скрипт WorldPainter | 8.0 с | 12.4 с |
| Massif, `map:import_mask` на Lua | 2.8 с | 8.6 с |

Карты скрипта WorldPainter совпадают столбец в столбец.

Собственные циклы скрипта по столбцам (`dimension.getHeightAt(x, y)` и
подобные) стоят около десятой доли микросекунды на вызов.

## Как Massif проверяет, что даёт карту WorldPainter {#how-massif-checks-it-gives-worldpainters-map}

Собственные тесты скриптов WorldPainter и скрипты, написанные так, как их
пишут создатели карт, — реки, выкопанные вычислениями по высотам, проверки
перед экспортом, шестьдесят масок с фильтрами, — один раз были запущены в
WorldPainter, а содержимое его карт сохранено в
`crates/massif-script/tests/wp/expected`: столбцы по местности, слою, биому,
пометке, воде и высоте. Тесты запускают те же скрипты в Massif и сравнивают.
Инструменты, которые их сделали, лежат в `crates/massif-script/examples`
(`compare`, `masks`); на странице [Переход со скриптов WorldPainter](coming-from-worldpainter-scripts.md)
перечислены найденные различия.
