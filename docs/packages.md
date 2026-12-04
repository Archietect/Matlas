# Packages

A **package** is anything made for Massif that can be shared, installed,
updated and removed as one: brushes, trees, materials, node graphs and
composite nodes, structures, Pattern presets, a complete map (village and
architecture packs with 1.5, unlisted until then; extensions; shaders later). Every package is a folder with a manifest, `massif-package.json`,
that says what it is, who made it, which version it is and what it needs.

The **Workshop** (its button at the top right of Massif, beside Versions)
is where packages are discovered and installed, from the community
repository, and kept up to date. What is installed is consulted and used
elsewhere: through the tools today, through the shared **Asset Library**
(filtered by the tool that opens it) once it comes. This page is the format, for the people who
make packages; [Massif-extensions](#the-community-repository) says how to
publish one.

The manifest's JSON Schema is
[`docs/massif-package.schema.json`](massif-package.schema.json): editors
such as VS Code check a manifest as you type it when its first line is
`"$schema": "https://m-u-c-k-a.github.io/Massif-extensions/schema/massif-package.schema.json"`.

## A package is a folder

```
winter-brushes/                     the package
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
  "id": "massif.winter-brushes",
  "name": "Winter Brushes",
  "version": "1.0.0",
  "kind": "brush-pack",
  "summary": "Snowflakes, stars, fir trees and snow drifts to paint with.",
  "authors": [{ "name": "Massif", "github": "M-U-C-K-A" }],
  "licence": "CC-BY-4.0",
  "massif": ">=1.4.0",
  "tags": ["winter", "snow", "ice"],
  "icon": "icon.png",
  "previews": ["previews/1.png"],
  "cover": { "show": "brushes/snowflake.png", "facts": ["6 brushes", "Sculpt + paint", "CC0"] }
}
```

| Field | Required | What it says |
|---|---|---|
| `format` | yes | The version of this manifest format: `1`. |
| `id` | yes | `namespace.name`, lowercase letters, digits and hyphens: `massif.winter-brushes`. The namespace is the author's (one per creator, see [Namespaces](#namespaces)); the id never changes once published. |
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
| `cover` | no | What the Workshop's card shows (see [The card](#the-card)): `show`, the file drawn, and up to 3 `facts`. |
| `homepage`, `source` | no | `https://` links: the creator's page, the package's sources. |
| `dependencies` | no | Other packages it needs, by id, with a range: `{ "massif.alpine-structures": "^1.0.0" }`. |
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

## The card

The Workshop draws every package's card itself, from the manifest: a dark
card in the kind's colour, the kind, the name, "by" the first author, up to
three facts in chips, and on the right a drawing of the kind. Pictures of a
package's own (`icon`, `previews`) are shown on its page, and its first
picture in a popover beside its card when it is hovered, about as wide as
the card, with its `summary` (three lines at most), then its version, date
and rating; a brush pack's popover shows its first brushes instead, three a
row. The popover's picture is read as soon as the card shows and kept in
`covers/`, so it is there at once when the card is hovered: every card has the same structure,
and none promises more than the package holds. Brushes, maps, trees and
structures are rendered by Massif from the package itself, once per version. The creator only picks what the drawing shows and the facts:

```json
"cover": { "show": "brushes/snowflake.png", "facts": ["6 brushes", "Sculpt + paint", "CC0"] }
```

| Kind | Drawing | `show` |
|---|---|---|
| map | a diorama of its terrain and water, rendered from its `.massif` | (the map) |
| brush-pack | the brush as a topographic map, its contour lines more opaque towards its top | one of its `brushes/` images (else the first) |
| tree-pack | the tree block by block in three-quarter view | the tree's name (else its largest) |
| material-pack | an isometric block with its texture | a square PNG texture (else a block in shades of the colour) |
| graph-template | its nodes and wires (as many as its graph has, 3 to 6) | the graph or composite drawn (else the first) |
| structure | the structure block by block in three-quarter view | a schematic of the package (else its largest) |
| preset, shader, extension | its sliders; a lit sphere; the first lines of its Luau | the script shown (else `entry`) |

`facts` are short: up to 3, 1 to 24 characters each. Without them Massif
writes its own: what the package holds counted (`6 brushes`, `3 composites`)
or what every package of the kind does, the Minecraft or Massif versions,
and the licence. Both are optional: a manifest without `cover` gets a card
all the same, its drawing made from its id (the same each time).

The publish workflow copies `cover` into the index, with the file `show`
names published beside the icon as `cover.art`, so that a card is drawn
before the package is installed.

## Kinds

The Workshop's categories. Those marked *later* are reserved: their
manifests are refused until the version of Massif that brings them. Village
and architecture packs are not listed in 1.4 at all.

| Kind | Category | What it holds | Where it is used |
|---|---|---|---|
| `village-pack` | Village Packs (*1.5*) | The composition and behaviour of villages | World ▸ Village tool |
| `architecture-pack` | Architecture Packs (*1.5*) | Rules for procedural buildings, in Luau | World ▸ Building tool |
| `structure` | Structures | Schematics to place as they are | World ▸ Structures |
| `brush-pack` | Brushes | Greyscale images to paint and sculpt with | World ▸ brushes, a group per package |
| `tree-pack` | Trees | Object layers of trees, as a `.massifpack` | World ▸ Packs panel |
| `material-pack` | Materials | Terrains, mixes and ground covers, as a `.massifpack` | World ▸ Packs panel |
| `preset` | Presets | Grounds of the Pattern tool | World ▸ Pattern tool's presets, a group per package |
| `graph-template` | Node graphs | Terrain graphs to start from, composite nodes | Terrain ▸ Library (*From the Workshop*), Node Library ▸ Custom nodes |
| `shader` | Shaders (*later*) | Shaders of the Render side | Render |
| `extension` | Extensions | Luau code that adds export steps (nodes and tools later) | Where it registers them |
| `map` | Maps | A complete `.massif` map | Its page ▸ Open the map |

In 1.4 everything installed is used at once: brushes, trees, materials,
Pattern presets and composite nodes are read by their tools; whole graphs are
in the Terrain Generator's Library, under *From the Workshop*; a map's page has
**Open the map**, which opens a copy (Save asks where, so the installed file
is never changed); a structures package's page has **Add n structures to the
map**, which puts them in a new object layer of the open map. Each installed
page says where its content is found.

Packages may depend on others (`dependencies`): in 1.5, a village pack on a
structures package or an architecture pack.

### village-pack (1.5)

Reserved for Massif 1.5, whose rebuilt villages define what a village pack
holds (building categories, distribution rules, placement conditions, an
architecture pack for procedural buildings). The Workshop lists the category
and says it comes with 1.5; a manifest of this kind is refused until then.

### structure

```
structures/
  watchtower.schem
  ruins/
    ruin_1.nbt
```

Schematics (`.schem`, `.schematic`, `.nbt`, `.litematic`, `.bp`) under
`structures/`, in folders if you like.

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

### tree-pack and material-pack

One `.massifpack` file, as Packs ▸ Share makes it, at `pack.massifpack`: its
object layers of trees for a tree pack, its terrains, mixes and ground covers
for a material pack. It is read with the same checks as a pack imported by
hand, and shows in the Packs panel.

### graph-template

```
graphs/
  winter-range.terrain.json
composites/
  snowfield.json
palettes/
  volcanic-night.json
```

Graphs as the Terrain Generator saves them, and composite nodes written as
Massif's own are (`crates/massif-terrain/components/*.json`: a label, a
category, inputs, outputs, exposed settings and the nodes inside). Installed,
each composite is in the Node Library's Custom nodes, under its package; picking one copies it into
the graph as one of its own (`project:`), so that the graph works on a
computer without the package. Winter Colours, for example, is three SatMap
nodes set to Custom with their own colour ramps.

