# A terrain's resolution, apart from its size in blocks

Status: design, for right after 1.4. Nothing here is built yet.

## Why

A terrain graph makes a square of `size` blocks. The engine's finest level
is one sample a block (`massif_terrain::space`: at level `lod` a sample every
`2^lod` blocks, `lod` 0 the finest). So the Terrain size is also the
terrain's resolution: a terrain of 2,048 blocks is never more than 2,048
samples a side, in the Generator Viewer or in the height maps saved (16-bit
PNG, OpenEXR). That is right for Apply, which writes a column a block. It is
wrong for everyone who makes terrains to look at them or to take them to
Blender and other tools: a small terrain cannot be seen, or saved, in more
detail than its blocks.

1.4 says it honestly ("8K asked · 2K made", a click to raise the Terrain
size, viewer-res-free). This design takes the tie away.

## What changes for the user

- The Generator Viewer's Resolution makes what it says, whatever the Terrain
  size: 8K over a terrain of 2,048 blocks is 8,192 samples a side, four a
  block, as far as the computer's memory allows (the cap of e1ebdd8c stays).
- Saving a height map takes a **Resolution** of its own (default: a sample a
  block, as now), from 512 to 32K, independent of the Terrain size.
- Apply, the map, the 3D world view, caves, volumes and villages stay a
  sample a block. Nothing changes in the Minecraft export.
- Mountains, noise and erosion keep their size in blocks: a finer level is
  the same terrain sampled more finely, never a different one.

## How

### 1. Levels finer than a block (engine)

Shift the level scale by a constant: `pub const FINE: u8 = 3`, so that level
`FINE` is a sample a block and level 0 a sample every 1/8 block (eight a
block, 64 a block's area).

- `Space::spacing(lod)` becomes `2^lod / 2^FINE` (exact in f64);
  `Space::samples(lod)` becomes `ceil(size · 2^FINE / 2^lod)`; `MAX_LOD` goes
  from 15 to 18. A new `Space::BLOCK: u8 = FINE` names a block's level.
- Every kernel already turns samples into blocks through `spacing()` (74 uses
  in 28 files): they follow by themselves. Relative shifts between levels
  (`1 << (from - to)` in `Rect::at_lod`, the multigrids of `stream.rs` and
  `hydraulic.rs`) are unchanged.
- The places that read level 0 as "a block" move to `Space::BLOCK` (37 sites:
  `engine.rs` 6, `apply.rs` 3, `map_render.rs` 3, `underground.rs` 3,
  `volume.rs` 2, `world.rs`, `satmap.rs`, `panel.rs`, `massif-cli`, and 13 in
  tests). Map inputs (`nodes/inputs.rs`) read the world a block a sample:
  finer, they interpolate it bilinearly (heights) or take the nearest
  (terrains, biomes).
- `files.rs` writes a grid's level into its files: write the level in the
  new scale with a format version, and read old files as `lod + FINE`.
- GPU kernels take the spacing as a uniform already; check each one that
  none takes the level itself.
- The simulations run at most at the Simulation resolution (or 8K) over the
  whole terrain, as now; finer, the five that refine do so window by window
  (`engine.rs window`), the others are interpolated. On a small terrain
  that means a simulation finer than a block for the first time: check that
  erosion's talus and flow constants are in blocks, not in samples.

Byte identity: at `Space::BLOCK` and coarser, every sample lies where it lay
and is computed from the same spacing, so the values are the same; the only
risk is a level used as a number (a seed, a clamp). Audit: `satmap`
`cavity_radius` goes through `spacing` (fine); `grep "lod as"` finds only
`files.rs`. Check with the export tests: the Anvil export and Apply of the
example maps byte for byte, before and after.

### 2. The viewer

- `viewer::made_at(r, size)` no longer stops at a sample a block: the level
  is `lod_for(r)` over levels down to 0. The "asked · made" line and the
  Terrain size button go; the memory cap stays as it is.
- The 2D view, zoomed in, can show samples finer than a block.
- The 3D view draws at most 8K whatever the level, as now.

### 3. Height-map exports

- `TerrainPanel::save_heightmap` takes a resolution: the level `lod_for(r)`
  over the whole terrain, by regions of 4096² (as `eval::by_regions`, no
  bringing down) past 8K, written row by row so that 32K (4 GB as f32) never
  sits whole in memory. PNG 16-bit and EXR as now.
- The save dialog gets a Resolution field (default the Terrain size, so that
  a file saved the old way is byte for byte the same).

### 4. The rest

- Node thumbnails, Live and the World side's preview keep their levels.
- `massif-cli terrain` takes `--resolution`.
- Docs (`terrain-graphs.md`, help, release note) say that the Terrain size
  is the terrain's extent in blocks for Apply, and the Resolution its detail
  for the viewer and the exports.

## Steps, each landing on its own

| Step | What | Estimate |
|---|---|---|
| 1 | Engine levels with `FINE = 0` first: `Space::BLOCK`, every level-0-as-block site moved, `files.rs` versioned. No change in behaviour, every test and export byte for byte | 1 day |
| 2 | `FINE = 3`, Map inputs interpolated, GPU and simulation audit, the viewer making finer than a block, its asked/made line gone | 1.5 days |
| 3 | Height-map export at its own resolution, by regions | 0.5 day |
| 4 | CLI, docs, help, translations, measures (memory and time at 8K over 1,024 blocks) | 0.5–1 day |

In all about 4 days of work, 4–5 with the measures and the reviews of
other sessions' changes landing meanwhile. Step 1 is the safe base: it
changes nothing a user sees, so it can land any time, and step 2 is the
viewer the user asked for.

## Risks

- A kernel that reads `ctx.lod` as a number of blocks somewhere I did not
  find: step 1 with `FINE = 0` is exactly the code of step 2 with the
  constant at 0, so its byte-identity tests catch the moves; step 2's tests
  compare a level-`BLOCK` grid before and after.
- Memory: four samples a block over the same terrain is 16 times the
  samples; the cap of e1ebdd8c counts samples, so it greys these levels as
  it does now.
- Simulations finer than a block were never run: erosion constants tuned at
  a block or coarser may need a clamp on the spacing.

## Terrains of 16K and more, computed rather than enlarged

Status: measured 2026-12-08; refinement of thermal erosion built.

A terrain larger than its simulations' level (Apply: 4,096; the viewer:
8,192, or the Simulation resolution) is made in three ways at once:

- **Local nodes** (noise, shapes, masks, adjustments, colours) are computed
  at every level: a 16K terrain has 16K of their detail.
- **Refining simulations** run whole at the simulations' level, then again
  over windows of 2,304² at the level asked (`Engine::window`), their whole
  result giving each window its large shapes and the window its detail. The
  windows overlap by 128 samples and are blended. These are Erosion (v3),
  Micro erosion, Rock slide, Rivers, Lakes and, since this change, Thermal
  erosion.
- **The other simulations** are enlarged from the simulations' level
  (bicubic, their change added to their input's fine relief).

### Measured (M-series Mac, 16 GB)

| Caldera, Apply | Windows | Time (CPU) | Memory at most |
|---|---|---|---|
| 8,192 | 64, each once | 497 s (899 s) | 4.0 GB |
| 9,088 | 100, each once | 422 s (786 s) | 4.1 GB |
| 16,384 | 256, each once | 609 s (2,018 s) | 5.7 GB |

The cache holds the refinement windows: Apply raises it to half the
computer's memory (8ce13981). A row of Apply's windows reads two rows of
refinement windows, so the windows held are a few rows' worth, not the whole
terrain's: memory grows with the terrain's side, not its area. The viewer
makes terrains past 8K by regions of 4,096² (`eval::by_regions`), each
brought down to the 8K picture.

### What is left, in order

1. **More simulations refine.** Each one a `RefineFn`: the local ones
   (Thermal erosion, done; Wind and Particle erosion, Deposit) start from the
   whole result brought to the window and run again at the window's spacing.
   The ones that carry water across the whole terrain (Stream erosion v1/v2,
   Flow, Glaciers, Sea) keep their whole run's paths: their refinement only
   sharpens the beds along the paths the whole run found.
2. **Parallel windows.** Windows run one after another (Caldera at 16K:
   2,018 s of CPU in 609 s, about three cores busy). Making the windows of a
   row side by side, as many as half the memory allows, would bring Caldera at
   16K to about 4 minutes.
3. **32K behind a memory check.** At 32K a row of windows is 14 windows
   a refining node; with four refining nodes and three planes a window, about
   2.5 GB. Apply checks it against half the memory before starting and says
   so rather than swapping.
4. **Windows on disk past the memory.** Above that, the windows of rows
   already passed are written to a scratch file (one file a node, 2,304²
   f32 per window) and mapped back when a later row reads them, so that no
   window is made twice.
5. **Progress.** Apply's bar counts Apply's windows, not the refinement
   windows they wait on: it shows 74 % when a 16K Apply ends. It should
   count the refinement windows made over those to make.
