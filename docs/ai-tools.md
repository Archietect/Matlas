# Massif for AI agents

An AI assistant can make Minecraft worlds with Massif: create a map, build a
terrain graph, look at the result, set the spawn and export it to Minecraft.
It goes through Massif's MCP server, `massif-cli mcp`, which speaks the Model
Context Protocol over its standard input and output. Every command of
`massif-cli` is one of its tools. The server works on files, not on the
window open in Massif: open the map it wrote to see it there.

## Adding the server

`massif-cli` comes in the release archives beside the app. A Massif built
on a Mac with `tools/install-macos.sh` has it inside the app, at
`/Applications/Massif.app/Contents/MacOS/massif-cli`. Give its full path.

**Claude Code**, from a terminal:

```bash
claude mcp add massif -- /path/to/massif-cli mcp
```

**Claude Desktop**: in Settings ▸ Developer ▸ Edit Config, add Massif to
`claude_desktop_config.json`, then restart Claude Desktop:

```json
{
  "mcpServers": {
    "massif": { "command": "/path/to/massif-cli", "args": ["mcp"] }
  }
}
```

Any other MCP client takes the same command: `massif-cli mcp`. On Windows the
path ends in `massif-cli.exe`. Paths given to the tools are files on this
computer, relative to the folder the client starts the server in. Absolute
paths are safest.

## The tools

| Tool | Does |
|---|---|
| `massif_new`, `massif_info`, `massif_verify` | Make a world; say what it holds; check the file. |
| `terrain_catalog`, `terrain_schema` | The node catalogue and the graph schema, a piece at a time (below). |
| `terrain_validate`, `terrain_patch` | Check a graph; edit it a step at a time. A graph can be a path or the JSON itself. |
| `terrain_render` | A graph's result, or one node's output, as a picture the assistant sees. |
| `terrain_build`, `terrain_migrate` | Build a graph into a world; print the graph a world keeps. |
| `massif_render`, `massif_cut` | A world from above in seven views, or cut at a height, as a picture. |
| `massif_stats`, `massif_probe`, `massif_analyse`, `massif_water` | What a world is made of; what the export writes at columns; the survival check; its water. |
| `massif_spawn` | Set the spawn on safe ground, or check it. |
| `massif_rivers`, `massif_lakes`, `massif_spring`, `massif_caves` | Rivers, lakes, a river from a source, caves over the whole map. |
| `massif_structure`, `massif_structure_checks`, `massif_village`, `massif_village_check` | The game's structures, villages, and their checks. |
| `massif_crop` | A part of a world as a world of its own. |
| `massif_script` | A Lua or WorldPainter script run on a world. |
| `mscript_guide`, `mscript_build`, `mscript_check`, `mscript_decompile` | MassifScript, the graph as text. |
| `massif_import_worldpainter`, `massif_import_minecraft` | Import a WorldPainter world or a Minecraft save. |
| `massif_export`, `massif_rules` | Export to a Minecraft save; the game rules a preset writes. |

Each tool's description gives an example call. A tool that changes a world
writes the file named `out`: give the same path as `world` to change it in
place. A call that fails says why, with the argument it probably meant.
Text longer than 96 KB is cut, and the whole of it saved to a file whose
path the call gives. Pictures come back as PNG images, and are also written
to `out` when it is given.

A usual session: `massif_new` → `terrain_catalog` (the index, then the nodes
needed) → a graph → `terrain_validate` → `terrain_render` (whole, then a node
or two to check their masks) → `terrain_build` → `massif_render` and
`massif_stats` → `massif_spawn` → `massif_export`.

The sections below describe the new commands under their command-line
names. Each tool takes the same arguments as the command, by name.

## Reading the node catalogue

The whole catalogue and the whole schema are each close to 1 MB. Ask for
them a piece at a time.

**`massif-cli terrain catalog --index`**: every type of node a graph can
name, and every composite Massif ships (`massif:alpine-range`…), one line each:
`type`, `family`, `summary`: 121 entries, about 25 KB. Read it first, then ask for the
types you need.

