# Village packs

The **village brush** fills a selection with a village: buildings of a
theme, roads that follow the land and join them, props along the roads,
fields by the farms, and walls if you want them. It works with no pack at
all — its built-in themes are the game's own villages (plains, desert,
savanna, taiga, snowy), read from your game — and with packs that builders
make: folders of schematics and a small manifest.

This page is for the builders who make packs.

## A pack is a folder

```
Plains/                         the pack (here a pack of one theme)
  village.json                  its manifest (optional, see below)
  house/                        a type of building
    small_1.schem … small_8.schem
    medium_1.schem … medium_6.schem
  manor/                        large houses, farmhouses, manors
    farmhouse_1.schem
    manor_1.schem
  church/
    chapel.schem
    church.schem
  forge/
    blacksmith_1.schem
  tavern/
    inn_1.schem
  watchtower/
    tower_1.schem
  farm/                         barns: each may keep a field beside it
    barn_1.schem … barn_4.schem
  mill/
    windmill.schem
    watermill.schem             stands by water (see "Mills")
  well/
    well_1.schem
  market/                       stalls, set round the square
    stall_1.schem … stall_4.schem
  props/                        small things along the roads and by buildings
    lamppost_1.schem
    bench_1.schem
    hay_bales_1.schem
    cart_1.schem
  walls/                        the pieces of the walls (optional)
    tower.schem
    gate.schem
```

A pack may also hold several themes, each a folder of type folders
(`Medieval Towns/Countryside/house/…`, `Medieval Towns/Winter/house/…`),
the pack's `village.json` applying to all of them and a theme's own to that
theme.

A schematic may be a Sponge `.schem`, an MCEdit `.schematic`, a structure
block's `.nbt`, a Litematica `.litematic` or an Axiom `.bp`. A type is any
folder name: the brush knows `house`, `manor`, `church`, `forge`,
`watchtower`, `tavern`, `farm`, `stable`, `mill`, `well`, `market`,
`props` and `walls`, and takes any other (a `bakery`, a `guild_hall`) as a
type of its own, placed like a house unless the manifest says otherwise.
Any number of variants per type works; one is enough to start.

## Sizes

The size of a building is read from its footprint, its larger side:

| Class | Larger side | Usual types |
|---|---|---|
| small | up to 11 blocks | small houses |
| medium | 12 to 16 | medium houses, taverns, forges |
| large | 17 to 24 | manors, farmhouses, barns |
| huge | over 24 | a church up to 24 × 40, a castle |

The brush's **Houses** setting (smaller ↔ larger) and the Village
Generator's *Small ↔ large* move the village between these classes: toward
small it draws mostly small houses, toward large more medium and large ones
and more manors. Plots far from the square lean a little larger. The
manifest's `sizes` changes the limits.

The **pack check** compares each schematic with the sizes the list of
Plains builds gives each type (a watchtower 5 × 5 to 9 × 9, a well or a
stall 3 × 3 to 5 × 5, a tavern 12 × 12 to 18 × 18…) and says so when one is
outside them; the building is used as it is all the same.

## Conventions for the schematics

- **The entrance faces south** (+Z, toward the bottom of the map in
  Massif). The brush turns each building so that its entrance faces the
  road it stands on. Put the door — a door's lower half, or a fence gate —
  on the south wall, at floor level. A building whose entrance is on
  another side says so in the manifest (`"entrance": "east"`, for its type
  or for one file).
- **Foundations: 3 to 4 layers** under the floor, of stone, cobblestone or
  the like. The door stands on the floor, so the layers under the door are
  the foundation: the brush sinks them into the ground and levels the
  ground around the building to its floor; on a slope they show as a
  terrace wall. Props stand on the ground and have none.
- **Structure voids around** the building, not air: the land shows through
  them. Air carves: use it inside the rooms only.
- **No loose entities**: villagers and animals belong in the manifest
  (`"villagers"`), not in the schematic.
- Chests may keep their contents, or name a loot table (the game fills
  them when first opened). Signs, banners and item frames are kept.
- Keep each building within 48 × 48 blocks; a castle may be larger, and is
  then placed where the land has room for it.

## The manifest

`village.json`, in the pack's folder (for all its themes) or in a theme's
folder (for that theme), says what the brush cannot guess. Every field is
optional.

