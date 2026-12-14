<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/massif-dark.svg">
    <img src="docs/assets/massif-light.svg" alt="Massif" width="300">
  </picture>
</h1>

<p align="center">
  <strong>An open-source world editor for Minecraft Java Edition</strong>
</p>

<p align="center">
  <a href="https://m-u-c-k-a.github.io/Massif/download/"><strong>Download Massif</strong></a> ·
  <a href="https://m-u-c-k-a.github.io/Massif/guide/">User guide</a> ·
  <a href="docs/coming-from-worldpainter.md">Coming from WorldPainter</a> ·
  <a href="https://github.com/M-U-C-K-A/Massif/releases">Release notes</a> ·
  <a href="https://discord.gg/2dP7xJb655">Discord</a>
</p>

Start with a blank map, an existing Minecraft save or a WorldPainter `.world`
file. Shape the land with brushes and terrain graphs, walk through it at
player height, then export a playable world.

<p align="center">
  <a href="docs/assets/workspaces/map-editor.webp"><img src="docs/assets/workspaces/map-editor.webp" width="32%" alt="World — a village and river on the map beside a live 3D view"></a>
  <a href="docs/assets/workspaces/terrain-generator.webp"><img src="docs/assets/workspaces/terrain-generator.webp" width="32%" alt="Terrain — a landscape preview above the nodes that generate it"></a>
  <a href="docs/assets/workspaces/render.webp"><img src="docs/assets/workspaces/render.webp" width="32%" alt="Render — a sunlit village with camera and lighting controls"></a>
</p>

