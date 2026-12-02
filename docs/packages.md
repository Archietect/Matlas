# Packages

A **package** is anything made for Massif that can be shared, installed,
updated and removed as one: a set of brushes, SatMap palettes, a village
pack, an architecture pack, a terrain graph to start from, a script or an
extension. Every package is a folder with a manifest, `massif-package.json`,
that says what it is, who made it, which version it is and what it needs.

The **Workshop** (the Extensions page in Massif) lists the packages of the
community repository, installs them and keeps them up to date. Packages
installed, and the ones you made yourself, are what the **Asset Library**
shows to the tools that use them. This page is the format, for the people who
make packages; [Massif-extensions](#the-community-repository) says how to
publish one.

The manifest's JSON Schema is
[`docs/massif-package.schema.json`](massif-package.schema.json): editors
such as VS Code check a manifest as you type it when its first line is
`"$schema": "https://m-u-c-k-a.github.io/Massif-extensions/schema/massif-package.schema.json"`.

## A package is a folder

```
christmas-brushes/                  the package
  massif-package.json               its manifest
  README.md                         what it is, shown on its page (optional)
  icon.png                          square, 256 × 256 (optional)
  previews/                         pictures shown on its page (optional)
    1.png
    2.jpg
  brushes/                          its content: what depends on its kind
    snowflake.png
    fir.png
```

Published, a package is the zip of that folder (the folder's content at the
zip's root). Massif unpacks it into its own `packages` folder, one folder per
package and version, and never runs or reads anything outside it.

## The manifest

```json
{
  "$schema": "https://m-u-c-k-a.github.io/Massif-extensions/schema/massif-package.schema.json",
  "format": 1,
  "id": "massif.christmas-brushes",
  "name": "Christmas Brushes",
  "version": "1.0.0",
  "kind": "brush-pack",
  "summary": "Snowflakes, stars, fir trees and snow drifts to paint with.",
  "authors": [{ "name": "Massif", "github": "M-U-C-K-A" }],
  "licence": "CC-BY-4.0",
  "massif": ">=1.4.0",
  "tags": ["christmas", "winter", "snow"],
  "icon": "icon.png",
  "previews": ["previews/1.png"]
}
```

| Field | Required | What it says |
|---|---|---|
| `format` | yes | The version of this manifest format: `1`. |
| `id` | yes | `namespace.name`, lowercase letters, digits and hyphens: `massif.christmas-brushes`. The namespace is the author's (one per creator, see [Namespaces](#namespaces)); the id never changes once published. |
| `name` | yes | The name shown, up to 64 characters. |
| `version` | yes | A [semantic version](https://semver.org): `1.0.0`, `1.2.0-beta.1`. Each published version is final: a change is a new version. |
| `kind` | yes | What the package is: see [Kinds](#kinds). One kind per package. |
| `summary` | yes | One sentence, up to 140 characters, shown in the list. |
| `description` | no | Longer text in Markdown, up to 8000 characters. Left out, the package's `README.md` is shown. |
| `authors` | yes | One or more `{ "name", "github"?, "url"? }`. |
| `licence` | yes | An [SPDX](https://spdx.org/licenses/) identifier, or an expression (`MIT OR Apache-2.0`). See [Licences](#licences). |
| `massif` | yes | The versions of Massif it works with, as a range: `>=1.4.0`, `>=1.4.0 <2.0.0`. |
| `minecraft` | no | The Minecraft versions its blocks need, as a range: `>=1.20.0`. |
| `tags` | no | Up to 8 words to search by, lowercase. |
| `icon` | no | A square PNG, 64 to 512 pixels. |
| `previews` | no | Up to 8 PNG or JPEG pictures, at most 2048 pixels on a side. |
| `homepage`, `source` | no | `https://` links: the creator's page, the package's sources. |
| `dependencies` | no | Other packages it needs, by id, with a range: `{ "massif.winter-palettes": "^1.0.0" }`. |
| `mods` | no | Minecraft mods whose blocks it uses (see [Mods](#mods)). |
| `entry` | for code | The script Massif runs: `main.luau`. |
| `permissions` | for code | What the code may do (see [Permissions](#permissions)). |
| `content` | no | Kind-specific settings (see each kind). |

Every path in the manifest is relative to the package's folder, written with
`/`, and stays inside it.

### Versions and ranges

Ranges are written as npm and Cargo write them: `>=1.4.0`, `<2.0.0`, both
with a space between, `^1.2.0` (from 1.2.0 up to, not including, 2.0.0),
`~1.2.0` (1.2.x), or an exact `1.2.3`. A pre-release (`1.4.0-beta.1`)
matches only a range that names a pre-release of the same version.

When two installed packages need different versions of a third, Massif
installs the newest version both ranges accept, and says which packages
cannot agree if none does.

## Kinds

| Kind | What it holds | Code | Where it shows |
|---|---|---|---|
| `brush-pack` | Greyscale images to paint with | no | World ▸ brushes, a group per package |
| `palette-pack` | SatMap palettes (colours and their blocks) | no | Terrain ▸ SatMap's palette list |
| `layer-pack` | A `.massifpack` (ground covers, object layers, terrain mixes) | no | World ▸ Packs panel |
| `village-pack` | Village themes: schematics by type, `village.json` | no¹ | World ▸ Village brush ▸ packs |
| `architecture-pack` | Rules for procedural buildings, in Luau | yes | World ▸ Building tool (1.5) |
| `graph-template` | Terrain graphs to start from (`*.terrain.json`) | no | Terrain ▸ New from template |
| `script` | A Lua script with a descriptor, run from Tools ▸ Run Script | yes | Tools ▸ Run Script |
| `extension` | Luau code that adds nodes, tools or export steps | yes | Where it registers them |

¹ A village pack may later name an architecture pack as a dependency for its
procedural buildings; it holds no code of its own.

### brush-pack

```
brushes/
  snowflake.png
  Snow/                 a sub-folder is a sub-group
    drift_1.png
```

PNG or JPEG, greyscale (a colour image is read as its luminance), white
paints, black does not, as WorldPainter's brushes. Up to 4096 pixels on a
side (Massif keeps them at 1024 at most), 200 images. Massif shows the
package as a group of the brushes panel named after it.

### palette-pack

```
palettes/
  snowfield.json
  frozen-coast.json
```

A palette is SatMap's: the ground's and the rock's gradients over the height
(0 the lowest ground, 1 the highest), the colour of sediment and of gullies,
and, optionally, the blocks Apply lays for each zone. Without `blocks`, the
colours become the nearest blocks, as for SatMap's Custom palette.

```json
{
  "name": "Snowfield",
  "ground": [[0.0, "#5b6650"], [0.35, "#8f9488"], [0.55, "#e6ebef"], [1.0, "#fbfdff"]],
  "rock": [[0.0, "#55565a"], [0.6, "#6f7177"], [1.0, "#a9adb3"]],
  "sediment": "#c9d0d6",
  "gully": "#3a3d42",
  "blocks": {
    "ground": [[0.0, "minecraft:grass_block"], [0.3, "minecraft:snow_block"]],
    "rock": [[0.0, "minecraft:stone"], [0.7, "minecraft:packed_ice"]],
    "strata": [],
    "scree": "minecraft:gravel",
    "sediment": "minecraft:snow_block",
    "gully": "minecraft:ice"
  }
}
```

Stops are sorted by height, from 0 to 1, colours `#rrggbb`. Blocks are
namespaced ids; a modded block needs its mod in the manifest's `mods`. In the
SatMap node, a package's palettes are listed after Massif's, as
`Snowfield (Winter Palettes)`, and a graph saves them by id
(`massif.winter-palettes/snowfield`) with the version it was made with.

### layer-pack

One `.massifpack` file, as Packs ▸ Share makes it, at `pack.massifpack`. It
is read with the same checks as a pack imported by hand.

### village-pack

The folder of a [village pack](village-packs.md), as it is today, under
`village/`: themes, type folders of schematics, `village.json`. Massif adds
it to the village brush's packs as if added with *Add a pack…*.

### architecture-pack

Reserved for 1.5: the rules of procedural buildings (cells, walls, roofs,
parameters shown in the Building tool) in Luau, under `entry`. The format of
its API is written with the Building tool; a manifest of this kind is refused
until then.

### graph-template

```
graphs/
  winter-range.terrain.json
  winter-range.png       its picture in the template list (optional)
```

Graphs as the Terrain Generator saves them. A graph's nodes that use a
package's palette or another package name it in `dependencies`.

### script

A Lua script as [Scripting](scripting.md) describes it, its descriptor in its
first lines (`-- script.name=…`), at `entry`. It runs in the same sandbox as
a script opened by hand, with what its `permissions` grant.

### extension

Luau code that registers things in Massif: terrain nodes, World tools, export
steps (for example Jack's Water Levels export). Its API is the Extension API,
written alongside its first official extensions; until then, an extension is
checked and listed but only installed by Massif versions that know its
`massif` range.

## Permissions

Code runs in Massif's Luau sandbox: no `io`, no `os` but `os.clock`,
`os.time` and `os.date`, no `require` outside the package, no `load` of text, no `debug`,
the global environment read-only, and (from 1.4) a budget of time and memory
per call, so that a script stuck in a loop is stopped rather than freezing the
app. On top of that, a package gets only what its manifest asks and the user
agreed to on installing it:

| Permission | What it allows |
|---|---|
| `map.read` | Read the open map: heights, terrains, layers, biomes, water. |
| `map.write` | Change the open map, as one undoable step. |
| `terrain.nodes` | Add nodes to the Terrain Generator. |
| `world.tools` | Add a tool to World's toolbar, with its Tool Settings. |
| `export.hooks` | Run during export and write into the exported world's folder. |
| `files.pick` | Ask the user for a file or folder through Massif's dialog, and read or write only that. |
| `files.saves` | Read and write in Minecraft's `saves` folder. |

Always granted: reading the package's own folder, and a private folder of its
own for settings and caches (`massif.data_dir()`). Never granted, whatever a
manifest asks: the network, other processes, other packages' folders, and the
rest of the disk. A permission not in this list makes the check fail.

On installing, Massif lists the permissions in plain words, and on an update
that asks for more, asks again before using it.

## Mods

```json
"mods": [
  { "id": "conquest", "name": "Conquest Reforged", "url": "https://www.curseforge.com/minecraft/mc-mods/conquest-reforged", "required": true }
]
```

`id` is the mod's namespace in block ids (`conquest:…`). A package whose
blocks have a namespace other than `minecraft` must name it here. Massif shows
the mods on the package's page before it is installed, and marks the package
when the open map's mods lack one.

## Licences

The licence says what others may do with the package. The check accepts any
SPDX identifier the [Open Source Initiative](https://opensource.org/licenses)
or [Creative Commons](https://creativecommons.org/licenses/) publishes that
lets others share the package again: the NoDerivatives licences and
licences forbidding redistribution are refused, so that every package may be
mirrored, fixed and remixed. Content (brushes, palettes, schematics) is usually `CC-BY-4.0`,
`CC-BY-SA-4.0` or `CC0-1.0`; code `MIT`, `Apache-2.0` or `MPL-2.0`.

Builds from someone else's work may be published only with their licence's
leave, and the licence must allow it.

## Namespaces

The first part of an id belongs to one creator. In the community repository,
`namespaces.json` gives each namespace the GitHub accounts that may publish
under it; a first pull request claims a namespace no one holds. `massif` is
Massif's own (official packages), and a few names of known creators and mods
(`conquest`, `jack`…) are reserved for them: `reserved.json` lists them, and a
maintainer hands one over when its owner asks.

## How Massif keeps packages

```
<Massif's data folder>/
  packages/
    massif.christmas-brushes/
      1.0.0/                the package, unpacked, read only for Massif
    installed.json          what is installed, from where, its sha256
  package-data/
    jack.water-levels/      the private folder of a package with code
```

- **Install**: download the zip the index names, check its size and SHA-256
  against the index, unpack it into a new folder with the same checks as a
  `.massifpack` (sizes, entries, names, no links, nothing outside the folder),
  check the manifest (its id and version must be the index's), then move the
  folder into place in one rename. Dependencies first.
- **Update**: install the new version beside the old, switch `installed.json`
  to it, and remove the old one once no open map uses it.
- **Remove**: refused while another installed package depends on it (Massif
  says which); otherwise its folder goes, its private data folder only if the
  user asks.
- **Maps keep what they use**: a map that uses a package's content saves its
  id and version. Opening the map with another version installed keeps what
  was already painted (it is in the map), and Massif says which packages the
  map was made with and offers to install them when they are missing. An
  update never changes what a map already holds.

## The community repository

Packages are published through the community repository on GitHub,
`Massif-extensions`: one folder per package under `packages/<namespace>/`, a
pull request per new version. A check runs on every pull request (the same as
`massif-cli check-package <folder>`): the manifest against the schema, the
kind's content, the files (sizes, types, no links, nothing hidden), the
version (higher than the last published, the id unchanged), the licence, and
for code a scan for what the sandbox refuses. Once the pull request is merged,
the repository builds the zip, publishes it as a release asset and adds it to
`index.json`, which Massif reads.

Code is reviewed by hand on request: a reviewed version is marked
**Certified**, and an update loses the mark until it is reviewed again.
Packages without code (brushes, palettes, layer packs, village packs, graph
templates) need no review.
