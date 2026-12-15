//! `massif-cli mcp`: Massif as an MCP server (the Model Context Protocol),
//! for an AI assistant (Claude Desktop, Claude Code, any MCP client) to
//! make worlds, build terrain graphs, check them and export them.
//!
//! It speaks JSON-RPC 2.0 over the standard input and output, a message a
//! line. Each tool is one of the command line's commands: the server runs
//! `massif-cli` itself with the arguments the tool's call gives, and hands
//! back what it printed. A command that crashes takes only its call with it.
//! Tools that draw a picture also give the picture.

use serde_json::{Map, Value, json};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::Command;

/// The protocol versions the server knows, the latest first.
const PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

/// The most text a call gives back: past it, the rest is in a file.
const MAX_TEXT: usize = 96 * 1024;

const INSTRUCTIONS: &str = "Massif makes Minecraft worlds (.massif files) and exports them to Minecraft. Usual path: massif_new (a world) → terrain_catalog (index, then one node at a time) → write a terrain graph (JSON) → terrain_validate → terrain_render (whole, or one node to check a mask) → terrain_build (the graph into the world) → massif_render / massif_stats to look at it → massif_spawn → massif_export. Paths are files on this computer, relative to the server's folder unless absolute. Tools that change a world write a new file (out) unless they say so; give the same path to change it in place. Heights are in blocks; the sea is at y 62 unless the world says otherwise; Minecraft builds from y -64 to 320; x grows east, z south.";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Str,
    Int,
    Num,
    Bool,
    /// `[[x, z], …]`, written as numbers one after another.
    Points,
    /// A path, or the JSON itself (an object or array), written to a file.
    JsonFile,
}

struct Arg {
    key: &'static str,
    kind: Kind,
    /// The option's flag (`--seed`); empty for a positional argument.
    flag: &'static str,
    required: bool,
    help: &'static str,
}

const fn pos(key: &'static str, kind: Kind, help: &'static str) -> Arg {
    Arg { key, kind, flag: "", required: true, help }
}
const fn opt_pos(key: &'static str, kind: Kind, help: &'static str) -> Arg {
    Arg { key, kind, flag: "", required: false, help }
}
const fn opt(key: &'static str, kind: Kind, flag: &'static str, help: &'static str) -> Arg {
    Arg { key, kind, flag, required: false, help }
}

struct Tool {
    name: &'static str,
    /// The command's words (`terrain render`).
    command: &'static [&'static str],
    description: &'static str,
    args: &'static [Arg],
    /// The argument naming the picture it writes: given back as an image.
    image: Option<&'static str>,
    /// Options before the positional arguments (a script's own arguments come last).
    options_first: bool,
    /// Never changes a file.
    read_only: bool,
}