```json
{
  "name": "Plains",
  "author": "A builder",
  "description": "Half-timbered cottages, a chapel, a smithy.",
  "sizes": { "small": [7, 11], "medium": [11, 16], "large": [16, 24] },
  "types": {
    "house":      { "share": 0.55 },
    "manor":      { "share": 0.05, "max": 2, "prefer": "high_ground" },
    "church":     { "share": 0.04, "max": 1, "centre": true },
    "forge":      { "share": 0.05, "max": 2, "near": "market" },
    "tavern":     { "share": 0.04, "max": 1, "near": "market",
                    "files": { "inn_2.schem": { "entrance": "east", "weight": 2 } } },
    "watchtower": { "share": 0.03, "max": 2, "edge": true },
    "farm":       { "share": 0.12, "edge": true,
                    "field": { "size": [12, 24], "crops": ["wheat", "carrots", "potatoes"] } },
    "mill":       { "max": 1, "edge": true, "files": { "watermill.schem": { "water": true } } },
    "well":       { "max": 2, "centre": true },
    "market":     { "max": 4 }
  },
  "props": {
    "along_roads": ["lamppost", "bench"],
    "near": { "farm": ["hay_bales", "cart"], "market": ["cart"] }
  },
  "roads": {
    "main": { "width": 3, "blocks": { "minecraft:dirt_path": 4, "minecraft:coarse_dirt": 1 } },
    "side": { "width": 2, "blocks": { "minecraft:dirt_path": 3, "minecraft:grass_block": 1 },
              "edges": { "minecraft:coarse_dirt": 1 } }
  },
  "foundation": 3,
  "villagers": 1,
  "walls": { "height": 6, "block": "minecraft:stone_bricks", "towers": 40 }
}
```

| Field | What it says |
|---|---|
| `sizes` | The limits of the size classes (above). |
| `types.<type>.share` | Its share of the buildings: 0.55 makes about 55 % of them houses. |
| `types.<type>.max` | At most this many in a district (a church, a well). |
| `types.<type>.centre` | Placed near the middle of its district. |
| `types.<type>.edge` | Placed toward the edge of the village (farms, watchtowers, mills). |
| `types.<type>.near` | Placed near a building of that type (a forge near the market). Ignored when the pack has no such type. |
| `types.<type>.prefer` | `"high_ground"`: on the highest plots (a manor). |
| `types.<type>.place` | `"middle"`: in the middle of the first square, at the land's height there, rather than on a plot (a fountain); market stalls keep clear of it. |
| `types.<type>.field` | Each keeps a field behind it, away from the road: its side from and to, in blocks, and the crops drawn from (`wheat`, `carrots`, `potatoes`, `beetroots`). |
| `types.<type>.entrance` | The side its schematics' entrance is on, if not south. |
| `types.<type>.files.<file>` | One schematic's own `entrance`, `weight` (how often it comes up, 1 by default) and, for a mill, `water`. |
| `props.along_roads` | The props set along the roads, the first the most often (lampposts). |
| `props.near` | The props set beside the buildings of a type. |
| `roads.main`, `roads.side` | The blocks of the main and side roads with their weights, their `edges`' blocks if they differ, and their width. Default: the game's dirt path, 3 and 2 wide. |
| `roads.square` | A paving: its `width` is the squares' (5 to 31 blocks, default 9; the buildings of the centre stand two blocks off its edge and the market stalls on it, in rows along one or two of its free sides: on one line, two blocks between their plinths, facing its middle, never within four blocks of a door, on a lane or in its middle, a stall left out rather than crowded; those sides keep the stalls' room, the lanes going round it; it is laid level at its middle's height and edged all round with its `edges`); its `blocks` and `edges` cover the squares, then the streets out of them for `reach` blocks from a square's middle (default 14), fading into the roads' own blocks over `fade` more (default 12). Where a paved street climbs, a slab of its block makes the step; moss grows here and there in it. With a paving, the edges of the roads are ragged and the market stalls stand on low stone-brick plinths edged with slabs. Default: none. |
| `gardens` | `true`: flower beds and bushes along the walls of the buildings, clear of the doors and roads, and patches of moss a block further out. Default: `false`. |
| `foundation` | The layers under the floor of a building with no door found, if not 3. |
| `villagers` | Villagers per house (0 for none). |
| `walls` | Walls without pieces of their own: their height, their block, a tower every so many blocks. |

## How many of a type

`share` draws a type among the others plot by plot, and `max` holds it to
so many in a district. A type can also say how many a village has, by
rules of its own that add up:

```json
"church": { "rules": [{ "count": 1 }], "unique": true },
"chapel": { "rules": [{ "count": 1, "chance": 0.5, "min_village_size": 30 }] },
"tavern": { "count": [1, 2], "per": 40 }
```

- `count`: how many, a number or `[least, most]` drawn with the village's
  seed.
- `chance`: how likely the rule is to apply to a village, 0 to 1 (1 when
  not given).
