<!-- source: 6c409afa69bbf61cf70229a2fa14abe051e47727 -->
# MassifScript {#massifscript}

MassifScript — это граф местности, записанный текстом. Скрипт строит ровно то же, что строит редактор Terrain Generator, — узлы, связи, настройки, рамки, композиты, вынесенные настройки и входы Map Output, — и результат открывается в редакторе как обычный граф, который можно двигать, менять и дополнять вручную. Любой граф можно записать обратно в виде скрипта.

Это не Lua-скрипты из **Файл ▸ Запустить скрипт…** (см. [scripting.md](scripting.md)), которые работают с картой. MassifScript лишь описывает граф узлов, создающий местность.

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

## В редакторе {#in-the-editor}

Кнопка **script** в правом верхнем углу графа (страница с `<>`) показывает панель **Script** рядом с графом (вместо него, если окно узкое).

- Сначала в ней граф, записанный в виде скрипта, и она следует за графом, пока вы ничего в ней не набрали.
- Набираемый текст проверяется на ходу: ошибки подчёркиваются красным, предупреждения — серым, и каждое перечислено под текстом со строкой и столбцом.
- **Применить** строит граф по скрипту одним шагом, который можно отменить. Узлы, которые уже были, остаются на своих местах; новые раскладываются слева направо, каждая группа в своей рамке.
- **Graph → script** (круговая стрелка) записывает граф в его текущем виде, заменяя набранное.
- **Copy for AI** (искорки) копирует руководство, которое можно вставить в любой чат с ИИ (ChatGPT, Claude, Mistral…): что такое MassifScript, его грамматика, каждый узел с его входами, выходами и настройками, примеры и открытый сейчас граф в виде скрипта. Вставьте его, затем скажите, чего вы хотите («альпийский хребет вокруг ледниковой долины, с реками»); вставьте полученный в ответ скрипт в панель и нажмите «Применить».
- Меню файла панели открывает и сохраняет файлы `.mscript`. Скрипт, импортирующий другие (`import "lib.mscript";`), читает их из той же папки.

## Язык {#the-language}

### Проект и местность {#project-and-terrain}

Скрипт — это один `project "Name" { … }`; инструкции могут стоять и на верхнем уровне без него. Внутри `seed = 4268;` — сид местности, `size = 8192;` — её сторона в блоках (если не указано, берётся сторона карты), а `sea_level = 62;` — её уровень моря.

Комментарии: `// to the end of the line` и `/* between these */`.

### Узлы {#nodes}

```text
name = NodeType(input, other_input, setting: value, …);
```

- **Входы** идут первыми — в порядке, в котором их перечисляет каталог, или по имени (`mask: m`).
- **Настройки** всегда указываются по имени. Неуказанные сохраняют значения по умолчанию.
- **`name`** становится id узла. Другие узлы принимают его как вход: `eroded` (его первый выход) или `eroded.flow` для другого из его выходов.
- Узел можно написать внутри аргументов другого: `forest = Blend(a, b, mask: InvertMask(slope));`. Его имя составляется из обоих: `forest_invert_mask`.
- Настройка, которой может управлять поле (отмечена * в каталоге), принимает узел: `FractalNoise(height: mountains_mask)`.
- Атрибуты после вызова дают узлу имя, показываемое в редакторе, заметку или отключают его (bypass):

  ```text
  soft = Blur(hills) { name: "Soft hills"; note: "for the coast"; bypass: true; };
  ```

У каждого узла реестра есть имя в CamelCase, составленное по текущему каталогу: `FractalNoise` (noise.fbm), `Erosion`, `SlopeMask`, `Levels`, `MountainRange`, `AlpineRange` (композит Massif)…

Псевдонимы звучат как слова, которыми пользуются люди. Некоторые задают собственные настройки:

- `Multiply`, `Add`, `Max`… — это Blend в соответствующем режиме.
- `RidgedNoise` — это FractalNoise в стиле ridged.
- `Remap` — это Levels; `DomainWarp` — это Warp; `HydraulicErosion` и `StreamErosion` — это Erosion.

Тип всегда можно вызвать по его id (`noise.fbm(…)`, `"massif:mountain"(…)`), и вызов создаёт последнюю версию типа: более старая версия вызывается через `@`, как `Erosion@1(…)` (Stream erosion из 1.2) или `Transform@1(…)`, и панель скрипта записывает её так же.

### Значения {#values}

- **Числа** с арифметикой: `+ - * / % ^`, скобки, сравнения, `&& || !`, `c ? a : b`. Функции: `min max abs sqrt floor ceil round pow clamp lerp sin cos tan exp ln` и `pi`.
- **Тексты**: `"ridged"`, соединяются через `+`.
- **Логические значения**: `true` и `false`.
- **Цвета**: `#347a52`.
- **Списки** (`[1, 2, 3]`) и **объекты** (`{ x: 0.3, z: 0.6 }`). Точки и кривые — это списки объектов, у которых `x` и `z` — доли стороны местности, от 0 до 1.

Все вычисления выполняются один раз, когда скрипт применяется: граф хранит их результаты.

### Переменные, условия и циклы {#variables-conditions-and-loops}

```text
const ranges = 3;
let height = 400;
for i in 0..ranges {
    ridge[i] = MountainRange(height: height, seed: i);
    height = height + 150;
}
if ranges > 2 { tallest = Max(ridge[1], ridge[2]); } else { tallest = Blur(ridge[0]); }
```