**`massif-cli terrain catalog --node <type>`**: one type alone: its
summary and help, its inputs and outputs with their socket types, every
setting (kind, default, range, unit, options) and a small example graph. The
type can be its id (`coast.island`), a versioned id (`erosion.hydraulic@2`),
its label (`Island`) or a composite (`massif:alpine-range`). A wrong name
gets "did you mean". Example:

```bash
massif-cli terrain catalog --node coast.island
```

**`massif-cli terrain schema --node <type>`**: the JSON Schema of one
node of that type. It is valid by itself.

**`massif-cli terrain schema --page <n> [--page-size KB] [--compact]`**:
the whole JSON Schema, in pages of about 60 KB. Each page is valid JSON.
Page 1 holds the graph and the definitions every node uses, and its
`x-page.pages` says how many pages there are. Pages 2 and on add the node
definitions under `$defs`. Merge the `$defs` of every page into page 1 to
get the whole schema. `--compact` writes each page on one line.

`massif-cli terrain catalog --json` and `terrain schema` with no option still
write the whole thing, for a reader that can take it.

## Seeing a world

**`massif-cli render <world.massif> <out.png> [--view V] [--area X,Z,SIZE] [--pixels N]`**:
the world seen from above, north up, as a PNG. Views:

| View | Shows |
|---|---|
| `relief` (default) | terrain colours lit from the north-west, water in blue |
| `height` | blue under the sea; green, yellow, brown, then white up to the highest ground |
| `biome` | each biome in its colour; the JSON lists them with their share |
| `terrain` | each terrain (the blocks of the ground) in its colour, water tinted; the JSON lists them |
| `water` | water in blue, darker where deeper; dry ground in grey |
| `trees` | dark green: a trunk; light green: a painted tree layer |
| `slope` | green: flat; yellow: 30°; red: 60° and steeper |

`--area X,Z,SIZE` draws a square of SIZE blocks whose north-west corner is
block X,Z. Up to 1024 blocks it draws one block per pixel, so a close-up shows
the map at the scale a player sees it. Without `--area` it draws the whole
map in 1024 pixels; `--pixels` changes that size. The JSON gives the
picture's area, its `blocks_per_pixel` and a key to its colours. Example:

```bash
massif-cli render isles.massif coast.png --view terrain --area 120,-60,128
```

```json
{"area":[120,-60,128,128],"blocks_per_pixel":1.0,"key":[{"colour":"#60943e","pct":99.7,"terrain":"Grass"},{"colour":"#7a7c76","pct":0.3,"terrain":"Rocky"}],"north":"up","out":"coast.png","pixels":[128,128],"view":"terrain","void":"#18181b"}
```

**`massif-cli terrain render <graph.json> <out.png> --node <id>[.<output>]`**:
one node's output in a graph, to check a mask or a shape before building the
world. A mask is drawn in greys (0 black, 1 white) and a height as lit relief.
A colour is drawn as it is, and terrains and biomes get one colour each. The
JSON gives the output's type, its `min`, `max` and `mean`. Example:

```bash
massif-cli terrain render island.json land.png --node island.land --pixels 512
```

```json
{"blocks_per_pixel":8.0,"max":1.0,"mean":0.294,"min":0.0,"node":"island.land","out":"land.png","pixels":[512,512],"type":"mask"}
```

`island.json` is the example `terrain catalog --node coast.island` gives. A
wrong output name says which ones the node has: `“island.mask” has no such
output: it gives island.height, island.land`.

No view from an angle or from the ground: the app's 3D renderer needs a
window and the app's materials, and the command line has neither yet.

## Setting the spawn

**`massif-cli spawn <world.massif> [<x> <z>] [--out FILE] [--exact] [--radius R]`**:
sets the world's spawn on column X,Z, one block above its ground, once a
player can stand there safely:

- the ground is dry: no water or lava over it;
- the block underfoot is not lava, magma, cactus, powder snow, fire or the like;
- no drop or wall of more than 2 blocks beside it;
- no tree within 2 blocks.