- `min_village_size`: the rule applies only to villages with room for that
  many buildings or more.
- `max_village_size`: the rule applies only to villages with room for at
  most that many buildings (a well in a hamlet, a fountain past it).
- `per`: one more for every so many buildings the village has room for.
- A type the rules ask for comes before the others, but never at the
  houses' cost: one for each house at most, and a plot it does not fit is
  left to the others.
- One rule may be written on the type itself, as `tavern` above; several
  go in `"rules"`, and add up (one church in two plus three chapels:
  `"church": {"count": 1, "chance": 0.5}`, `"chapel": {"count": 3}`).
- `max_village`: at most so many in a village, whatever the rules draw.
- `"unique": true`, on a type or on one of its files, builds each schematic
  once at most in a village: a pool of churches is drawn without one twice.
  The pack check says so when the rules may ask for more than there are.

A type with rules is built as many times as they draw, before the others
fill the plots; a village whose rules draw none of it has none. The counts
a user asks for in the Village Generator come first. A building the
layout's `centre` places counts toward its type's rules.

## Markets, props and fields

- **Market stalls** (`market/`) stand round each district's square, facing
  it, up to the type's `max` (4 by default). Give `market` a `share` to
  have them placed along the streets like houses instead.
- **Props** (`props/`) are named by their file, the number after the last
  `_` dropped: `lamppost_1` and `lamppost_2` are both lampposts. Without a
  prop of a name, Massif builds a simple one of its own (a lamppost of
  fence and lantern, a bench of stairs, hay bales, a cart). The **Props**
  setting sets how many: none, a few, many.
- **Fields** are farmland with a row of water every nine, planted, and
  fenced (when props are on) with a gate toward the farm.

## Mills

A mill (`mill/`) stands toward the edge of the village, one at most. A
schematic with `water` (or with *water* in its name: `watermill.schem`)
stands within ten blocks of water; the others are windmills. The Village
Generator's *Mill* setting picks one: auto (a watermill when there is water
near, else a windmill), wind, water, or none.

## Walls

With **Walls** set to **Ramparts**, the village gets a wall round it,
inside its edge: corner towers where it turns, a tower every `towers` blocks
along it, a gate wherever a road crosses it. It follows the land. The other
styles (fences, hedges, low walls, a palisade) are Massif's own, of the
game's blocks, and take nothing from the pack.

The wall itself is of the manifest's block (stone bricks unless it says
otherwise), crenellated. Its towers and gates come from the theme's
`walls/` folder when it has them:

- `tower.schem` — a tower, its middle on the wall's line.
- `gate.schem` — a gate, the road passing through it north to south.

Without them, towers of the wall's block, five blocks across, with a floor
on top and a ladder up, and gates that are an arch over the road.

## Roads