- Значения `const` нельзя изменить; значения `let` меняются через `name = …;`.
- `for v in 0..4` и `for v in [a, b, c]` повторяют свой блок. В цикле узлы получают имена с индексом: `ridge[i]` создаёт `ridge_0`, `ridge_1`…, а `ridge[i - 1]` читает один из них.
- Циклы и условия лишь решают, что будет построено. В самом графе циклов нет.

### Группы {#groups}

```text
group "Geology" {
    color = #8a6a3a;
    description = "Erosion and rivers";
    …
}
```

Группа — это рамка вокруг написанных внутри неё узлов. Группы могут быть вложенными. Группу можно написать ещё раз ниже с её id (`group geology "Geology" { … }`), чтобы добавить в неё узлы; id составляются из заголовков (`geology`, `base_terrain`).

### Выходы {#outputs}

`output height = eroded;` подаётся на вход «Высота» узла Map Output. Карта принимает:

- `height` и `water`;
- `albedo`, `terrain`, `biome`, `temperature` и `humidity`;
- `cover`, `objects`, `understory`, `pockets`, `caves`, `cave_biomes` и `annotations`;
- `structures` и `roads`;
- `volume.carve` и `volume.add`;
- любую маску как `mask.<name>`.

Понимаются и несколько распространённых слов: `terrain`, которому передан рельеф, означает высоту, `vegetation` — объекты.

### Компоненты {#components}

Компонент — это композитный узел, записанный в скрипте:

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

- Параметры с типом сокета — его **входы**: height, mask, color, vector, terrain, biome, layer, points, splines, footprints, instances, density. `?` делает вход необязательным.
- Параметры с типом `float`, `int`, `bool`, `seed`, `choice`, `string` или `value` — **настройки**, которые он выносит наружу. Его узлы получают их как значения. Одна настройка может питать настройки нескольких узлов, как `seed` выше.
- `expose name { … }` задаёт, как отображается настройка: `label`, `help`, `min`, `max`, `soft` (диапазон ползунка, `[0, 500]`), `unit`, `control`, `category`, `advanced`, `default`. Для входа он задаёт подпись и справку входа.
- `label`, `category`, `summary` описывают компонент в библиотеке.
- `output name;` (или `output name = node;`) даёт ему выход. Используйте его как любой узел, а другой выход читайте через `west.name`.

Он становится композитом документа (`project:MountainGenerator`), который редактор открывает и редактирует так же, как созданный через ⌘G.

### Импорт {#imports}

`import "lib.mscript";` сначала выполняет другой скрипт, путь к которому указывается относительно импортирующего: его компоненты, константы и узлы становятся частью текущего. Файл читается один раз, сколько бы раз его ни импортировали.

## Ошибки {#errors}

Сообщения об ошибках говорят, где ошибка и что имелось в виду:

```text
3:12: unknown node “FractalNoize” (did you mean “FractalNoise”?)
5:30: Levels has no setting “gama” (did you mean “gamma”?)
7:15: wrong type: “layers” gives a terrain, but Blur's input “in” takes a height
9:1: expected “;” at the end of the statement, found “b”
```

Настройка вне своего диапазона вызывает предупреждение: её значение возвращается в диапазон, как это делает редактор.

## Каждый раз тот же граф {#the-same-graph-every-time}

Один и тот же скрипт всегда создаёт один и тот же граф: id узлов — это имена из скрипта, а узлы, созданные внутри аргументов или циклов, получают имена по месту, где они написаны. Если записать граф в виде скрипта и применить этот скрипт, получится тот же граф: его узлы, настройки, связи, имена, заметки, рамки и композиты. Скрипт, написанный вручную, может использовать циклы, константы и импорт: созданный им граф хранит их результаты, а обратная запись этого графа даёт скрипт уже без них.

## В командной строке {#on-the-command-line}

```text
massif-cli mscript guide [--graph graph.json]   # the guide to paste into an AI chat
massif-cli mscript guide --reference            # the language and the catalogue alone
massif-cli mscript build in.mscript out.json    # a script made into a terrain graph
massif-cli mscript check in.mscript             # what is wrong in a script, line:column
massif-cli mscript decompile graph.json         # a graph written as a script
```

[massifscript-reference.md](massifscript-reference.md) — справочник, который содержит руководство: каждый узел под его именем в скрипте, сгенерированный по реестру.

## Для инструментов {#for-tools}

`massif_terrain::mscript` создан для вызова из других программ. **MCP-сервер**, который позволил бы ИИ-ассистенту напрямую читать, строить и изменять открытый в Massif граф, запланирован, но пока не выпущен: сейчас путь такой — **Copy for AI** и вставка ответа в панель Script, а `massif-cli mscript` обслуживает инструменты в командной строке. То, что будет вызывать такой сервер, уже есть:

- `compile` выдаёт граф, шаги, из которых он строится, и ошибки с их строкой и столбцом.
- `decompile` выдаёт текст графа.
- `guide` и `reference` выдают документацию.
- `names` сопоставляет имена в CamelCase с типами узлов и обратно.

Шаги — это операции редактирования `massif_terrain::format::Op`, которые используют редактор и `massif-cli terrain patch`, поэтому скрипт, редактор и модель изменяют один и тот же граф одинаково.
