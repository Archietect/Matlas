//! Command-line companion: create, inspect, verify and export worlds without
//! opening the editor.

use massif_anvil::{ExportOptions, GameMode, Progress, Surroundings};
use massif_core::generate::{GenParams, Landform, generate};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

mod mcp;
mod mscript;
mod package;
mod terrain;
mod world;

const USAGE: &str = "\
massif-cli — Massif worlds from the command line

USAGE
  massif-cli new <out.massif> [--size WxD] [--landform NAME] [--seed N] [--name TEXT] [--limits MIN..MAX] [--relief BLOCKS]
  massif-cli info <world.massif>
  massif-cli verify <world.massif>
  massif-cli export <world.massif> <folder> [--version V] [--void] [--survival] [--no-ores] [--overwrite] [--rules frozen|survival-safe|vanilla|map] [--regions x,z:x,z]
  massif-cli rules <frozen|survival-safe|vanilla> [--version V]
  massif-cli import <old.world> <out.massif>
  massif-cli import-minecraft <world folder> <out.massif> [--above keep|trees|drop] [--area X0,Z0,X1,Z1 (chunks)] [--nether|--end] [--mixes] [--caves] [--no-covers]
  massif-cli probe <world.massif> [<x> <z>…] [--random N]
  massif-cli analyse <world.massif>
  massif-cli mcp                          serve the tools below to an AI assistant over MCP (stdio)
  massif-cli render <world.massif> <out.png> [--view height|biome|terrain|water|trees|slope|relief] [--area X,Z,SIZE] [--pixels N]
  massif-cli spawn <world.massif> [<x> <z>] [--out FILE] [--exact] [--radius R]
  massif-cli stats <world.massif> [--area X,Z,SIZE] [--step N] [--bin N]
  massif-cli water <world.massif>
  massif-cli rivers <world.massif> <out.massif> [--threshold T] [--depth D] [--width W] [--banks B] [--lakes L]
  massif-cli lakes <world.massif> <out.massif>
  massif-cli spring <world.massif> <out.massif> <x> <z>…
  massif-cli crop <world.massif> <out.massif> <x0> <z0> <x1> <z1>
  massif-cli script [--world <map>] [--out <map.massif>] [--allow <folder>]… [--param name=value]… <script.js> [arguments…]
  massif-cli terrain schema [--node TYPE | --page N [--page-size KB]] [--compact]
  massif-cli terrain catalog [--json | --index | --node TYPE]
  massif-cli terrain validate <graph.json>
  massif-cli terrain patch <graph.json> <edits.json> [--out FILE] [--layout]
  massif-cli terrain render <graph.json> <out.png> [--node ID[.OUTPUT]] [--pixels N] [--size BLOCKS] [--cpu]
  massif-cli terrain stream <graph.json> [--size BLOCKS] [--window BLOCKS] [--cache MB] [--cpu]
  massif-cli terrain migrate <world.massif> [--out FILE]
  massif-cli terrain build <world.massif> <out.massif> [--graph FILE] [--samples N] [--cpu]
  massif-cli mscript guide [--graph <graph.json|script.mscript>] [--reference]
  massif-cli mscript build <in.mscript> <out.json>
  massif-cli mscript check <in.mscript>
  massif-cli mscript decompile <graph.json> [--title TEXT]
  massif-cli caves <world.massif> <out.massif> [--biomes] [--seed N] [--keep]
  massif-cli cut <world.massif> <y> <out.png> [--rect X0,Z0,X1,Z1]
  massif-cli structure <world.massif> <out.massif> <kind> <x> <z> [--y Y] [--seed N] [--turn T] [--jar PATH] [--keep-land]
  massif-cli structure-checks <world.massif>
  massif-cli village <world.massif> <out.massif> <x0> <z0> <x1> <z1> [--theme NAME | --pack DIR] [--walls | --enclosure STYLE] [--seed N] [--jar PATH]
      [--houses N] [--size-bias -1..1] [--road theme|dirt|premium|stone|planks] [--density 0.2..1] [--spread 0..1]
      [--props 0..1] [--fields 0..1] [--mill auto|wind|water|none]
  massif-cli village-test-pack <dir>      write a Plains pack of boxes at the sizes of the Plains list
  massif-cli check-package <folder>…      check a Workshop package as the community repository does
  massif-cli package list|available [words]|install <id> [--version V]|updates|remove <id>|verify <id> --store <packages folder> [--index URL|FILE]
  massif-cli village-check <pack>         what Massif reads of a village pack, and what is wrong in it
  massif-cli village-pack-from-game <theme|all> <dir> [--jar PATH]   a pack of the game's own village buildings (never share it)
  massif-cli village-pack-from-world <world> <dir> [--name NAME]     a pack cut from a world where builds stand side by side

  --size      map size in tiles of 128 blocks (default 8x8 = 1024x1024 blocks)
  --landform  flat | plains | hills | mountains | islands (default hills)
  --version   the Minecraft version to export for, 1.7.10 to 26.3 (default 1.18.2,
              which every later version opens)
  --void      nothing generates around the exported map (default: vanilla terrain)
  --no-ores   lay no ores in the rock (default: the map's own, see Edit ▸ Ores)

  probe prints, for each column, what the export writes there, one JSON object a
  line: its top solid block (y and block state), the water over it, its biome —
  what tools/minecraft_check.py asks the game itself to confirm.

  script runs a script: one of Massif's own API in Lua (.lua, see docs/scripting.md)
  or one of WorldPainter's in JavaScript (.js: its wp API, arguments, params).
  Everything after the script is its arguments. --world opens a map as the
  script's world (a .massif or a WorldPainter .world), --out saves it once the
  script is done. A script reads and writes only files in its own folder, in the
  current folder, ones given as arguments and folders given with --allow; it
  has no network.

  terrain works on the terrain graphs of 1.3: schema writes their JSON Schema,
  catalog every type of node with an example (Markdown, or JSON for a model;
  --index lists every type and shipped composite in a line each, --node TYPE
  gives one alone: its settings, ports and an example), schema --node TYPE the
  schema of one type, --page N the whole schema in pages of 60 KB that are each
  valid JSON (page 1 says how many),
  validate their mistakes with paths, patch applies edits (add, set, link,
  unlink, remove, rename, or a JSON Patch), render a shaded picture (with
  --node, that node's output alone: a mask in greys, a height as relief), migrate
  the graph a world of 1.2 keeps, build a graph into a world (its own, or one
  given) as Convert does.

  mscript works on MassifScript, the terrain graph as text: guide prints what to
  paste into an AI chat before asking it for a script (the language, every node,
  examples; with --graph, that graph as a script), build makes a script into a
  graph, check says what is wrong in one (line:column), decompile writes a graph
  as a script.

  render draws a world seen from above, north up, as a PNG: relief (terrain
  colours lit, water in blue; the default), height, biome, terrain, water,
  trees or slope. --area X,Z,SIZE draws a square of SIZE blocks from its
  north-west corner, a block a pixel up to 1024 blocks (--pixels changes it).
  It prints one JSON object: the picture's area, blocks a pixel and its key.

  spawn sets the world's spawn on column <x> <z>, on the ground there, once it
  checks a player stands there safely: dry ground, no lava, cactus or magma
  underfoot, no drop or wall beside, no tree within 2 blocks. An unsafe
  column moves the spawn to the nearest safe one within --radius (64), or
  with --exact writes nothing. It writes the world in place or to --out;
  with no coordinates it checks the spawn the world has.

  stats prints, as JSON, what a world is made of: land and water in percent,
  each landmass (dry ground joined by its sides) with its size, centre and
  box, a histogram of the ground's heights, the share of each biome and
  terrain, and its trees. A block a sample up to 4096 blocks (--step).

  analyse prints the survival check of Edit ▸ Analyse the map as Markdown: every
  block counted as the export writes it, what breaks survival, what is missing.

  caves paints a cave layer as the game's over the whole map (Edit ▸ Whole map ▸
  Caves); with --biomes, lush caves, dripstone caves and the deep dark in thirds
  of it. It prints places to check in the game, one JSON object a line: cave
  water and lava, sculk sensors and shriekers, stalactites.

  structure places one of the game's structures as the Structure tool does, read
  from the game's jar (--jar, else the newest found): village_plains,
  ancient_city, trial_chambers… (--y: its height, for those placed at a depth).
  structure-checks prints, one JSON object a line, what tools/minecraft_check.py
  asks the game to confirm of the structures placed: blocks, loot chests,
  shriekers that summon the warden, entities.
";

type Res<T> = Result<T, String>;

struct Args(Vec<String>);

impl Args {
    /// Remove `--name value` and return the value.
    fn option(&mut self, name: &str) -> Res<Option<String>> {
        let Some(i) = self.0.iter().position(|a| a == name) else {
            return Ok(None);
        };
        if i + 1 >= self.0.len() {
            return Err(format!("{name} needs a value"));
        }
        self.0.remove(i);
        Ok(Some(self.0.remove(i)))
    }

    /// Remove `--name` and tell whether it was there.
    fn flag(&mut self, name: &str) -> bool {
        match self.0.iter().position(|a| a == name) {
            Some(i) => {
                self.0.remove(i);
                true
            }
            None => false,
        }
    }

    /// The positional arguments, once every option has been taken out.
    fn positional<const N: usize>(self, what: [&str; N]) -> Res<[PathBuf; N]> {
        if let Some(stray) = self.0.iter().find(|a| a.starts_with("--")) {
            return Err(format!("unknown option {stray}"));
        }
        if self.0.len() != N {
            return Err(format!("expected: {}", what.join(" ")));
        }
        let mut it = self.0.into_iter().map(PathBuf::from);
        Ok(std::array::from_fn(|_| it.next().unwrap()))
    }
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut v = bytes as f64;
    let mut unit = 0;
    while v >= 1024.0 && unit + 1 < UNITS.len() {
        v /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[unit])
    }
}