The brush's **Roads** setting lays the pack's own road blocks (*Theme's*),
or one of four styles: dirt path, gravel (dirt path and gravel, coarse dirt
on the edges), stone (cobblestone, andesite, stone bricks, slabs where the
road climbs a block) or planks. Over narrow water, roads cross on planks.

## Layout steps (format v1)

A pack can ask the user to lay its village out before it is built: draw
its main roads, paint a rich district, close it with walls. It declares
these **steps** under `"layout"` in its `village.json`; the Village tool
lists them as a checklist and builds the village from what was drawn. A
pack with no `"layout"` asks nothing, as before: its village is laid in
its style inside its outline.

```json
"layout": {
  "version": 1,
  "steps": [
    { "id": "main_roads", "kind": "road", "role": "main", "name": "Main roads",
      "need": "required", "help": "Draw the roads the town grows along.",
      "ideal": { "count": [1, 4], "min_spacing": 40, "length": [40, 600] } },
    { "id": "secondary_roads", "kind": "road", "role": "secondary",
      "need": "default", "ideal": { "per_main": [1, 6] } },
    { "id": "walls", "kind": "enclosure", "role": "walls", "need": "optional" },
    { "id": "rich", "kind": "zone", "name": "Rich district", "need": "optional",
      "color": "#d4a73a",
      "zone": { "tag": "rich", "density": 0.45, "types": { "manor": 2, "house": 3, "church": 0.4 } },
      "ideal": { "share": [0.05, 0.3] } },
    { "id": "square", "kind": "point", "role": "square", "need": "default" }
  ]
}
```

`"version"` is the version of the format, **1** for this one. A later
Massif may read a format 2 as well; a pack of a format newer than the
Massif that opens it is laid in its style, with its steps left out and
said so in the pack check.

Each step has:

| Key | What it is |
| --- | --- |
| `id` | Unique in the pack. What the village keeps the user's drawing under: rename it and the drawings of villages already laid out are lost. |
| `kind` | `road` (a line), `zone` (painted), `enclosure` (an area closed by a line) or `point` (one place). |
| `role` | What it is to the village. Roads: `main` or `secondary`; enclosures: `walls` or another word; points: `square`, `gate` or another word. |
| `name`, `help` | What the checklist calls it and the line under it. |
| `need` | `required`: Build waits until it is drawn. `default` (the default): Massif makes it when nothing is drawn (it routes the roads, sets the square in the middle). `optional`: offered for the user to add, and nothing comes of it otherwise. |
| `color` | Its colour on the map, `#rrggbb`. |
| `ideal` | The pack's ideal values, below. |
| `zone` | For a zone: its `tag`, the `density` of building in it (0–1), and the building `types` it holds with their weights, in place of the village's shares. |

The ideal values are checked as the user draws, and never block Build:
off them, the step shows in yellow with what is off.

| Ideal value | Of | Checks |
| --- | --- | --- |
| `count` | any step | how many are drawn, `[least, most]` (or one number) |
| `min_spacing` | roads, points | the least distance in blocks between two of them; roads that cross or meet are not checked |
| `length` | roads, enclosures | the length in blocks of each line, `[least, most]` |
| `per_main` | secondary roads | how many for each main road, `[least, most]` |
| `share` | zones, enclosures | the part of the village they cover, from 0 to 1 |

Keys Massif does not know are left out and named in the pack check.
Nothing the user draws can make the check fail: a line of one point, a
zone outside the village, a wall that does not close are said in the
checklist and built as well as they can be.

### Variants for a zone

A schematic can be built only in some zones: give it `"zones"` in
`files`.

```json
"church": { "max": 2, "files": {
  "cathedral_rich_1.schem": { "zones": ["rich"] },
  "cathedral_rich_2.schem": { "zones": ["rich"] } } },
"house": { "files": { "harbour_1.schem": { "zones": ["harbour"] } } }
```

In a zone, a type is built from the variants for that zone if it has any,
and from those for no zone otherwise; out of every zone, only from those
for no zone. A variant for a zone the layout has no step for is never
built, and the pack check says so. `"zones"` on the type itself applies
to all its files.

The example pack, **Hautbourg**, declares every kind of step: main and
secondary roads, walls and inner walls, a rich district, a poor one, a
harbour, farmland, a square and gates.

### A village round a rallying point

A layout may ask for no more than a square, a step of kind `point` and
role `square`, and let Massif grow the rest round it:

```json
"layout": {
  "version": 1,
  "reach": 80,
  "steps": [
    { "id": "square", "kind": "point", "role": "square", "name": "Rallying point", "need": "required" },
    { "id": "main_road", "kind": "road", "role": "main", "name": "Main road", "need": "optional" }
  ],
  "centre": [
    { "type": "church", "faces": "square" },
    { "type": "town_hall", "beside": "church" }
  ]
}
```

- `"reach"`: how far in blocks the village spreads round what is drawn,
  8 to 512 (16 when not given, for villages of roads).
- `"centre"`: the buildings set round the first square before any house,
  in order, each of a type of the manifest, its door to the square.
  `"faces": "square"` takes a side of the square of its own (the second
  such building takes the side across); `"beside": "<type>"` the next side
  round from that building's; `"beside": "square"` the next free side.
- With a square and no secondary road drawn, lanes wind out of the square
  to `reach`, six to eight, between the buildings of the centre, each bent
  and following the land, most with a branch or two; a main road drawn is
  joined to the square by a lane if it does not pass by.

Massif's **Medieval** asks for a rallying point and, if one wants, a main
road: its church faces the square and its town hall stands beside it.

## Checking a pack

When a pack is added to the brush, Massif reads it and lists what is wrong
with it under **notes on the packs**, file by file:

- a building with no door on its entrance side (its entrance is then put
  in the middle of that side);
- a door on the lowest layer: no foundation;
- a building far larger or smaller than its type usually is;
- entities saved in a schematic;
- air round a building where structure voids belong;
- the same build saved twice;
- a type the manifest names with no folder;
- a file or manifest that cannot be read (left out).

`massif-cli village-check <pack>` prints the same, with what Massif read
of each type (how many variants of each size). `massif-cli
village-test-pack <dir>` writes a Plains pack of plain boxes at the sizes
above, to try the brush before the real builds are ready.

## Sizes of villages

The brush sizes the village by the selection: about 100 × 100 blocks gives
a hamlet of a handful of buildings round a well; 300 × 300, a village round
its square; 1000 × 1000, a town of several districts, each round its own
square, joined by main roads.