A palette in `palettes/` is a SatMap palette: a `label`, a `help`, the
`ground` and `rock` gradients as lists of `{"at": 0–1, "color": "#rrggbb"}`,
the `sediment` and `gully` colours, and optionally the `blocks` Apply lays
(one of SatMap's palettes, `volcanic` say; else the blocks nearest to the
colours), SatMap's `shift` (-1 to 1) and the slopes `rock_from` and
`rock_to` (degrees) it is made for. Installed, it is in SatMap's Palette list
under From the Workshop, and in the Node Library under its package as
SatMap → its name; picking it there adds a SatMap set to it. Either way the
node is set to Custom with those colours, blocks and settings. A colouring is
better shipped as a palette than as a composite of a SatMap: it stays a
plain node, every setting of SatMap at hand.

A package brings landforms of its own as composite nodes, never as new
settings of Massif's own nodes: two packages changing the same node would give
strange results. A composite may use any of Massif's nodes inside it (Caldera
is a Collapsed caldera Volcano with its own Size, Depth, Lake and Erosion).

### preset

```
presets/pattern/
  snowfield.json
```

Grounds of the Pattern tool, one per file, as the tool keeps its own: a
`name` (64 characters at most), the `pattern` (kind, noise, scale, octaves,
softness, seed…) and its `terrains`, a list of `[name, weight]` naming the
map's terrains. The tool lists them under the package's name.