If the column asked is not safe, the spawn moves to the nearest safe column
within `--radius` blocks (64 by default). With `--exact`, nothing is written
and the command fails. The world is written in place, or to `--out`. With no
coordinates, the command checks the spawn the world already has and writes
nothing. Example:

```bash
massif-cli spawn isles.massif 10 10
```

```json
{"asked":[10,10],"moved_by":9.0,"safe":false,"spawn":[18,63,7],"was":[0,64,0],"why":"under water","written":true}
```

## Statistics

**`massif-cli stats <world.massif> [--area X,Z,SIZE] [--step N] [--bin N]`**:
what a world is made of, as JSON:

- `land_pct` and `water_pct` of the columns with ground; `void_pct` of the
  area, where the map has no tiles;
- `landmasses`: how many there are, and the 24 largest, each with its size
  in blocks, its share of the land, its centre, its bounding box and its
  highest point (a landmass is dry ground joined by its sides);
- `height`: min, 10th percentile, median, mean, 90th percentile, max, and a
  histogram in bars of `--bin` blocks (16 by default);
- `biomes` and `terrains`: each with its area in blocks and its share;
- `trees`: the trunks standing, and the share of ground under a painted tree
  layer.

It samples every block up to 4096 blocks a side, and every few blocks past
that. `--step` sets the spacing, and `blocks_per_sample` says what was used.
Example:

```bash
massif-cli stats isles.massif
```

On a world of 512 × 512 blocks made with `massif-cli new isles.massif --size 4x4 --landform islands --seed 7` (it takes 0.07 s):

```json
{"area":[-256,-256,512,512],"blocks_per_sample":1.0,"columns":262144.0,"sea_level":63.0,"void_pct":0.0,"land_pct":43.2,"water_pct":56.8,
 "biomes":[{"biome":"minecraft:ocean","blocks":107785.0,"pct":41.1},{"biome":"minecraft:plains","blocks":104106.0,"pct":39.7},{"biome":"minecraft:deep_ocean","blocks":30233.0,"pct":11.5},{"biome":"minecraft:beach","blocks":19478.0,"pct":7.4},{"biome":"minecraft:stony_peaks","blocks":542.0,"pct":0.2}],
 "height":{"min":38.0,"p10":38.0,"median":60.0,"mean":65.0,"p90":99.0,"max":112.0,"bin":16,"histogram":[{"from":32,"to":47,"pct":25.0},{"from":48,"to":63,"pct":35.1},{"from":64,"to":79,"pct":15.5},{"from":80,"to":95,"pct":12.5},{"from":96,"to":111,"pct":11.8}]},
 "landmasses":{"count":6,"under_64_blocks":0,"largest":[{"blocks":89236.0,"pct_of_land":78.8,"pct_of_area":34.0,"centre":[157,-42],"box":[19,-256,255,236],"highest":112.0},{"blocks":22240.0,"pct_of_land":19.6,"pct_of_area":8.5,"centre":[-184,-180],"box":[-256,-256,-53,-75],"highest":95.0}, …]},
 "terrains":[{"terrain":"Grass","blocks":104106.0,"pct":39.7},{"terrain":"Sand","blocks":88546.0,"pct":33.8},{"terrain":"Gravel","blocks":68950.0,"pct":26.3},{"terrain":"Rocky","blocks":542.0,"pct":0.2}],
 "trees":{"trunks":0,"painted_tree_layer_pct":0.0}}
```

## The other commands an agent uses

- `massif-cli terrain validate <graph.json>`: every mistake in a graph, with
  its path and the name it probably meant.
- `massif-cli terrain patch <graph.json> <edits.json>`: edits applied one at a time.
- `massif-cli terrain build <world.massif> <out.massif> --graph <graph.json>`:
  the graph built into a world.
- `massif-cli probe <world.massif> <x> <z>…`: what the export writes at given
  columns.
- `massif-cli analyse <world.massif>`: the survival check.
- `massif-cli export <world.massif> <folder>`: the Minecraft world.