- **[World](docs/guide.md#the-map-view)** — Paint biomes on maps up to [65,536 blocks wide](docs/guide.md#the-home-screen). Pick a spring and let a [river](docs/guide.md#rivers) find its way downhill. Carve caves and arches in [3D Sculpt](docs/guide.md#3d-sculpt).
- **[Terrain](docs/terrain-graphs.md)** (experimental) — Connect nodes to build mountain ranges and erode valleys. Preview each step, then choose **Apply to map** to edit the result by hand.
- **[Render](docs/guide.md#render)** (beta) — Frame a still or animate a camera path. The GPU path tracer simulates sunlight, reflections on water and light from glowing blocks.

## Getting started

Choose your platform on the [download page](https://m-u-c-k-a.github.io/Massif/download/) or get the [latest stable release on GitHub](https://github.com/M-U-C-K-A/Massif/releases/latest).

| Platform | Installation |
| --- | --- |
| Windows x64 | Extract the Windows ZIP and run `Massif.exe` from the extracted folder. |
| macOS | Open the DMG and drag `Massif.app` to Applications. The same build runs on Apple silicon and Intel. |
| Linux x86-64 | Extract the Linux `.tar.gz` archive and run `./massif` inside the folder. |

You can start editing without Minecraft installed. For block textures and
structures, Massif reads your local Java Edition installation. Use
**File → Game & mods…** to select a different installation, a modpack or
a resource pack.

### Your first world

1. Choose **New map** on the home screen. Select **Hills**, then **Create map**.
2. Select **Raise / Lower**. Hold the left mouse button to raise a ridge or the right button to cut a pass. Scroll to resize the brush.
3. Inspect the pass in **3D View**. Use **File → Save** to keep the editable project as a `.massif` file.
4. Choose **File → Export to Minecraft…**, select your game version and export to a new folder in Minecraft’s `saves` directory. Open **Singleplayer** in Java Edition to play the world.

> [!TIP]
> Use **Test export…** to try a single valley in Minecraft before exporting the whole map.
> Massif offers [Java Edition export targets from 1.7.10 to 26.3](docs/guide.md#versions-of-the-game).
> For versions before 1.18, the export keeps only blocks between Y 0 and 255.

### Start from existing work

- **[WorldPainter](docs/coming-from-worldpainter.md)** — Choose the WorldPainter layout and shortcuts on first launch. Open your `.world` file, then check **File → Import Report…** for missing layers or overlays.
- **[Minecraft Java save](docs/import-minecraft.md)** — Select **Import a Minecraft world…** and choose the folder containing `level.dat`. Pick a dimension and area. You can keep buildings and trees, turn trees into layers or bring in just the terrain.
- **[Height map](docs/guide.md#height-maps)** — Set how many blocks each pixel covers and which elevations black and white represent.
- **[Real place](docs/guide.md#real-places)** — Find a location by name and choose the scale. You can also apply the elevation data to a selection in an existing map.

Importing leaves the original world untouched. Save your edits as a separate `.massif` project.

## Documentation

Press **F1** for searchable help in the editor, or read the guide in
[English](docs/guide.md), [Deutsch](site/src/manual/de/guide.md),
[Español](site/src/manual/es/guide.md), [Français](site/src/manual/fr/guide.md)
or [Русский](site/src/manual/ru/guide.md).

| Task | Resources |
| --- | --- |
| Shape and populate a map | [Brushes](docs/guide.md#brushes) · [Layers](docs/layers.md) · [Water](docs/guide.md#water) · [Structures](docs/structures.md) |
| Design terrain graphs | [Graph editor](docs/terrain-graphs.md) · [Node reference](docs/terrain-nodes.md) · [MassifScript](docs/massifscript.md) |
| Use custom assets | [Mods and resource packs](docs/guide.md#mods-and-resource-packs) · [Custom objects](docs/guide.md#custom-objects) · [Workshop packages](docs/packages.md) |
| Work with other builders | [Save points](docs/guide.md#save-points) · [Review and merge contributions](docs/versioning.md) |
| Automate map edits | [Lua API](docs/scripting.md) · [WorldPainter JavaScript compatibility](docs/coming-from-worldpainter-scripts.md) · [CLI](docs/guide.md#command-line) |

## Command line

`massif-cli` ships in the Windows and Linux archives. On macOS, download the
separate CLI archive from the [same release](https://github.com/M-U-C-K-A/Massif/releases/latest).

With `massif-cli` on your `PATH`, run this example in an empty directory.
It creates a mountain map, checks every tile and exports a Java Edition world
to `Ridge/`. The `--size` option counts tiles of 128 × 128 blocks, so `4x4` produces
a map 512 blocks on each side.

```sh
massif-cli new ridge.massif --size 4x4 --landform mountains --seed 42
massif-cli info ridge.massif
massif-cli verify ridge.massif
massif-cli export ridge.massif Ridge --version 1.21.11
```

Run `massif-cli --help` for more commands, including Minecraft and
WorldPainter imports, terrain graph builds and scripts.

## Build from source

Massif is written in Rust. Install [rustup](https://rustup.rs/) to use the
[toolchain pinned by the project](rust-toolchain.toml).
On Linux, install the [native build dependencies](.github/workflows/release.yml#L65-L73) first.

```sh
git clone https://github.com/M-U-C-K-A/Massif.git
cd Massif
cargo run --release -p massif-app
```

To build the CLI, run `cargo build --release -p massif-cli`. Cargo places
the executable in `target/release/`.

### Project layout

<details>
<summary>Explore the Rust workspace</summary>

| Area | Crates |
| --- | --- |
| Desktop editor and CLI | [massif-app](crates/massif-app) · [massif-cli](crates/massif-cli) · [massif-thumbnails](crates/massif-thumbnails) |
| World model and project files | [massif-core](crates/massif-core) · [massif-format](crates/massif-format) |
| Terrain generation and rendering | [massif-terrain](crates/massif-terrain) · [massif-render](crates/massif-render) |
| Minecraft worlds, game assets and WorldPainter import | [massif-anvil](crates/massif-anvil) · [massif-assets](crates/massif-assets) · [massif-legacy](crates/massif-legacy) |
| Objects and structures | [massif-objects](crates/massif-objects) · [massif-structures](crates/massif-structures) |
| Scripting and packages | [massif-script](crates/massif-script) · [massif-packages](crates/massif-packages) |

Read [How Massif works](docs/internals.md) for the world model, file format
and export pipeline. The [website](site/README.md) builds the online guide
from the Markdown files in [docs](docs).

</details>

## Contributing and support

For help with a map or feedback on a build, join [Discord](https://discord.gg/2dP7xJb655).
To [report a bug](https://github.com/M-U-C-K-A/Massif/issues), include your
Massif version, operating system and steps to reproduce it. **Help → Report
a Problem…** creates a diagnostic ZIP you can review before sharing.

For code changes, see the [development guide](docs/development.md).
Before opening a pull request, run the tests and Clippy from the repository root.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

Thank you to **Chonky cow cat** for supporting Massif’s development.

## License

Massif is licensed under the [GNU General Public License v3.0 or later](https://www.gnu.org/licenses/gpl-3.0.html), as declared in [Cargo.toml](Cargo.toml).