fn cmd_new(mut args: Args) -> Res<()> {
    let mut params = GenParams::default();
    if let Some(size) = args.option("--size")? {
        let (w, d) = size
            .split_once(['x', 'X'])
            .ok_or("--size expects WxD, for example 16x16")?;
        params.tiles_x = w.parse().map_err(|_| "--size: bad width")?;
        params.tiles_z = d.parse().map_err(|_| "--size: bad depth")?;
        if params.tiles_x < 1 || params.tiles_z < 1 || params.tiles_x > 4096 || params.tiles_z > 4096 {
            return Err("--size: each side must be between 1 and 4096 tiles".into());
        }
    }
    if let Some(name) = args.option("--landform")? {
        params.landform = Landform::ALL
            .into_iter()
            .find(|l| l.label().eq_ignore_ascii_case(&name))
            .ok_or_else(|| format!("unknown landform \"{name}\""))?;
    }
    if let Some(seed) = args.option("--seed")? {
        params.seed = seed.parse().map_err(|_| "--seed expects an integer")?;
    }
    if let Some(name) = args.option("--name")? {
        params.name = name;
    }
    if let Some(relief) = args.option("--relief")? {
        params.relief = relief.parse().map_err(|_| "--relief expects a number of blocks")?;
    }
    // The build limits, past Minecraft's own: the export adds a data pack.
    if let Some(limits) = args.option("--limits")? {
        let (lo, hi) = limits.split_once("..").ok_or("--limits expects MIN..MAX, for example -64..640")?;
        let (lo, hi): (i32, i32) = (lo.parse().map_err(|_| "--limits: bad bottom")?, hi.parse().map_err(|_| "--limits: bad top")?);
        let (floor, ceiling) = massif_core::generate::MAX_LIMITS;
        if lo < floor || hi > ceiling || lo % 16 != 0 || hi % 16 != 0 || lo >= hi {
            return Err(format!("--limits: multiples of 16 from {floor} to {ceiling}, the bottom under the top"));
        }
        (params.min_y, params.max_y) = (lo, hi);
    }
    let [out] = args.positional(["<out.massif>"])?;

    let t = Instant::now();
    let world = generate(&params);
    let generated = t.elapsed();
    let t = Instant::now();
    let stats = massif_format::save(&world, &out).map_err(|e| e.to_string())?;
    println!(
        "{}: {}×{} blocks, {} tiles, {} ({:.2} bytes per column)",
        out.display(),
        params.tiles_x * 128,
        params.tiles_z * 128,
        stats.tiles,
        human(stats.file_len),
        stats.file_len as f64 / (stats.tiles as f64 * 16384.0),
    );
    println!("generated in {generated:.2?}, saved in {:.2?}", t.elapsed());
    Ok(())
}

fn cmd_info(args: Args) -> Res<()> {
    let [path] = args.positional(["<world.massif>"])?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let info = massif_format::inspect(&bytes).map_err(|e| e.to_string())?;
    println!("{}", path.display());
    println!("  name        {}", info.world.name);
    println!("  written by  {} (format {})", info.generator, info.version);
    println!("  size        {}", human(info.file_len));
    println!("  seed        {}", info.world.seed);
    println!("  spawn       {:?}", info.world.spawn);
    println!(
        "  registry    {} blocks, {} terrains, {} biomes",
        info.blocks, info.terrains, info.biomes
    );
    for dim in &info.dimensions {
        println!("  {} (Y {}..{})", dim.kind.label(), dim.min_y, dim.max_y);
        for level in &dim.levels {
            println!(
                "    {:<7} {:<24} {:>7} tiles  {:>10}",
                level.kind.label(),
                level.name,
                level.tiles,
                human(level.bytes)
            );
        }
        if dim.sculpted_chunks > 0 {
            println!(
                "    {:<7} {:<24} {:>7} chunks {:>10}",
                "3D",
                "Sculpted (16³ chunks)",
                dim.sculpted_chunks,
                human(dim.sculpted_bytes)
            );
        }
    }
    if !info.points.is_empty() {
        println!("  save points {} ({} of tiles of their own): {}", info.points.len(), human(info.point_bytes), info.points.join(", "));
    }
    Ok(())
}

fn cmd_verify(args: Args) -> Res<()> {
    let [path] = args.positional(["<world.massif>"])?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let t = Instant::now();
    let tiles = massif_format::verify(&bytes).map_err(|e| e.to_string())?;
    println!("{}: {tiles} tiles decoded without error in {:.2?}", path.display(), t.elapsed());
    Ok(())
}