### map

One map, `map.massif`, as Massif saves it, with pictures of it in
`previews`.

### architecture-pack, shader

Reserved: architecture packs with 1.5, shaders later. An architecture
pack will hold the rules of procedural buildings
(cells, walls, roofs, the parameters the Building tool shows) in Luau, under
`entry`, run in the sandbox below with the permissions its manifest asks.

### extension

Luau code under `entry`, run in the sandbox below. This first version of the
Extension API runs **export hooks**: code called on every chunk while a world
is exported to Minecraft (versions that store chunks as 1.18 does, 1.18 and
after), which reads the chunk and adds NBT fields at the root of its
compound. It changes no block. An extension asks `export.hooks` (and may ask
`map.read`); the other permissions come with later versions of the API, the
Terrain Generator's nodes and World's tools among them, and the check refuses
them until then. [Scripting](scripting.md#extensions) describes the API.

```json
"kind": "extension",
"entry": "main.luau",
"permissions": ["export.hooks"],
"cover": { "show": "main.luau", "facts": ["Export hook", "Eighths of a block"] }
```

The user switches each installed extension on or off in **Settings ▸
Extensions**; an extension that fails stops the export, saying which.
The official **Water Levels** extension (`massif.water-levels`) is the
example to start from.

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
mirrored, fixed and remixed. Content (brushes, schematics, maps) is usually `CC-BY-4.0`,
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
    massif.winter-brushes/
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

Each package of the index also says when it came out and how people rate
it, rebuilt every day by the repository:

| Field | Meaning |
|---|---|
| `created` | when its first version was published (RFC 3339) |
| `votes` | the 👍 and 👎 on its rating issue, an issue of the repository labelled `rating` whose title is the package's id, opened for every package |
| `rating` | the share of 👍 among them, 0 to 1 (absent without votes) |
| `rate` | the issue's page, which the package's page links to as **Rate on GitHub** |

The Workshop shows the rating once a package has five votes ("No votes yet"
before), in a hovered card's popover with its version and date, and sorts Browse by
**Featured**, **Updated** (latest version), **New** (`created`) or **Top
rated**, or shows only the packages rated 70 % or more.

Code is reviewed by hand on request: a reviewed version is marked
**Certified**, and an update loses the mark until it is reviewed again.
Packages without code (structures, brushes, trees, materials, node graphs,
maps) need no code review; every submission is still looked at
by a maintainer before it is merged, at launch.