const fn tool(name: &'static str, command: &'static [&'static str], description: &'static str, args: &'static [Arg]) -> Tool {
    Tool { name, command, description, args, image: None, options_first: false, read_only: false }
}
const fn reader(name: &'static str, command: &'static [&'static str], description: &'static str, args: &'static [Arg]) -> Tool {
    Tool { name, command, description, args, image: None, options_first: false, read_only: true }
}

use Kind::*;

const WORLD: Arg = pos("world", Str, "The .massif world to read.");
const OUT: Arg = pos("out", Str, "The .massif file to write (the same as world to change it in place).");
const AREA: Arg = opt("area", Str, "--area", "\"X,Z,SIZE\": a square of SIZE blocks from block X,Z (its north-west corner). Left out: the whole map.");

static TOOLS: &[Tool] = &[
    // --------------------------------------------------------- worlds --
    tool(
        "massif_new",
        &["new"],
        "Create a new world. Example: {\"out\": \"isles.massif\", \"size\": \"8x8\", \"landform\": \"islands\", \"seed\": 7}. Size is in tiles of 128 blocks (8x8 = 1024×1024 blocks). Next: give it terrain with terrain_build, or look at it with massif_render.",
        &[
            pos("out", Str, "The .massif file to create."),
            opt("size", Str, "--size", "WxD in tiles of 128 blocks, e.g. \"8x8\" (default) or \"16x16\"."),
            opt("landform", Str, "--landform", "flat, plains, hills (default), mountains or islands."),
            opt("seed", Int, "--seed", "The world's seed."),
            opt("name", Str, "--name", "The world's name."),
            opt("limits", Str, "--limits", "\"MIN..MAX\": the build limits, e.g. \"-64..320\"."),
            opt("relief", Int, "--relief", "How high the landform rises, in blocks."),
        ],
    ),
    reader("massif_info", &["info"], "What a world holds: name, seed, spawn, size, levels, dimensions. Example: {\"world\": \"isles.massif\"}.", &[WORLD]),
    reader("massif_verify", &["verify"], "Check that a .massif file reads back whole. Example: {\"world\": \"isles.massif\"}.", &[WORLD]),
    reader(
        "massif_probe",
        &["probe"],
        "What the export writes at given columns, one JSON line each: the top solid block (y and block state), the water over it, the biome. Example: {\"world\": \"isles.massif\", \"points\": [[0, 0], [412, -96]]}.",
        &[WORLD, opt_pos("points", Points, "Columns as [[x, z], …]."), opt("random", Int, "--random", "Also probe this many columns spread over the map.")],
    ),
    reader("massif_analyse", &["analyse"], "The survival check as Markdown: every block counted as the export writes it, what breaks survival, what is missing. Example: {\"world\": \"isles.massif\"}.", &[WORLD]),
    Tool {
        name: "massif_render",
        command: &["render"],
        description: "Draw a world from above, north up, and see it. Views: relief (default: terrain colours lit, water blue), height (blue under the sea, green→yellow→brown→white up), biome, terrain (the ground's blocks), water (blue, darker deeper), trees (dark green trunks, light green painted tree layers), slope (green flat, yellow 30°, red 60°+). area gives a close-up: up to 1024 blocks it draws a block a pixel. Returns the PNG and JSON (area, blocks_per_pixel, key/legend with each biome's or terrain's share). Example: {\"world\": \"isles.massif\", \"view\": \"biome\"}, or a close-up {\"world\": \"isles.massif\", \"view\": \"terrain\", \"area\": \"300,-120,256\"}.",
        args: &[WORLD, opt_pos("out", Str, "The PNG to write. Left out: a file in the temporary folder."), opt("view", Str, "--view", "relief, height, biome, terrain, water, trees or slope."), AREA, opt("pixels", Int, "--pixels", "The picture's longer side, in pixels.")],
        image: Some("out"),
        options_first: false,
        read_only: true,
    },
    reader(
        "massif_stats",
        &["stats"],
        "What a world is made of, as JSON: land_pct and water_pct; landmasses (count, and the largest with size in blocks, share of the land, centre, box, highest point); height (min, p10, median, mean, p90, max, histogram in bars of `bin` blocks); each biome's and terrain's area and share; trees (trunks, painted tree layers). Example: {\"world\": \"isles.massif\"} or {\"world\": \"isles.massif\", \"area\": \"0,0,512\"}.",
        &[WORLD, AREA, opt("step", Int, "--step", "Blocks between samples (default: 1 up to 4096 blocks a side)."), opt("bin", Int, "--bin", "Blocks a bar of the height histogram (16).")],
    ),
    tool(
        "massif_spawn",
        &["spawn"],
        "Set the world's spawn on column x, z, on its ground, once a player stands there safely: dry, no lava/magma/cactus/powder snow underfoot, no drop or wall over 2 blocks beside, no tree within 2 blocks. An unsafe column moves the spawn to the nearest safe one within radius (64), or with exact writes nothing. Writes the world in place unless out is given. Without x and z: checks the current spawn, writes nothing. Example: {\"world\": \"isles.massif\", \"x\": 412, \"z\": -96}.",
        &[
            WORLD,
            opt_pos("x", Int, "Block x of the column."),
            opt_pos("z", Int, "Block z of the column."),
            opt("out", Str, "--out", "Write the world here instead of in place."),
            opt("exact", Bool, "--exact", "Refuse an unsafe column rather than move to a safe one."),
            opt("radius", Int, "--radius", "How far to look for a safe column, in blocks (64)."),
        ],
    ),
    tool(
        "massif_export",
        &["export"],
        "Export a world to a Minecraft save folder. Example: {\"world\": \"isles.massif\", \"folder\": \"saves/Four Isles\", \"version\": \"1.21.4\", \"overwrite\": true}.",
        &[
            WORLD,
            pos("folder", Str, "The Minecraft world folder to write."),
            opt("version", Str, "--version", "Minecraft version, 1.7.10 to 26.3 (default 1.18.2, which later versions open)."),
            opt("void", Bool, "--void", "Nothing generates around the map (default: vanilla terrain)."),
            opt("survival", Bool, "--survival", "Survival mode."),
            opt("no_ores", Bool, "--no-ores", "Lay no ores."),
            opt("overwrite", Bool, "--overwrite", "Replace a folder that exists."),
            opt("rules", Str, "--rules", "Game rules: frozen, survival-safe, vanilla or map."),
            opt("regions", Str, "--regions", "Only some regions: \"x,z:x,z\"."),
        ],
    ),
    reader("massif_rules", &["rules"], "The game rules a preset writes. Example: {\"preset\": \"survival-safe\"}.", &[pos("preset", Str, "frozen, survival-safe or vanilla."), opt("version", Str, "--version", "Minecraft version.")]),
    tool("massif_import_worldpainter", &["import"], "Import a WorldPainter .world file. Example: {\"source\": \"old.world\", \"out\": \"old.massif\"}.", &[pos("source", Str, "The WorldPainter .world file."), OUT]),
    tool(
        "massif_import_minecraft",
        &["import-minecraft"],
        "Import a Minecraft world folder as a Massif world. Example: {\"source\": \"saves/My World\", \"out\": \"mine.massif\", \"area\": \"-16,-16,16,16\"}.",
        &[
            pos("source", Str, "The Minecraft world folder."),
            OUT,
            opt("above", Str, "--above", "What stands on the ground: keep, trees or drop."),
            opt("area", Str, "--area", "\"X0,Z0,X1,Z1\" in chunks."),
            opt("nether", Bool, "--nether", "The Nether."),
            opt("end", Bool, "--end", "The End."),
            opt("caves", Bool, "--caves", "Import the caves."),
            opt("mixes", Bool, "--mixes", "Keep mixes of blocks."),
            opt("no_covers", Bool, "--no-covers", "No ground covers."),
        ],
    ),
    reader("massif_water", &["water"], "A report of a world's water: seas, lakes, rivers, leaks. Example: {\"world\": \"isles.massif\"}.", &[WORLD]),
    tool(
        "massif_rivers",
        &["rivers"],
        "Carve rivers over the whole map where water would flow. Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\", \"threshold\": 400}.",
        &[
            WORLD,
            OUT,
            opt("threshold", Num, "--threshold", "How much ground must drain to a place for a river to start there."),
            opt("depth", Num, "--depth", "Depth in blocks."),
            opt("width", Num, "--width", "Width in blocks."),
            opt("banks", Num, "--banks", "Width of the banks."),
            opt("lakes", Num, "--lakes", "Lakes in hollows along them."),
        ],
    ),
    tool("massif_lakes", &["lakes"], "Fill the map's hollows with lakes. Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\"}.", &[WORLD, OUT]),
    tool("massif_spring", &["spring"], "A river from each source column down to the sea. Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\", \"points\": [[120, 40]]}.", &[WORLD, OUT, pos("points", Points, "Sources as [[x, z], …].")]),
    tool("massif_crop", &["crop"], "A part of a world as a world of its own. Example: {\"world\": \"isles.massif\", \"out\": \"part.massif\", \"x0\": 0, \"z0\": 0, \"x1\": 512, \"z1\": 512}.", &[WORLD, OUT, pos("x0", Int, "West edge."), pos("z0", Int, "North edge."), pos("x1", Int, "East edge."), pos("z1", Int, "South edge.")]),
    tool(
        "massif_caves",
        &["caves"],
        "Caves as the game's over the whole map; biomes adds lush caves, dripstone caves and the deep dark. Prints places to check in the game. Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\", \"biomes\": true}.",
        &[WORLD, OUT, opt("biomes", Bool, "--biomes", "Cave biomes."), opt("seed", Int, "--seed", "Seed."), opt("keep", Bool, "--keep", "Keep the caves painted already.")],
    ),
    Tool {
        name: "massif_cut",
        command: &["cut"],
        description: "A picture of the map cut at height y: rock grey, air dark, water blue, lava orange, sky white. Returns the PNG and the counts. Example: {\"world\": \"isles.massif\", \"y\": 20}.",
        args: &[WORLD, pos("y", Int, "The height to cut at."), opt_pos("out", Str, "The PNG to write. Left out: a temporary file."), opt("rect", Str, "--rect", "\"X0,Z0,X1,Z1\" in blocks.")],
        image: Some("out"),
        options_first: false,
        read_only: true,
    },
    tool(
        "massif_structure",
        &["structure"],
        "Place one of the game's structures, read from the game's jar: village_plains, ancient_city, trial_chambers… Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\", \"kind\": \"village_plains\", \"x\": 200, \"z\": 140}.",
        &[
            WORLD,
            OUT,
            pos("kind", Str, "The structure's name."),
            pos("x", Int, "Block x."),
            pos("z", Int, "Block z."),
            opt("y", Int, "--y", "Its height, for those placed at a depth."),
            opt("seed", Int, "--seed", "Seed."),
            opt("turn", Int, "--turn", "Quarter turns, 0 to 3."),
            opt("jar", Str, "--jar", "The game's jar (else the newest found)."),
            opt("keep_land", Bool, "--keep-land", "Leave the ground as it is."),
        ],
    ),
    reader("massif_structure_checks", &["structure-checks"], "What to confirm in the game of the structures placed, one JSON line each. Example: {\"world\": \"isles.massif\"}.", &[WORLD]),
    tool(
        "massif_village",
        &["village"],
        "Build a village over a rectangle of blocks. Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\", \"x0\": 100, \"z0\": 100, \"x1\": 260, \"z1\": 240, \"theme\": \"Plains\", \"houses\": 12}.",
        &[
            WORLD,
            OUT,
            pos("x0", Int, "West edge."),
            pos("z0", Int, "North edge."),
            pos("x1", Int, "East edge."),
            pos("z1", Int, "South edge."),
            opt("theme", Str, "--theme", "Plains, Desert, Savanna, Snowy, Taiga…"),
            opt("pack", Str, "--pack", "A village pack folder instead of a theme."),
            opt("walls", Bool, "--walls", "Walls round it."),
            opt("enclosure", Str, "--enclosure", "Style of enclosure."),
            opt("seed", Int, "--seed", "Seed."),
            opt("houses", Int, "--houses", "How many houses."),
            opt("size_bias", Num, "--size-bias", "-1 (small houses) to 1 (large)."),
            opt("road", Str, "--road", "theme, dirt, premium, stone or planks."),
            opt("density", Num, "--density", "0.2 to 1."),
            opt("spread", Num, "--spread", "0 to 1."),
            opt("props", Num, "--props", "0 to 1."),
            opt("fields", Num, "--fields", "0 to 1."),
            opt("mill", Str, "--mill", "auto, wind, water or none."),
            opt("jar", Str, "--jar", "The game's jar."),
        ],
    ),
    reader("massif_village_check", &["village-check"], "What Massif reads of a village pack, and what is wrong in it. Example: {\"pack\": \"packs/my-village\"}.", &[pos("pack", Str, "The pack's folder.")]),
    Tool {
        name: "massif_script",
        command: &["script"],
        description: "Run a Lua script of Massif's API (.lua) or a WorldPainter JavaScript (.js) on a world. The script reads and writes only its own folder, the current one, its arguments and allow folders; no network. Example: {\"script\": \"paint.lua\", \"world\": \"isles.massif\", \"out\": \"isles.massif\"}.",
        args: &[
            opt("world", Str, "--world", "The world it works on (.massif or WorldPainter .world)."),
            opt("out", Str, "--out", "Where to save the world once the script is done."),
            opt("allow", Str, "--allow", "A further folder it may read and write."),
            opt("param", Str, "--param", "A parameter, \"name=value\"."),
            pos("script", Str, "The .lua or .js file."),
            opt_pos("arguments", Str, "The script's arguments, separated by spaces."),
        ],
        image: None,
        options_first: true,
        read_only: false,
    },
    // ---------------------------------------------------- terrain graphs --
    reader(
        "terrain_catalog",
        &["terrain", "catalog"],
        "The node catalogue for terrain graphs, a piece at a time. With no node: the index, every node type and shipped composite in one line each (type, family, summary). With node: that type alone (summary, help, inputs, outputs, settings with defaults and ranges, an example). Example: {} then {\"node\": \"coast.island\"}.",
        &[opt("node", Str, "--node", "A type (coast.island, erosion.hydraulic@2), its label (Island) or a composite (massif:alpine-range).")],
    ),
    reader(
        "terrain_schema",
        &["terrain", "schema"],
        "The JSON Schema of terrain graphs. With node: one node type's schema, valid by itself. With page: the whole schema in pages of about 60 KB, each valid JSON; page 1 says how many there are and holds the graph's own schema; merge the $defs of every page into it for the whole. Example: {\"node\": \"noise.fbm\"} or {\"page\": 1}.",
        &[opt("node", Str, "--node", "One node type."), opt("page", Int, "--page", "A page, from 1."), opt("page_size", Int, "--page-size", "Kilobytes a page (60)."), opt("compact", Bool, "--compact", "On one line.")],
    ),
    reader(
        "terrain_validate",
        &["terrain", "validate"],
        "Check a terrain graph: every mistake with its path (nodes.hills.params.hieght) and the name it probably meant. Example: {\"graph\": \"isles.json\"} or the graph itself: {\"graph\": {\"nodes\": {…}}}.",
        &[pos("graph", JsonFile, "The graph: a .json path, or the graph object itself.")],
    ),
    tool(
        "terrain_patch",
        &["terrain", "patch"],
        "Edit a terrain graph a step at a time. Edits: [{\"op\": \"add\", \"id\": \"hills\", \"type\": \"noise.fbm\", \"params\": {\"height\": 300}}, {\"op\": \"link\", \"from\": \"hills\", \"to\": \"out\", \"input\": \"height\"}, {\"op\": \"set\", \"node\": \"hills\", \"param\": \"scale\", \"value\": 900}, {\"op\": \"unlink\", \"to\": \"out\", \"input\": \"water\"}, {\"op\": \"remove\", \"node\": \"old\"}, {\"op\": \"bypass\", \"node\": \"worn\", \"on\": true}], also rename, frame, group…, or a JSON Patch. Without out it prints the new graph. Example: {\"graph\": \"isles.json\", \"edits\": […], \"out\": \"isles.json\"}.",
        &[pos("graph", JsonFile, "The graph: a path or the object."), pos("edits", JsonFile, "The edits: a path or the array."), opt("out", Str, "--out", "Where to write the graph."), opt("layout", Bool, "--layout", "Lay the nodes out again.")],
    ),
    Tool {
        name: "terrain_render",
        command: &["terrain", "render"],
        description: "Draw a terrain graph's result from above, shaded, and see it; with node, one node's output alone to check it: a mask in greys (0 black, 1 white), a height as relief, a colour as is, terrains and biomes a colour each, with its min, max and mean. Example: {\"graph\": \"isles.json\"} or {\"graph\": \"island.json\", \"node\": \"island.land\", \"pixels\": 512}.",
        args: &[
            pos("graph", JsonFile, "The graph: a path or the object."),
            opt_pos("out", Str, "The PNG to write. Left out: a temporary file."),
            opt("node", Str, "--node", "A node id, or id.output."),
            opt("pixels", Int, "--pixels", "Pixels a side (1024)."),
            opt("size", Int, "--size", "The terrain's side in blocks, instead of the graph's."),
            opt("cpu", Bool, "--cpu", "Without the GPU."),
        ],
        image: Some("out"),
        options_first: false,
        read_only: true,
    },
    reader("terrain_migrate", &["terrain", "migrate"], "The terrain graph a world keeps, migrated to the current format. Example: {\"world\": \"isles.massif\"}.", &[WORLD, opt("out", Str, "--out", "Write it here instead of printing it.")]),
    tool(
        "terrain_build",
        &["terrain", "build"],
        "Build a terrain graph into a world, as Convert does in the app: heights, water, terrains, biomes, forests, caves. Example: {\"world\": \"isles.massif\", \"out\": \"isles.massif\", \"graph\": \"isles.json\"}.",
        &[WORLD, OUT, opt("graph", JsonFile, "--graph", "The graph: a path or the object (left out: the world's own)."), opt("samples", Int, "--samples", "Samples a side."), opt("cpu", Bool, "--cpu", "Without the GPU.")],
    ),
    // ---------------------------------------------------- MassifScript --
    reader("mscript_guide", &["mscript", "guide"], "The guide to MassifScript, the terrain graph as text: the language, every node, examples. Example: {} or {\"graph\": \"isles.json\"}.", &[opt("graph", Str, "--graph", "Add this graph (.json or .mscript) as a script."), opt("reference", Bool, "--reference", "The full reference of every node.")]),
    tool("mscript_build", &["mscript", "build"], "Make a MassifScript file into a graph. Example: {\"script\": \"isles.mscript\", \"out\": \"isles.json\"}.", &[pos("script", Str, "The .mscript file."), pos("out", Str, "The graph .json to write.")]),
    reader("mscript_check", &["mscript", "check"], "Say what is wrong in a MassifScript file, by line and column. Example: {\"script\": \"isles.mscript\"}.", &[pos("script", Str, "The .mscript file.")]),
    reader("mscript_decompile", &["mscript", "decompile"], "Write a graph as MassifScript. Example: {\"graph\": \"isles.json\"}.", &[pos("graph", JsonFile, "The graph: a path or the object."), opt("title", Str, "--title", "A title.")]),
];

fn schema_of(t: &Tool) -> Value {
    let mut props = Map::new();
    let mut required = Vec::new();
    for a in t.args {
        let ty = match a.kind {
            Str => json!({ "type": "string" }),
            Int => json!({ "type": "integer" }),
            Num => json!({ "type": "number" }),
            Bool => json!({ "type": "boolean" }),
            Points => json!({ "type": "array", "items": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 } }),
            JsonFile => json!({ "type": ["string", "object", "array"] }),
        };
        let mut p = ty;
        p["description"] = json!(a.help);
        props.insert(a.key.into(), p);
        if a.required && t.image.is_none_or(|k| k != a.key) {
            required.push(a.key);
        }
    }
    json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false })
}