fn cmd_export(mut args: Args) -> Res<()> {
    let target = match args.option("--version")? {
        Some(name) => massif_anvil::Target::release(&name).ok_or_else(|| {
            let known: Vec<&str> = massif_anvil::version::RELEASES.iter().map(|r| r.0).collect();
            format!("unknown Minecraft version {name}; known: {}", known.join(", "))
        })?,
        None => massif_anvil::Target::default(),
    };
    // The world rules: a preset, or the map's own (as last exported from
    // the app).
    let rules = args.option("--rules")?;
    let mut options = ExportOptions {
        target,
        surroundings: if args.flag("--void") {
            Surroundings::Void
        } else {
            Surroundings::Vanilla
        },
        game_mode: if args.flag("--survival") {
            GameMode::Survival
        } else {
            GameMode::Creative
        },
        overwrite: args.flag("--overwrite"),
        ..ExportOptions::default()
    };
    let no_ores = args.flag("--no-ores");
    // A test export: only these region files, "x,z:x,z".
    if let Some(list) = args.option("--regions")? {
        let mut only = std::collections::BTreeSet::new();
        for pair in list.split([':', ' ']).filter(|p| !p.is_empty()) {
            let parsed = pair.split_once(',').and_then(|(x, z)| Some((x.parse::<i32>().ok()?, z.parse::<i32>().ok()?)));
            only.insert(parsed.ok_or_else(|| format!("bad region {pair}: x,z"))?);
        }
        options.regions = Some(only);
    }
    let [path, dir] = args.positional(["<world.massif>", "<folder>"])?;
    let t = Instant::now();
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    use massif_core::rules::Preset;
    match rules.as_deref() {
        None => {}
        Some("frozen") => options.rules = Preset::Frozen.rules(),
        Some("survival-safe") => options.rules = Preset::SurvivalSafe.rules(),
        Some("vanilla") => options.rules = Preset::Vanilla.rules(),
        Some("map") => options.rules = world.meta.export_rules.map(|r| r.rules).unwrap_or_default(),
        Some(other) => return Err(format!("unknown rules {other}: frozen, survival-safe, vanilla or map")),
    }
    if no_ores {
        world.meta.ores.on = false;
    }
    let loaded = t.elapsed();
    // When the first tile is done, as the app's progress shows it.
    let progress = Progress::default();
    let started = Instant::now();
    let first = std::sync::Mutex::new(None);
    let stats = std::thread::scope(|s| {
        s.spawn(|| {
            // And how far it is, every ten seconds, until it ends.
            let mut said = Instant::now();
            while !progress.cancel.load(std::sync::atomic::Ordering::Relaxed) {
                let done = progress.done.load(std::sync::atomic::Ordering::Relaxed);
                if done > 0 && first.lock().unwrap().is_none() {
                    *first.lock().unwrap() = Some(started.elapsed());
                }
                if said.elapsed().as_secs() >= 10 {
                    eprintln!("{:.0?}: {done} of {}", started.elapsed(), progress.total.load(std::sync::atomic::Ordering::Relaxed));
                    said = Instant::now();
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        });
        let r = massif_anvil::export(&world, &dir, &options, &progress);
        first.lock().unwrap().get_or_insert(started.elapsed());
        progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        r
    })
    .map_err(|e| e.to_string())?;
    if let Some(first) = *first.lock().unwrap() {
        println!("first tile done after {first:.2?}");
    }
    println!(
        "{}: {} chunks in {} region files, {}",
        dir.display(),
        stats.chunks,
        stats.regions,
        human(stats.bytes)
    );
    println!("loaded in {loaded:.2?}, exported in {:.2?}", stats.elapsed);
    Ok(())
}

/// Import a Minecraft world, saying how long it took and the memory it
/// took at most.
fn cmd_import_minecraft(mut args: Args) -> Res<()> {
    use massif_legacy::minecraft::{Above, Options, import, scan};
    let above = args.option("--above")?;
    let area = args.option("--area")?;
    let kind = if args.flag("--nether") {
        massif_core::world::DimensionKind::Nether
    } else if args.flag("--end") {
        massif_core::world::DimensionKind::End
    } else {
        massif_core::world::DimensionKind::Overworld
    };
    let (mixes, caves, no_covers) = (args.flag("--mixes"), args.flag("--caves"), args.flag("--no-covers"));
    let [input, out] = args.positional(["<world folder>", "<out.massif>"])?;
    let t = Instant::now();
    let world = scan(std::slice::from_ref(&input)).map_err(|e| e.to_string())?;
    let mut opts = Options::new(&world, kind);
    opts.above = match above.as_deref() {
        None | Some("keep") => Above::Keep,
        Some("trees") => Above::Trees,
        Some("drop") => Above::Drop,
        Some(o) => return Err(format!("--above keep, trees or drop, not {o}")),
    };
    if let Some(a) = area {
        let v: Vec<i32> = a.split(',').map(|n| n.trim().parse::<i32>()).collect::<Result<_, _>>().map_err(|e| e.to_string())?;
        let [x0, z0, x1, z1] = v[..] else { return Err("--area X0,Z0,X1,Z1".into()) };
        opts.area = Some([x0, z0, x1, z1]);
    }
    opts.mixes = mixes;
    opts.caves = caves;
    opts.covers = !no_covers;
    let (world, report) = import(&world, &opts, None).map_err(|e| e.to_string())?;
    let imported = t.elapsed();
    let stats = massif_format::save(&world, &out).map_err(|e| e.to_string())?;
    println!("{} → {} ({})", input.display(), out.display(), report.platform.as_deref().unwrap_or("?"));
    for d in report.dimensions.iter().chain(&report.kept) {
        println!("  imported     {d}");
    }
    for d in &report.skipped_dimensions {
        println!("  skipped      {d}");
    }
    println!("  terrains     {} kinds, {} made", report.terrains.len(), report.created_terrains.len());
    let columns: u64 = report.terrains.iter().map(|t| t.1).sum::<u64>().max(1);
    for (name, n) in report.terrains.iter().take(8) {
        println!("    {name:<36} {:5.1} %", *n as f64 * 100.0 / columns as f64);
    }
    println!("  covers, layers {}", report.converted.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join(", "));
    if !report.dropped.is_empty() {
        println!("  left out     {}", report.dropped.iter().take(8).map(|(n, c)| format!("{n} ({c})")).collect::<Vec<_>>().join(", "));
    }
    println!("  sculpted     {} chunks", world.dims[0].voxels.len());
    println!("  import {:.2} s, save {:.2} s, {:.1} MB", imported.as_secs_f32(), t.elapsed().as_secs_f32() - imported.as_secs_f32(), stats.file_len as f64 / 1e6);
    Ok(())
}

fn cmd_import(args: Args) -> Res<()> {
    let [input, out] = args.positional(["<old.world>", "<out.massif>"])?;
    let t = Instant::now();
    let (world, report) = massif_legacy::import_world(&input, None).map_err(|e| e.to_string())?;
    let imported = t.elapsed();
    let stats = massif_format::save(&world, &out).map_err(|e| e.to_string())?;
    println!("{} → {}", input.display(), out.display());
    if let Some(by) = &report.saved_by {
        println!("  saved by     {by}{}", report.platform.as_ref().map(|p| format!(" for {p}")).unwrap_or_default());
    }
    for d in &report.dimensions {
        println!("  imported     {d}");
    }
    for d in &report.skipped_dimensions {
        println!("  skipped      {d}");
    }
    println!("  terrains     {} kinds, {} custom", report.terrains.len(), report.custom_terrains);
    let columns: u64 = report.terrains.iter().map(|t| t.1).sum::<u64>().max(1);
    for (name, n) in report.terrains.iter().take(8) {
        println!("    {name:<20} {:5.1} %", *n as f64 * 100.0 / columns as f64);
    }
    if !report.converted.is_empty() {
        let names: Vec<String> = report.converted.iter().map(|(n, t)| format!("{n} ({t})")).collect();
        println!("  layers       {}", names.join(", "));
    }
    if !report.layers.is_empty() {
        let names: Vec<String> = report.layers.iter().map(|(n, t)| format!("{n} ({t})")).collect();
        println!("  not imported layers: {}", names.join(", "));
    }
    println!(
        "  {} tiles imported in {imported:.2?}, saved {} in {:.2?}",
        report.tiles,
        human(stats.file_len),
        t.elapsed() - imported
    );
    Ok(())
}

/// The game rules a preset writes for a version, one JSON object a line:
/// the name `/gamerule` takes in that version, and the value it should
/// say (tools/minecraft_check.py asks the game).
fn cmd_rules(mut args: Args) -> Res<()> {
    use massif_anvil::level_dat::{RULE_REGISTRY, RuleValue, game_rules};
    use massif_core::rules::Preset;
    let target = match args.option("--version")? {
        Some(name) => massif_anvil::Target::release(&name).ok_or_else(|| format!("unknown Minecraft version {name}"))?,
        None => massif_anvil::Target::default(),
    };
    let [preset] = args.positional(["<preset>"])?;
    let preset = match preset.to_string_lossy().as_ref() {
        "frozen" => Preset::Frozen,
        "survival-safe" => Preset::SurvivalSafe,
        "vanilla" => Preset::Vanilla,
        other => return Err(format!("unknown preset {other}: frozen, survival-safe or vanilla")),
    };
    let rules = preset.rules();
    for rule in game_rules(&rules, &target) {
        let name = if target.data_version >= RULE_REGISTRY { rule.id } else { rule.name };
        let value = match rule.value {
            RuleValue::Bool(on) => on.to_string(),
            RuleValue::Int(n) => n.to_string(),
        };
        println!("{{\"rule\": \"{name}\", \"value\": \"{value}\"}}");
    }
    println!("{{\"time\": {}}}", rules.time);
    Ok(())
}

fn cmd_probe(mut args: Args) -> Res<()> {
    let random: usize = args.option("--random")?.map(|v| v.parse().map_err(|_| format!("--random needs a number, not {v}"))).transpose()?.unwrap_or(0);
    let mut rest = args.0.into_iter();
    let path = PathBuf::from(rest.next().ok_or("probe needs <world.massif>")?);
    let mut coords: Vec<i32> = rest.map(|a| a.parse::<i32>().map_err(|_| format!("not a block coordinate: {a}"))).collect::<Res<_>>()?;
    if !coords.len().is_multiple_of(2) || (coords.is_empty() && random == 0) {
        return Err("probe needs pairs of block coordinates (<x> <z>), or --random N".into());
    }
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let dim = &world.dims[0];
    // Columns spread over the map's tiles, the same every time.
    let mut tiles: Vec<massif_core::TilePos> = dim.ground().positions().collect();
    tiles.sort_by_key(|p| (p.z, p.x));
    for k in 0..random {
        if tiles.is_empty() {
            break;
        }
        let h = massif_core::compose::hash2(k as i32, 7, 0x9e0b);
        let t = tiles[h as usize % tiles.len()];
        let (ox, oz) = t.origin();
        coords.push(ox + (h >> 8) as i32 % 128);
        coords.push(oz + (h >> 16) as i32 % 128);
    }
    let reg = &world.registry;
    let mat = massif_core::compose::Materializer::new(reg, world.meta.seed, dim.min_y);
    let (mut spans, mut fluids) = (Vec::new(), Vec::new());
    for pair in coords.chunks(2) {
        let (x, z) = (pair[0], pair[1]);
        let pos = massif_core::TilePos::containing(x, z);
        let Some(stack) = massif_core::compose::TileStack::new(dim, pos, false) else {
            println!("{{\"x\":{x},\"z\":{z},\"top\":null}}");
            continue;
        };
        let cell = massif_core::coords::local_index(x, z);
        stack.spans(cell, &mut spans);
        stack.fluids(cell, &spans, &mut fluids);
        let Some(top) = spans.last().copied() else {
            println!("{{\"x\":{x},\"z\":{z},\"top\":null}}");
            continue;
        };
        let y = top.y1 - 1;
        let water = fluids.last().filter(|f| f.0 == top.y1).copied();
        let block = reg.block(mat.block(&top, x, y, z, water.is_some())).state.clone();
        let biome = stack.layers().filter(|(_, _, t)| t.present(cell)).map(|(_, _, t)| t.biome.get(cell)).filter(|b| *b != 0).last();
        let biome = biome.map(|b| format!("\"{}\"", reg.biome(massif_core::registry::BiomeId(b)).id)).unwrap_or_else(|| "null".into());
        let water = water.map(|(a, b)| format!("[{a},{b}]")).unwrap_or_else(|| "null".into());
        println!("{{\"x\":{x},\"z\":{z},\"top\":{y},\"block\":\"{block}\",\"water\":{water},\"biome\":{biome}}}");
    }
    Ok(())
}

fn cmd_analyse(args: Args) -> Res<()> {
    let [path] = args.positional(["<world.massif>"])?;
    let started = Instant::now();
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let loaded = started.elapsed().as_secs_f32();
    let steps = massif_core::auto::Steps::default();
    let analysis = massif_core::analysis::analyse(&world, 0, &steps).ok_or("the map has no ground")?;
    print!("{}", analysis.report());
    eprintln!("read in {loaded:.2} s, analysed in {:.2} s", analysis.seconds);
    Ok(())
}

fn cmd_water(args: Args) -> Res<()> {
    let [path] = args.positional(["<world.massif>"])?;
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let started = Instant::now();
    let c = massif_core::water::check(&world.dims[0]);
    if let Some(which) = std::env::var_os("MASSIF_WATER_WHERE") {
        // "all": the steps and falls too.
        let all = which == "all";
        let mut seen = 0;
        for p in world.dims[0].ground().positions() {
            massif_core::water::check_tile_with(&world.dims[0], p, &mut |x, y, z, k| {
                if seen < 1_000_000 && (all || !matches!(k, massif_core::water::Problem::Step | massif_core::water::Problem::Fall)) {
                    println!("{k:?} at {x} {y} {z}");
                    seen += 1;
                }
            });
        }
    }
    // The largest bodies of water (MASSIF_WATER_BODIES=n): columns side by
    // side under water at one level.
    if let Some(n) = std::env::var("MASSIF_WATER_BODIES").ok().and_then(|v| v.parse::<usize>().ok()) {
        let dim = &world.dims[0];
        let mut wet: std::collections::HashMap<(i32, i32), (i16, i32)> = std::collections::HashMap::new();
        for p in dim.ground().positions() {
            let Some(t) = dim.ground().view(p) else { continue };
            let (ox, oz) = p.origin();
            for z in oz..oz + massif_core::coords::TILE_SIZE {
                for x in ox..ox + massif_core::coords::TILE_SIZE {
                    let i = massif_core::coords::local_index(x, z);
                    let (air, f) = (massif_core::compose::block_top(t.top.get(i)), t.fluid.get(i));
                    if f != massif_core::tile::NO_FLUID && f as i32 > air {
                        wet.insert((x, z), (f, f as i32 - air));
                    }
                }
            }
        }
        let mut seen = std::collections::HashSet::new();
        let mut bodies = Vec::new();
        for (&start, &(level, _)) in &wet {
            if !seen.insert(start) {
                continue;
            }
            let (mut stack, mut cols, mut deepest) = (vec![start], 0usize, 0);
            let (mut x0, mut z0, mut x1, mut z1) = (start.0, start.1, start.0, start.1);
            while let Some((x, z)) = stack.pop() {
                cols += 1;
                deepest = deepest.max(wet[&(x, z)].1);
                (x0, z0, x1, z1) = (x0.min(x), z0.min(z), x1.max(x), z1.max(z));
                for q in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
                    if wet.get(&q).is_some_and(|w| w.0 == level) && seen.insert(q) {
                        stack.push(q);
                    }
                }
            }
            bodies.push((cols, level, deepest, (x0, z0, x1, z1)));
        }
        bodies.sort_by(|a, b| b.cmp(a));
        for (cols, level, deepest, (x0, z0, x1, z1)) in bodies.into_iter().take(n) {
            println!("body at {level}: {cols} columns, {deepest} deep at most, {x0} {z0} to {x1} {z1}");
        }
    }
    println!("columns with water: {}", c.columns);
    println!("steps (water over lower water): {}", c.steps);
    println!("falls (water over water lower by more than a block): {}", c.falls);
    println!("spills (water beside open land): {}", c.spills);
    println!("floating (air under water): {}", c.floating);
    println!("at the edge of the map: {}", c.edge);
    eprintln!("checked in {:.2} s", started.elapsed().as_secs_f32());
    // Three pictures of a tile's water from above (MASSIF_WATER_PICTURE=
    // "x,z,out.png"): as the map holds it, once the game updates it, and as
    // the export writes it.
    if let Some(spec) = std::env::var_os("MASSIF_WATER_PICTURE") {
        let spec = spec.to_string_lossy().to_string();
        let parts: Vec<&str> = spec.splitn(3, ',').collect();
        let (x, z) = (parts[0].parse::<i32>().map_err(|e| e.to_string())?, parts[1].parse::<i32>().map_err(|e| e.to_string())?);
        let pos = massif_core::TilePos::containing(x, z);
        let dim = &world.dims[0];
        let (base, _) = massif_core::water::grid_around(dim, pos, 8, None).ok_or("no water to settle on that tile")?;
        let mut game = base.clone();
        let mut q = game.restless();
        game.run(&mut q, usize::MAX);
        let mut ours = base.clone();
        ours.steady(usize::MAX);
        const S: u32 = 4;
        let side = 128 * S;
        let mut img = image::RgbImage::new(3 * side + 2 * 8, side);
        for p in img.pixels_mut() {
            *p = image::Rgb([255, 255, 255]);
        }
        for (k, g) in [&base, &game, &ours].iter().enumerate() {
            for j in 0..128 {
                for i in 0..128 {
                    let (bx, bz) = (g.x0 + 8 + i, g.z0 + 8 + j);
                    let mut y = g.y0 + g.ny as i32 - 1;
                    while y > g.y0 && g.get(bx, y, bz) == massif_core::flow::Block::Air {
                        y -= 1;
                    }
                    // Light from the north-west, by the height of the surface.
                    let up = |dx: i32, dz: i32| {
                        let mut t = g.y0 + g.ny as i32 - 1;
                        while t > g.y0 && g.get(bx + dx, t, bz + dz) == massif_core::flow::Block::Air {
                            t -= 1;
                        }
                        t
                    };
                    let shade = (1.0 - 0.12 * (up(-1, -1) - y) as f32).clamp(0.6, 1.3);
                    let c: [f32; 3] = match g.get(bx, y, bz) {
                        massif_core::flow::Block::Source => [40.0, 90.0, 200.0],
                        massif_core::flow::Block::Flowing { falling: true, .. } => [235.0, 240.0, 255.0],
                        massif_core::flow::Block::Flowing { amount, .. } => [60.0 + 20.0 * (8 - amount) as f32, 170.0, 235.0],
                        _ => {
                            let t = ((y - 60) as f32 / 60.0).clamp(0.0, 1.0);
                            [90.0 + 80.0 * t, 130.0 + 40.0 * t, 70.0 + 80.0 * t]
                        }
                    };
                    let c = image::Rgb(c.map(|v| (v * shade).clamp(0.0, 255.0) as u8));
                    for dy in 0..S {
                        for dx in 0..S {
                            img.put_pixel(k as u32 * (side + 8) + i as u32 * S + dx, j as u32 * S + dy, c);
                        }
                    }
                }
            }
        }
        img.save(parts[2]).map_err(|e| e.to_string())?;
        println!("picture of tile {pos:?} in {}", parts[2]);
    }
    if std::env::var_os("MASSIF_WATER_TIME").is_some() {
        use rayon::prelude::*;
        let dim = &world.dims[0];
        let t = Instant::now();
        let planner = massif_core::water::Planner::new(dim);
        let tiles: Vec<_> = dim.ground().positions().filter(|&p| planner.needs(p)).collect();
        eprintln!("planner: {:.2} s, {} tiles of {} need settling", t.elapsed().as_secs_f32(), tiles.len(), dim.ground().positions().count());
        let t = Instant::now();
        let cols: usize = tiles.par_iter().map(|&p| massif_core::water::columns_around(dim, p, 8).len()).sum();
        eprintln!("columns: {:.2} s ({cols})", t.elapsed().as_secs_f32());
        let t = Instant::now();
        let n: usize = tiles.par_iter().map(|&p| massif_core::water::grid_around(dim, p, 8, Some(&planner)).map_or(0, |g| g.0.blocks.len())).sum();
        eprintln!("columns and grids: {:.2} s ({n} blocks)", t.elapsed().as_secs_f32());
        let t = Instant::now();
        let n: usize = tiles.par_iter().map(|&p| massif_core::water::steady_tile(dim, p, Some(&planner)).len()).sum();
        eprintln!("steady: {:.2} s ({n} blocks)", t.elapsed().as_secs_f32());
    }
    // The export's water along the seams between its tiles, as the game
    // finds it (MASSIF_WATER_SEAMS=1).
    if std::env::var_os("MASSIF_WATER_SEAMS").is_some() {
        let started = Instant::now();
        // MASSIF_SEAMS_UNJOINED: each tile's water as worked out on its own.
        let (s, at) = massif_core::water::check_seams(&world.dims[0], std::env::var_os("MASSIF_SEAMS_UNJOINED").is_none());
        println!("along the seams, once updated: {} blocks change ({} new sources), {} seams unsettled", s.changed, s.sources, s.unsettled);
        for (x, y, z) in at.iter().take(400) {
            println!("  seam change at {x} {y} {z}");
        }
        eprintln!("seams checked in {:.2} s", started.elapsed().as_secs_f32());
    }
    if std::env::var_os("MASSIF_WATER_SETTLE").is_some() {
        let started = Instant::now();
        let s = massif_core::water::settle_all(&world.dims[0], std::env::var_os("MASSIF_WATER_STEADY").is_some());
        println!("once updated: {} blocks become water ({} over dry columns), {} change, {} removed, {} tiles unsettled; {} new sources, {} falling", s.added, s.over_land, s.changed, s.removed, s.unsettled, s.sources, s.falling);
        eprintln!("settled in {:.2} s", started.elapsed().as_secs_f32());
    }
    Ok(())
}

/// Edit ▸ Whole map ▸ Rivers with the settings the app starts from.
fn cmd_rivers(mut args: Args) -> Res<()> {
    let mut number = |name: &str| -> Res<Option<f32>> { args.option(name)?.map(|v| v.parse().map_err(|_| format!("{name} needs a number, not {v}"))).transpose() };
    let threshold = number("--threshold")?.unwrap_or(0.5);
    let (depth, width, banks, lakes) = (number("--depth")?, number("--width")?, number("--banks")?, number("--lakes")?);
    let [path, out] = args.positional(["<world.massif>", "<out.massif>"])?;
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let sea = world.meta.sea_level;
    let bed = world.registry.terrain_by_name("Gravel");
    let shore = world.registry.terrain_by_name("Sand");
    let side = world.dims[0].ground().positions().fold((i32::MAX, i32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
    let f = (((side.1 - side.0 + 1) * 128) as f32 / 2048.0).clamp(0.5, 3.0);
    let op = massif_core::graph::Reshape::Filter(massif_core::graph::NodeKind::Rivers {
        threshold,
        depth: depth.unwrap_or(4.0),
        width: width.unwrap_or(10.0 * f.clamp(1.0, 2.5)),
        sea: sea as f32,
        banks: banks.unwrap_or(1.0),
        lakes: lakes.unwrap_or(0.5),
    });
    let started = Instant::now();
    let mut history = massif_core::history::History::new(1);
    history.begin("Rivers", 0);
    let changes = massif_core::graph::reshape_ground(&mut history.edit(&mut world, 0), &op, sea, bed, shore, &massif_core::auto::Steps::default());
    eprintln!("rivers: {} columns in {} tiles, {:.2} s{}", changes.columns, changes.tiles.len(), started.elapsed().as_secs_f32(), if changes.cancelled { " (stopped: the pass did not finish)" } else { "" });
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    Ok(())
}

/// Edit ▸ Whole map ▸ Lakes.
fn cmd_lakes(args: Args) -> Res<()> {
    let [path, out] = args.positional(["<world.massif>", "<out.massif>"])?;
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let sea = world.meta.sea_level;
    let op = massif_core::graph::Reshape::Filter(massif_core::graph::NodeKind::Lakes { amount: 0.0, sea: sea as f32 });
    let started = Instant::now();
    let mut history = massif_core::history::History::new(1);
    history.begin("Lakes", 0);
    // As the app runs it: gravel beds, sand shores.
    let (bed, shore) = (world.registry.terrain_by_name("Gravel"), world.registry.terrain_by_name("Sand"));
    let changes = massif_core::graph::reshape_ground(&mut history.edit(&mut world, 0), &op, sea, bed, shore, &massif_core::auto::Steps::default());
    eprintln!("lakes: {} columns in {} tiles, {:.2} s", changes.columns, changes.tiles.len(), started.elapsed().as_secs_f32());
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    Ok(())
}

/// A cave layer as the game's over the whole map, cave biomes in thirds of
/// it with `--biomes`; places to check in the game printed as JSON lines.
fn cmd_caves(mut args: Args) -> Res<()> {
    use massif_core::caves::{CaveDef, CaveLayers};
    use massif_core::caves::decorate::{Deco, Thickness, decorate_tile};
    let biomes = args.flag("--biomes");
    let keep = args.flag("--keep");
    let seed: u32 = args.option("--seed")?.map(|v| v.parse().map_err(|_| format!("not a seed: {v}"))).transpose()?.unwrap_or(1);
    let [path, out] = args.positional(["<world.massif>", "<out.massif>"])?;
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let started = Instant::now();
    let (min_y, max_y, sea) = (world.dims[0].min_y, world.dims[0].max_y, world.meta.sea_level);
    let mut defs = world.dims[0].caves.to_vec();
    defs.push(CaveDef::vanilla("Caves", seed, min_y, max_y, sea));
    let n = defs.len() as u16;
    let mut history = massif_core::history::History::new(1);
    history.begin("Caves", 0);
    // --keep: the world's own caves (a terrain graph's), only listed.
    let painted = if keep {
        0
    } else {
        let mut edit = history.edit(&mut world, 0);
        edit.set_caves(CaveLayers::new(defs));
        massif_core::ops::fill_caves(&mut edit, n)
    };
    if biomes && !keep && let Some((a, b)) = world.dims[0].bounds() {
        let t = massif_core::TILE_SIZE;
        let (x0, z0, x1, z1) = (a.x * t, a.z * t, (b.x + 1) * t, (b.z + 1) * t);
        let third = (x1 - x0) / 3;
        let id = |w: &massif_core::World, b: &str| w.registry.biome_by_id(b).map_or(0, |b| b.0);
        let (lush, drip, dark) = (id(&world, "minecraft:lush_caves"), id(&world, "minecraft:dripstone_caves"), id(&world, "minecraft:deep_dark"));
        let mut edit = history.edit(&mut world, 0);
        massif_core::ops::paint_cave_biome_box(&mut edit, [x0, -20, z0], [x0 + third, 70, z1], lush);
        massif_core::ops::paint_cave_biome_box(&mut edit, [x0 + third, -30, z0], [x0 + 2 * third, 70, z1], drip);
        massif_core::ops::paint_cave_biome_box(&mut edit, [x0 + 2 * third, min_y, z0], [x1, 10, z1], dark);
    }
    history.commit();
    eprintln!("caves: {painted} columns painted in {:.2} s", started.elapsed().as_secs_f32());
    // Places to check: a few of each kind, spread over the map.
    let dim = &world.dims[0];
    let mut found: std::collections::HashMap<&str, Vec<(i32, i32, i32)>> = std::collections::HashMap::new();
    let mut tiles: Vec<massif_core::TilePos> = dim.ground().positions().collect();
    tiles.sort();
    for &pos in tiles.iter().step_by((tiles.len() / 12).max(1)) {
        let Some(stack) = massif_core::TileStack::new(dim, pos, true) else { continue };
        let (ox, oz) = pos.origin();
        let mut fluids = Vec::new();
        for cell in (0..massif_core::TILE_AREA).step_by(97) {
            stack.cave_fluids(cell, &mut fluids);
            for &(y0, y1, f) in &fluids {
                let kind = if f == massif_core::voxel::Fluid::Lava { "lava" } else { "water" };
                found.entry(kind).or_default().push((ox + (cell % 128) as i32, y1 - 1, oz + (cell / 128) as i32));
                let _ = y0;
            }
        }
        let seals = massif_core::caves::seal_tile(dim, pos, true);
        let decos = decorate_tile(dim, &world.registry, pos, true, &seals);
        for cell in 0..massif_core::TILE_AREA {
            for (y, d) in decos.column(cell) {
                let kind = match d {
                    Deco::SculkSensor => "sculk_sensor",
                    Deco::SculkShrieker => "sculk_shrieker",
                    Deco::SculkCatalyst => "sculk_catalyst",
                    Deco::PointedDripstone { up: false, thickness: Thickness::Tip } => "stalactite_tip",
                    Deco::CaveVines { .. } => "cave_vines",
                    _ => continue,
                };
                found.entry(kind).or_default().push((ox + (cell % 128) as i32, y, oz + (cell / 128) as i32));
            }
        }
    }
    let mut kinds: Vec<_> = found.into_iter().collect();
    kinds.sort();
    for (kind, places) in kinds {
        for &(x, y, z) in places.iter().step_by((places.len() / 8).max(1)).take(8) {
            println!("{{\"kind\":\"{kind}\",\"x\":{x},\"y\":{y},\"z\":{z}}}");
        }
    }
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    Ok(())
}

/// The map cut at height `y` as a picture, a pixel a block: rock grey
/// (darker under y 0), air in caves dark, water blue, lava orange, the sky
/// over the land white; with counts of each.
fn cmd_cut(mut args: Args) -> Res<()> {
    let rect = args.option("--rect")?;
    let [path, y, out] = args.positional(["<world.massif>", "<y>", "<out.png>"])?;
    let y: i32 = y.to_string_lossy().parse().map_err(|_| "<y>: a whole number")?;
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let dim = &world.dims[0];
    let rect = match rect {
        Some(r) => {
            let v: Vec<i32> = r.split(',').map(|v| v.trim().parse().map_err(|_| format!("--rect: {r}"))).collect::<Res<_>>()?;
            let [x0, z0, x1, z1] = v[..] else { return Err("--rect X0,Z0,X1,Z1".into()) };
            massif_core::BlockRect::new(x0, z0, x1, z1)
        }
        None => {
            let (a, b) = dim.bounds().ok_or("an empty map")?;
            let t = massif_core::TILE_SIZE;
            massif_core::BlockRect::new(a.x * t, a.z * t, (b.x + 1) * t, (b.z + 1) * t)
        }
    };
    let (w, h) = (rect.width() as u32, rect.depth() as u32);
    let mut img = image::RgbImage::new(w, h);
    let mut counts = [0usize; 5];
    let tiles: Vec<massif_core::TilePos> = rect.tiles().collect();
    use rayon::prelude::*;
    let made: Vec<Vec<(i32, i32, u8)>> = tiles
        .par_iter()
        .map(|&t| {
            let mut out = Vec::new();
            let Some(stack) = massif_core::TileStack::new(dim, t, false) else { return out };
            let clip = rect.intersect(&t.rect());
            let (mut spans, mut fluids, mut ground) = (Vec::new(), Vec::new(), Vec::new());
            for z in clip.z0..clip.z1 {
                for x in clip.x0..clip.x1 {
                    let cell = massif_core::coords::local_index(x, z);
                    stack.spans(cell, &mut spans);
                    let kind = if spans.last().is_none_or(|s| y >= s.y1) {
                        4
                    } else if spans.iter().any(|s| s.y0 <= y && y < s.y1) {
                        0
                    } else {
                        stack.cave_fluids(cell, &mut fluids);
                        stack.fluids(cell, &spans, &mut ground);
                        match fluids.iter().find(|f| f.0 <= y && y < f.1) {
                            Some((_, _, massif_core::voxel::Fluid::Lava)) => 3,
                            Some(_) => 2,
                            None if ground.iter().any(|f| f.0 <= y && y < f.1) => 2,
                            None => 1,
                        }
                    };
                    out.push((x, z, kind));
                }
            }
            out
        })
        .collect();
    for (x, z, k) in made.into_iter().flatten() {
        counts[k as usize] += 1;
        let c = match k {
            0 if y < 0 => [74, 74, 82],
            0 => [128, 128, 126],
            1 => [36, 32, 44],
            2 => [52, 98, 200],
            3 => [226, 104, 36],
            _ => [236, 238, 242],
        };
        img.put_pixel((x - rect.x0) as u32, (z - rect.z0) as u32, image::Rgb(c));
    }
    img.save(&out).map_err(|e| e.to_string())?;
    println!("{{\"y\":{y},\"rock\":{},\"air\":{},\"water\":{},\"lava\":{},\"sky\":{}}}", counts[0], counts[1], counts[2], counts[3], counts[4]);
    Ok(())
}

/// The tiles of a map over a rectangle of blocks, as a map of their own.
fn cmd_crop(args: Args) -> Res<()> {
    let mut rest = args.0.into_iter();
    let path = PathBuf::from(rest.next().ok_or("crop needs <world.massif>")?);
    let out = PathBuf::from(rest.next().ok_or("crop needs <out.massif>")?);
    let c: Vec<i32> = rest.map(|a| a.parse::<i32>().map_err(|_| format!("not a block coordinate: {a}"))).collect::<Res<_>>()?;
    let [x0, z0, x1, z1] = c[..] else { return Err("crop needs <x0> <z0> <x1> <z1>".into()) };
    let (a, b) = (massif_core::TilePos::containing(x0.min(x1), z0.min(z1)), massif_core::TilePos::containing(x0.max(x1), z0.max(z1)));
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let mut kept = 0;
    for level in &mut world.dims[0].levels {
        let all: Vec<massif_core::TilePos> = level.positions().collect();
        for p in all {
            if p.x < a.x || p.x > b.x || p.z < a.z || p.z > b.z {
                level.remove(p);
            } else {
                kept += 1;
            }
        }
    }
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    eprintln!("{kept} tiles kept");
    Ok(())
}

/// The River tool let go at each spring, with its default settings.
fn cmd_spring(args: Args) -> Res<()> {
    let mut rest = args.0.into_iter();
    let path = PathBuf::from(rest.next().ok_or("spring needs <world.massif>")?);
    let out = PathBuf::from(rest.next().ok_or("spring needs <out.massif>")?);
    let coords: Vec<i32> = rest.map(|a| a.parse::<i32>().map_err(|_| format!("not a block coordinate: {a}"))).collect::<Res<_>>()?;
    if coords.is_empty() || !coords.len().is_multiple_of(2) {
        return Err("spring needs pairs of block coordinates".into());
    }
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let sea = world.meta.sea_level as f32;
    let reg = world.registry.clone();
    let spec = massif_core::river::RiverSpec {
        width: 12.0,
        width_end: 12.0 * 3.0,
        depth: 4.0,
        depth_end: 4.0 * 1.75,
        banks: 12.0 + 0.3 * 4.0 * 12.0,
        water: true,
        bed: reg.terrain_by_name("Gravel"),
        shore: reg.terrain_by_name("Sand"),
        clay: reg.terrain_by_name("Clay"),
        sea: None,
        biome: reg.biome_by_id("minecraft:river"),
    };
    for pair in coords.chunks(2) {
        let started = Instant::now();
        let mut d = massif_core::river::descend(world.dims[0].ground(), (pair[0], pair[1]), sea, 60_000, 2_000_000, 13.0);
        // As the River tool lays it out.
        d.course = massif_core::river::natural_course(world.dims[0].ground(), &d.course, 12.0 * 2.0, &[]).0;
        let mut history = massif_core::history::History::new(1);
        history.begin("River", 0);
        let r = massif_core::river::dig_descent(&mut history.edit(&mut world, 0), &d, &spec);
        eprintln!("river from {} {}: {:.0} blocks to {:?}, {} lakes, {} columns, {:.2} s", pair[0], pair[1], r.length, d.mouth, d.lakes.len(), r.columns, started.elapsed().as_secs_f32());
        let every = (d.course.len() / 8).max(1);
        eprintln!("  by way of {}", d.course.iter().step_by(every).map(|p| format!("{:.0},{:.0}", p.0, p.1)).collect::<Vec<_>>().join("  "));
    }
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    Ok(())
}

/// `massif-cli script`: options, then the script, then its arguments.
fn cmd_script(args: Vec<String>) -> ExitCode {
    use massif_script::{Ending, Line, Options, ParamValue, Script};
    use std::io::IsTerminal;
    use std::sync::Arc;
    let fail = |message: String| {
        eprintln!("error: {message}");
        ExitCode::FAILURE
    };
    let (mut world_file, mut out, mut allow, mut params_given) = (None, None, Vec::new(), Vec::new());
    let mut rest = args.into_iter();
    let script = loop {
        let Some(a) = rest.next() else { return fail(format!("expected: a script\n\n{USAGE}")) };
        let mut value = |name: &str| rest.next().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--world" => match value("--world") {
                Ok(v) => world_file = Some(PathBuf::from(v)),
                Err(e) => return fail(e),
            },
            "--out" => match value("--out") {
                Ok(v) => out = Some(PathBuf::from(v)),
                Err(e) => return fail(e),
            },
            "--allow" => match value("--allow") {
                Ok(v) => allow.push(PathBuf::from(v)),
                Err(e) => return fail(e),
            },
            "--param" => match value("--param") {
                Ok(v) => match v.split_once('=') {
                    Some((k, v)) => params_given.push((k.to_owned(), v.to_owned())),
                    None => return fail("--param expects name=value".into()),
                },
                Err(e) => return fail(e),
            },
            other if other.starts_with("--") => return fail(format!("unknown option {other} (options come before the script)")),
            path => break PathBuf::from(path),
        }
    };
    let script_args: Vec<String> = rest.collect();
    let script = match Script::load(&script) {
        Ok(s) => s,
        Err(e) => return fail(e),
    };
    let cwd = std::env::current_dir().unwrap_or_default();
    // The current folder and the paths given are the user's choice.
    allow.push(cwd.clone());
    for a in &script_args {
        let p = cwd.join(a);
        if p.exists() {
            allow.push(p);
        }
    }
    let descriptor = script.descriptor();
    let mut params = descriptor.defaults();
    for (k, v) in params_given {
        match descriptor.params.iter().find(|p| p.name == k) {
            Some(p) => {
                let value = p.parse(&v);
                if let ParamValue::File(Some(f)) = &value {
                    allow.push(cwd.join(f));
                }
                match params.iter_mut().find(|(n, _)| *n == k) {
                    Some(slot) => slot.1 = value,
                    None => params.push((k, value)),
                }
            }
            None => return fail(format!("the script has no parameter \"{k}\"")),
        }
    }
    let world = match &world_file {
        None => None,
        Some(f) => {
            let ext = f.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            let loaded = if ext == massif_format::EXTENSION { massif_format::load(f).map_err(|e| e.to_string()) } else { massif_legacy::import_world(f, None).map(|(w, _)| w).map_err(|e| e.to_string()) };
            match loaded {
                Ok(w) => Some((w, 0)),
                Err(e) => return fail(format!("{}: {e}", f.display())),
            }
        }
    };
    let progress = Arc::new(massif_script::Progress::default());
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    // What it is doing, on a terminal.
    let ticker = std::io::stderr().is_terminal().then(|| {
        let (p, d) = (progress.clone(), done.clone());
        std::thread::spawn(move || {
            let mut shown = String::new();
            while !d.load(std::sync::atomic::Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let label = p.label();
                let line = if label.is_empty() { String::new() } else { format!("{label} {:.0}%", p.fraction() * 100.0) };
                if line != shown {
                    eprint!("\r\x1b[2K{line}");
                    shown = line;
                }
            }
            if !shown.is_empty() {
                eprint!("\r\x1b[2K");
            }
        })
    });
    let options = Options {
        args: script_args,
        params,
        base: cwd,
        allow,
        world,
        world_path: world_file.clone(),
        out: Arc::new(|line| match line {
            Line::Out(s) => println!("{s}"),
            Line::Warn(s) => eprintln!("warning: {s}"),
            Line::Error(s) => eprintln!("{s}"),
        }),
        progress,
        cancel,
    };
    let outcome = massif_script::run(&script, options);
    done.store(true, std::sync::atomic::Ordering::Relaxed);
    if let Some(t) = ticker {
        t.join().ok();
    }
    if let (Some(world), true) = (&outcome.world, outcome.changed) {
        match &out {
            Some(path) if matches!(outcome.ending, Ending::Done | Ending::Exit(0)) => {
                if let Err(e) = massif_format::save(&world.clone().snapshot(), path) {
                    return fail(format!("{}: {e}", path.display()));
                }
                eprintln!("saved {}", path.display());
            }
            Some(_) => eprintln!("the map was not saved: the script did not end well"),
            None => eprintln!("warning: the script changed the map; give --out <map.massif> to save it"),
        }
    }
    match outcome.ending {
        Ending::Done => ExitCode::SUCCESS,
        Ending::Exit(code) => ExitCode::from(code.clamp(0, 255) as u8),
        Ending::Cancelled => fail("cancelled".into()),
        Ending::Failed(e) => {
            eprintln!("error: {e}");
            if !e.stack.is_empty() {
                eprintln!("{}", e.stack);
            }
            ExitCode::FAILURE
        }
    }
}

/// Place one of the game's structures, as the Structure tool does.
fn cmd_structure(mut args: Args) -> Res<()> {
    let number = |v: Option<String>, name: &str| -> Res<Option<i64>> { v.map(|v| v.parse::<i64>().map_err(|_| format!("{name} needs a whole number, not {v}"))).transpose() };
    let y = number(args.option("--y")?, "--y")?;
    let seed = number(args.option("--seed")?, "--seed")?.unwrap_or(1) as u64;
    let turn = number(args.option("--turn")?, "--turn")?.map(|t| (t & 3) as u8);
    let jar = args.option("--jar")?;
    let keep = args.flag("--keep-land");
    let mut rest = args.0.into_iter();
    let path = PathBuf::from(rest.next().ok_or("structure needs <world.massif>")?);
    let out = PathBuf::from(rest.next().ok_or("structure needs <out.massif>")?);
    let kind = rest.next().ok_or("structure needs <kind>")?;
    let kind = massif_structures::vanilla::kind(&kind).ok_or_else(|| format!("unknown structure \"{kind}\": {}", massif_structures::vanilla::KINDS.iter().map(|k| k.id).collect::<Vec<_>>().join(", ")))?;
    let x: i32 = rest.next().ok_or("structure needs <x> <z>")?.parse().map_err(|_| "x: a block coordinate")?;
    let z: i32 = rest.next().ok_or("structure needs <x> <z>")?.parse().map_err(|_| "z: a block coordinate")?;
    let (jar, version) = match jar {
        Some(j) => {
            let p = PathBuf::from(j);
            let v = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            (p, v)
        }
        None => {
            let j = massif_assets::find_jars().into_iter().next().ok_or("no Minecraft found: give its jar with --jar")?;
            (j.path, j.version)
        }
    };
    let lib = massif_structures::Library::open(&jar, &version, &[]).map_err(|e| e.to_string())?;
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let y = match kind.height {
        massif_structures::vanilla::Height::Depth(d) => y.map_or(d, |y| y as i32),
        _ => 0,
    };
    let started = Instant::now();
    let id = massif_core::structures::next_id(&world.dims[0].structures);
    let req = massif_structures::vanilla::Request { kind, at: [x, y, z], turn, seed, flatten: kind.flattens && !keep, id };
    let built = {
        let ground = massif_structures::ground::MapGround::new(&world, 0);
        massif_structures::vanilla::build(&lib, &ground, &req)?
    };
    let s = &built.structure;
    eprintln!(
        "{}: {} pieces, {} blocks, from ({}, {}, {}) to ({}, {}, {}), {} block entities, {} entities, {} columns flattened, {:.2} s",
        s.name,
        s.pieces.len(),
        s.block_count(),
        s.min[0],
        s.min[1],
        s.min[2],
        s.max[0],
        s.max[1],
        s.max[2],
        s.block_entities.len(),
        s.entities.len(),
        built.heights.len(),
        started.elapsed().as_secs_f32()
    );
    for u in &built.unknown {
        eprintln!("  not known: {u}");
    }
    let mut history = massif_core::history::History::new(1);
    history.begin("Structure", 0);
    massif_structures::vanilla::apply(&mut history.edit(&mut world, 0), &built);
    history.commit();
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    Ok(())
}

/// Fill a rectangle with a village, as the village brush fills a
/// selection.
fn cmd_village(mut args: Args) -> Res<()> {
    let theme_name = args.option("--theme")?.unwrap_or_else(|| "Plains".into());
    let pack = args.option("--pack")?.map(PathBuf::from);
    let seed: u64 = args.option("--seed")?.map(|s| s.parse().map_err(|_| "--seed expects an integer")).transpose()?.unwrap_or(1);
    let jar = args.option("--jar")?;
    let enclosure = match args.option("--enclosure")? {
        None => None,
        Some(e) => Some(massif_structures::village::walls::Enclosure::parse(&e).ok_or_else(|| format!("--enclosure: {}, not {e}", massif_structures::village::walls::Enclosure::ALL.map(|e| e.key()).join(", ")))?),
    };
    let walls = args.flag("--walls") || enclosure.is_some();
    let num = |v: Option<String>, name: &str| -> Res<Option<f32>> { v.map(|s| s.parse::<f32>().map_err(|_| format!("{name} expects a number"))).transpose() };
    let houses = args.option("--houses")?.map(|s| s.parse::<u32>().map_err(|_| "--houses expects an integer")).transpose()?;
    let size_bias = num(args.option("--size-bias")?, "--size-bias")?;
    let density = num(args.option("--density")?, "--density")?;
    let spread = num(args.option("--spread")?, "--spread")?;
    let props = num(args.option("--props")?, "--props")?;
    let fields = num(args.option("--fields")?, "--fields")?;
    use massif_structures::village::{MillMode, Params, RoadType};
    let road = match args.option("--road")?.as_deref() {
        None | Some("theme") => RoadType::Theme,
        Some("dirt") => RoadType::Dirt,
        Some("premium") | Some("gravel") => RoadType::Premium,
        Some("stone") => RoadType::Stone,
        Some("planks") => RoadType::Planks,
        Some(o) => return Err(format!("--road: theme, dirt, premium, stone or planks, not {o}")),
    };
    let mill = match args.option("--mill")?.as_deref() {
        None | Some("auto") => MillMode::Auto,
        Some("wind") => MillMode::Wind,
        Some("water") => MillMode::Water,
        Some("none") => MillMode::None,
        Some(o) => return Err(format!("--mill: auto, wind, water or none, not {o}")),
    };
    let d = Params::default();
    let params = Params {
        houses,
        size_bias: size_bias.unwrap_or(d.size_bias),
        road,
        walls,
        enclosure: enclosure.unwrap_or_default(),
        density: density.unwrap_or(0.7),
        spread: spread.unwrap_or(d.spread),
        props: props.unwrap_or(d.props),
        fields: fields.unwrap_or(d.fields),
        mill,
        ..d
    };
    let mut rest = args.0.into_iter();
    let path = PathBuf::from(rest.next().ok_or("village needs <world.massif>")?);
    let out = PathBuf::from(rest.next().ok_or("village needs <out.massif>")?);
    let c: Vec<i32> = rest.map(|a| a.parse::<i32>().map_err(|_| format!("not a block coordinate: {a}"))).collect::<Res<_>>()?;
    let [x0, z0, x1, z1] = c[..] else { return Err("village needs <x0> <z0> <x1> <z1>".into()) };
    let themes = match &pack {
        Some(dir) => massif_structures::village::read_pack(dir)?,
        None => massif_structures::village::built_in(),
    };
    let theme = themes.iter().find(|t| t.name.eq_ignore_ascii_case(&theme_name)).or_else(|| themes.first()).ok_or("no theme")?.clone();
    let lib = if theme.vanilla.is_some() {
        let (jar, version) = match jar {
            Some(j) => {
                let p = PathBuf::from(j);
                let v = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                (p, v)
            }
            None => {
                let j = massif_assets::find_jars().into_iter().next().ok_or("no Minecraft found: give its jar with --jar")?;
                (j.path, j.version)
            }
        };
        Some(massif_structures::Library::open(&jar, &version, &[]).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let rect = massif_core::BlockRect::new(x0.min(x1), z0.min(z1), x0.max(x1), z0.max(z1));
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let started = Instant::now();
    let id = massif_core::structures::next_id(&world.dims[0].structures);
    let built = {
        let ground = massif_structures::ground::MapGround::new(&world, 0);
        let req = massif_structures::village::Request { theme: &theme, rect, inside: &inside, seed, params, id };
        massif_structures::village::build(lib.as_ref(), &ground, &req)?
    };
    let s = &built.structure;
    for u in &built.unknown {
        eprintln!("note: {u}");
    }
    eprintln!("{}: {} buildings, {} blocks, {} block entities, {} entities, {} columns levelled, {:.2} s", s.name, s.pieces.len(), s.block_count(), s.block_entities.len(), s.entities.len(), built.heights.len(), started.elapsed().as_secs_f32());
    let mut history = massif_core::history::History::new(1);
    history.begin("Village", 0);
    massif_structures::vanilla::apply(&mut history.edit(&mut world, 0), &built);
    history.commit();
    massif_format::save(&world.snapshot(), &out).map_err(|e| e.to_string())?;
    Ok(())
}

/// Write the test village pack (boxes at the Plains list's sizes) into a
/// folder.
fn cmd_village_test_pack(args: Args) -> Res<()> {
    let [dir] = args.positional(["<dir>"])?;
    let root = massif_structures::village::testpack::write_pack(&dir).map_err(|e| e.to_string())?;
    println!("{}", root.display());
    Ok(())
}

/// Write a pack of the game's own village buildings (read from the
/// Minecraft installed here) into a folder: to try villages with real
/// buildings. The pack stays on this computer: never share it.
fn cmd_village_pack_from_game(mut args: Args) -> Res<()> {
    let jar = args.option("--jar")?;
    let [theme, dir] = args.positional(["<plains|desert|savanna|taiga|snowy|all>", "<dir>"])?;
    let theme = theme.to_string_lossy().to_lowercase();
    let (jar, version) = match jar {
        Some(j) => {
            let p = PathBuf::from(j);
            let v = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            (p, v)
        }
        None => {
            let j = massif_assets::find_jars().into_iter().next().ok_or("no Minecraft found: give its jar with --jar")?;
            (j.path, j.version)
        }
    };
    let lib = massif_structures::Library::open(&jar, &version, &[]).map_err(|e| e.to_string())?;
    let themes: Vec<&str> = if theme == "all" { massif_structures::village::from_game::THEMES.to_vec() } else { vec![theme.as_str()] };
    for t in themes {
        let made = massif_structures::village::from_game::write_pack(&lib, t, &dir)?;
        println!("{} ({version}): {} buildings", made.root.display(), made.written.len());
        for (id, file, _) in &made.written {
            println!("  {file:<28} {id}");
        }
        for s in &made.skipped {
            println!("  left out: {s}");
        }
    }
    Ok(())
}

/// Cut a pack from a world save where a builder laid out their builds
/// side by side (a build bundle). The pack stays on this computer.
fn cmd_village_pack_from_world(mut args: Args) -> Res<()> {
    let name = args.option("--name")?;
    let [world, dir] = args.positional(["<world folder>", "<dir>"])?;
    let name = name.unwrap_or_else(|| world.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "World pack".into()));
    if std::env::var_os("MASSIF_LAYERS").is_some() {
        for (y, v) in massif_structures::village::from_world::layers(&world, -64, 12)? {
            println!("y {y}: {v:?}");
        }
        return Ok(());
    }
    let started = Instant::now();
    let cut = massif_structures::village::from_world::write_pack(&world, &name, &dir)?;
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    for b in &cut.builds {
        *by.entry(format!("{:?}", b.sort)).or_default() += 1;
    }
    println!("{}: ground at y {}, {} builds {by:?}, {:.1} s", cut.root.display(), cut.ground, cut.builds.len(), started.elapsed().as_secs_f32());
    for b in &cut.builds {
        println!("  {:<44} {:?} {}×{}×{} at {:?}, {} blocks, entrance {:?}, of {}", b.file, b.sort, b.max[0] - b.min[0] + 1, b.max[2] - b.min[2] + 1, b.max[1] - b.min[1] + 1, b.min, b.blocks, b.entrance, b.made_of.join(", "));
    }
    Ok(())
}

/// Check a village pack: what Massif reads of it, and what is wrong in it.
fn cmd_village_check(args: Args) -> Res<()> {
    let [dir] = args.positional(["<pack>"])?;
    let read = massif_structures::village::read_pack_checked(&dir)?;
    for t in &read.themes {
        println!("{} · {}", t.pack, t.name);
        for k in &t.types {
            let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
            for v in &k.variants {
                *by.entry(v.class.name()).or_default() += 1;
            }
            let classes: Vec<String> = by.iter().map(|(c, n)| format!("{n} {c}")).collect();
            println!("  {:<11} {} variant(s): {}{}", k.name, k.variants.len(), classes.join(", "), if k.field.is_some() { ", with fields" } else { "" });
        }
        if !t.props.is_empty() {
            println!("  {:<11} {}", "props", t.props.iter().map(|(n, v)| format!("{n} ×{}", v.len())).collect::<Vec<_>>().join(", "));
        }
        println!("  walls:      {}{}", if t.walls.tower.is_some() { "tower " } else { "" }, if t.walls.gate.is_some() { "gate" } else { "" });
    }
    if read.problems.is_empty() {
        println!("No problem found.");
    }
    for p in &read.problems {
        println!("{} {}: {}", if p.serious { "error" } else { "note " }, p.file, p.message);
    }
    Ok(())
}

/// What the game should find of the structures placed.
fn cmd_structure_checks(args: Args) -> Res<()> {
    let [path] = args.positional(["<world.massif>"])?;
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let dim = &world.dims[0];
    for s in &dim.structures {
        // Blocks: some of each kind, up to 60 in all.
        let mut seen: std::collections::HashMap<u16, usize> = Default::default();
        let mut n = 0;
        'sections: for sec in &s.sections {
            for &(i, k) in sec.blocks.iter().step_by(37) {
                let state = &s.palette[k as usize];
                if *seen.get(&k).unwrap_or(&0) >= 2 || state.contains("air") || state.contains("water") || state.contains("lava") {
                    continue;
                }
                *seen.entry(k).or_default() += 1;
                let [x, y, z] = sec.block(i);
                println!("{{\"structure\":{},\"block\":[{x},{y},{z}],\"state\":{}}}", s.id, json_string(state));
                n += 1;
                if n >= 60 {
                    break 'sections;
                }
            }
        }
        for be in &s.block_entities {
            let data = massif_structures::nbt::from_bytes(&be.nbt).unwrap_or_default();
            if let Some(table) = massif_structures::nbt::string(&data, "LootTable") {
                let [x, y, z] = be.pos;
                println!("{{\"structure\":{},\"loot\":[{x},{y},{z}],\"table\":{}}}", s.id, json_string(table));
            }
        }
        for sec in &s.sections {
            for &(i, k) in &sec.blocks {
                if s.palette[k as usize].starts_with("minecraft:sculk_shrieker[can_summon=true") {
                    let [x, y, z] = sec.block(i);
                    println!("{{\"structure\":{},\"shrieker\":[{x},{y},{z}]}}", s.id);
                }
            }
        }
        if !s.entities.is_empty() {
            let r = s.columns();
            println!("{{\"structure\":{},\"entities\":{},\"area\":[{},{},{},{},{},{}]}}", s.id, s.entities.len(), r.x0, s.min[1], r.z0, r.x1 - 1, s.max[1], r.z1 - 1);
        }
    }
    Ok(())
}

fn json_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // A script's arguments are its own, `--help` among them.
    if args.first().is_some_and(|a| a == "script") {
        return cmd_script(args.split_off(1));
    }
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let command = args.remove(0);
    let args = Args(args);
    let result = match command.as_str() {
        "new" => cmd_new(args),
        "info" => cmd_info(args),
        "verify" => cmd_verify(args),
        "export" => cmd_export(args),
        "import" => cmd_import(args),
        "import-minecraft" => cmd_import_minecraft(args),
        "probe" => cmd_probe(args),
        "rules" => cmd_rules(args),
        "water" => cmd_water(args),
        "rivers" => cmd_rivers(args),
        "lakes" => cmd_lakes(args),
        "spring" => cmd_spring(args),
        "crop" => cmd_crop(args),
        "caves" => cmd_caves(args),
        "cut" => cmd_cut(args),
        "structure" => cmd_structure(args),
        "structure-checks" => cmd_structure_checks(args),
        "village" => cmd_village(args),
        "village-test-pack" => cmd_village_test_pack(args),
        "village-check" => cmd_village_check(args),
        "village-pack-from-game" => cmd_village_pack_from_game(args),
        "village-pack-from-world" => cmd_village_pack_from_world(args),
        "analyse" | "analyze" => cmd_analyse(args),
        "mcp" => mcp::cmd(args),
        "render" => world::cmd_render(args),
        "spawn" => world::cmd_spawn(args),
        "stats" => world::cmd_stats(args),
        "terrain" => terrain::cmd(args),
        "mscript" => mscript::cmd(args),
        "check-package" => package::cmd_check(args),
        "package" => package::cmd(args),
        other => Err(format!("unknown command \"{other}\"\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