fn tool_json(t: &Tool) -> Value {
    json!({ "name": t.name, "description": t.description, "inputSchema": schema_of(t), "annotations": { "readOnlyHint": t.read_only, "openWorldHint": false } })
}

/// A scratch file of the server's own.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("massif-mcp-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    dir.join(format!("{}-{name}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
}

/// The command line a call stands for, and the picture it writes.
fn command_line(t: &Tool, given: &Map<String, Value>) -> Result<(Vec<String>, Option<PathBuf>), String> {
    if let Some(k) = given.keys().find(|k| !t.args.iter().any(|a| a.key == k.as_str())) {
        let known: Vec<&str> = t.args.iter().map(|a| a.key).collect();
        return Err(format!("{} has no argument “{k}”: it takes {}", t.name, known.join(", ")));
    }
    let (mut positional, mut options) = (Vec::new(), Vec::new());
    let mut image = None;
    for a in t.args {
        let v = given.get(a.key).filter(|v| !v.is_null());
        let v = match (v, t.image == Some(a.key)) {
            (Some(v), _) => v.clone(),
            (None, true) => {
                let p = scratch(&format!("{}.png", t.name));
                Value::String(p.display().to_string())
            }
            (None, false) if a.required => return Err(format!("{} needs “{}”: {}", t.name, a.key, a.help)),
            (None, false) => continue,
        };
        let words: Vec<String> = match (a.kind, &v) {
            (Bool, Value::Bool(b)) => {
                if *b {
                    options.push(a.flag.to_owned());
                }
                continue;
            }
            (Bool, _) => return Err(format!("“{}” is true or false", a.key)),
            (Int, Value::Number(n)) if n.is_i64() => vec![n.to_string()],
            (Int, _) => return Err(format!("“{}” is a whole number", a.key)),
            (Num, Value::Number(n)) => vec![n.to_string()],
            (Num, _) => return Err(format!("“{}” is a number", a.key)),
            (Str, Value::String(s)) if a.key == "arguments" => s.split_whitespace().map(str::to_owned).collect(),
            (Str, Value::String(s)) => vec![s.clone()],
            (Str, Value::Number(n)) => vec![n.to_string()],
            (Str, _) => return Err(format!("“{}” is a string", a.key)),
            (Points, Value::Array(list)) => {
                let mut out = Vec::new();
                for p in list {
                    match p.as_array().map(|p| p.iter().filter_map(Value::as_i64).collect::<Vec<_>>()).as_deref() {
                        Some([x, z]) => out.extend([x.to_string(), z.to_string()]),
                        _ => return Err(format!("“{}” is a list of [x, z] pairs of whole numbers", a.key)),
                    }
                }
                out
            }
            (Points, _) => return Err(format!("“{}” is a list of [x, z] pairs", a.key)),
            (JsonFile, Value::String(s)) if !s.trim_start().starts_with(['{', '[']) => vec![s.clone()],
            (JsonFile, v) => {
                let v = match v {
                    Value::String(s) => serde_json::from_str(s).map_err(|e| format!("“{}” is not valid JSON: {e}", a.key))?,
                    v => v.clone(),
                };
                let p = scratch(&format!("{}.json", a.key));
                std::fs::write(&p, v.to_string()).map_err(|e| e.to_string())?;
                vec![p.display().to_string()]
            }
        };
        if t.image == Some(a.key) {
            image = words.first().map(PathBuf::from);
        }
        if a.flag.is_empty() {
            positional.extend(words);
        } else {
            for w in words {
                options.push(a.flag.to_owned());
                options.push(w);
            }
        }
    }
    let mut line: Vec<String> = t.command.iter().map(|s| (*s).to_owned()).collect();
    if t.options_first {
        line.extend(options);
        line.extend(positional);
    } else {
        line.extend(positional);
        line.extend(options);
    }
    Ok((line, image))
}

fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            out.push(if k <= c.len() { A[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

/// Text past [`MAX_TEXT`] kept whole in a file, the call saying where.
fn bounded(text: String, what: &str) -> String {
    if text.len() <= MAX_TEXT {
        return text;
    }
    let path = scratch(&format!("{what}.txt"));
    let _ = std::fs::write(&path, &text);
    let mut cut = MAX_TEXT;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}\n\n[cut at {} KB of {} KB: the whole is in {}]", &text[..cut], MAX_TEXT / 1024, text.len() / 1024, path.display())
}

/// Runs a tool: the content it gives back, and whether it failed.
fn call(name: &str, given: &Map<String, Value>) -> (Vec<Value>, bool) {
    let Some(t) = TOOLS.iter().find(|t| t.name == name) else {
        return (vec![json!({ "type": "text", "text": format!("there is no tool “{name}”") })], true);
    };
    let (line, image) = match command_line(t, given) {
        Ok(l) => l,
        Err(e) => return (vec![json!({ "type": "text", "text": e })], true),
    };
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("massif-cli"));
    let output = match Command::new(exe).args(&line).stdin(std::process::Stdio::null()).output() {
        Ok(o) => o,
        Err(e) => return (vec![json!({ "type": "text", "text": format!("could not run massif-cli: {e}") })], true),
    };
    let stdout = String::from_utf8_lossy(&output.stdout).trim_end().to_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).trim_end().to_owned();
    let failed = !output.status.success();
    let mut text = stdout;
    if !stderr.is_empty() {
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(if failed { "" } else { "notes: " });
        text.push_str(&stderr);
    }
    if text.is_empty() {
        text = if failed { "failed".into() } else { "done".into() };
    }
    let mut content = vec![json!({ "type": "text", "text": bounded(text, name) })];
    if !failed
        && let Some(path) = image
        && let Ok(bytes) = std::fs::read(&path)
        && bytes.len() <= 8 << 20
    {
        content.push(json!({ "type": "image", "data": base64(&bytes), "mimeType": "image/png" }));
    }
    (content, failed)
}

fn answer(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// One message in, its answer (none for a notification).
fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOLS[0]);
            let version = PROTOCOLS.iter().find(|v| **v == asked).copied().unwrap_or(PROTOCOLS[0]);
            answer(
                &id,
                json!({ "protocolVersion": version, "capabilities": { "tools": { "listChanged": false } }, "serverInfo": { "name": "massif", "title": "Massif", "version": env!("CARGO_PKG_VERSION") }, "instructions": INSTRUCTIONS }),
            )
        }
        "ping" => answer(&id, json!({})),
        "tools/list" => answer(&id, json!({ "tools": TOOLS.iter().map(tool_json).collect::<Vec<_>>() })),
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Value::as_str) else { return Some(failure(&id, -32602, "tools/call needs a name")) };
            let empty = Map::new();
            let given = params.get("arguments").and_then(Value::as_object).unwrap_or(&empty);
            let (content, failed) = call(name, given);
            if !TOOLS.iter().any(|t| t.name == name) {
                return Some(failure(&id, -32602, &format!("there is no tool “{name}”")));
            }
            answer(&id, json!({ "content": content, "isError": failed }))
        }
        "resources/list" => answer(&id, json!({ "resources": [] })),
        "prompts/list" => answer(&id, json!({ "prompts": [] })),
        other => failure(&id, -32601, &format!("no method “{other}”")),
    })
}

/// `massif-cli mcp`: serves until the input closes.
pub fn cmd(args: super::Args) -> super::Res<()> {
    args.positional([])?;
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Array(batch)) => {
                let replies: Vec<Value> = batch.iter().filter_map(handle).collect();
                (!replies.is_empty()).then_some(Value::Array(replies))
            }
            Ok(msg) => handle(&msg),
            Err(e) => Some(failure(&Value::Null, -32700, &format!("not JSON: {e}"))),
        };
        if let Some(reply) = reply {
            writeln!(stdout, "{reply}").map_err(|e| e.to_string())?;
            stdout.flush().map_err(|e| e.to_string())?;
        }
    }
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join(format!("massif-mcp-{}", std::process::id())));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_is_described_with_an_example() {
        let mut names = std::collections::HashSet::new();
        for t in TOOLS {
            assert!(names.insert(t.name), "{} twice", t.name);
            assert!(t.description.contains("Example"), "{}", t.name);
            assert!(t.name.len() <= 64 && t.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
            let _ = schema_of(t);
        }
    }

    #[test]
    fn calls_become_command_lines() {
        let t = TOOLS.iter().find(|t| t.name == "massif_spawn").unwrap();
        let given = json!({ "world": "a.massif", "x": 4, "z": -9, "exact": true }).as_object().unwrap().clone();
        assert_eq!(command_line(t, &given).unwrap().0, ["spawn", "a.massif", "4", "-9", "--exact"]);
        let t = TOOLS.iter().find(|t| t.name == "massif_probe").unwrap();
        let given = json!({ "world": "a.massif", "points": [[1, 2], [3, -4]] }).as_object().unwrap().clone();
        assert_eq!(command_line(t, &given).unwrap().0, ["probe", "a.massif", "1", "2", "3", "-4"]);
        let t = TOOLS.iter().find(|t| t.name == "massif_render").unwrap();
        let given = json!({ "world": "a.massif", "view": "slope" }).as_object().unwrap().clone();
        let (line, image) = command_line(t, &given).unwrap();
        assert_eq!(line[..2], ["render", "a.massif"]);
        assert!(image.is_some() && line.ends_with(&["--view".to_owned(), "slope".to_owned()]));
        let bad = json!({ "wrld": "a.massif" }).as_object().unwrap().clone();
        assert!(command_line(t, &bad).unwrap_err().contains("wrld"));
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
    }

    #[test]
    fn the_handshake_answers() {
        let init = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26" } })).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert!(handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
        let list = handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
        assert!(list["result"]["tools"].as_array().unwrap().len() >= 30);
    }
}
