//! SatMap (`color.satmap`): the ground coloured as satellite pictures show
//! mountains, from its height, its slope, its hollows and what erosion did
//! to it. A palette is two gradients over the height — the ground's (soil,
//! grass, snow) and the rock's — and two colours: the sediment laid in the
//! valleys and the dark of gullies. Steep ground takes the rock's gradient,
//! gentle ground the ground's; hollows and the water's paths darken toward
//! the gully colour, crests lighten, deposits take the sediment's colour.

use crate::kernel::{Ctx, Footprint, Grid};
use crate::noise::Fbm;
use crate::params::{Params, Value, eval_gradient, parse_color};
use crate::registry::{Choice, Family, Kernel, NodeSpec, ParamSpec, PortKind, PortSpec, Section, Unit};
use crate::space::Space;
use massif_core::graph::materials;

/// A palette: the ground's and the rock's gradients over the height (sRGB
/// stops from the lowest ground at 0 to the highest at 1), the colour of
/// sediment and the colour of gullies.
pub struct Palette {
    pub name: &'static str,
    pub ground: &'static [(f64, &'static str)],
    pub rock: &'static [(f64, &'static str)],
    pub sediment: &'static str,
    pub gully: &'static str,
}

/// The palettes Massif ships, after satellite pictures of real ranges.
pub static PALETTES: &[Palette] = &[
    Palette {
        name: "alpine",
        ground: &[(0.0, "#4a5a2c"), (0.3, "#66693a"), (0.55, "#7a7158"), (0.74, "#8b8780"), (0.82, "#dfe3e7"), (1.0, "#f4f6f8")],
        rock: &[(0.0, "#5c5850"), (0.5, "#74716a"), (0.8, "#8a8883"), (1.0, "#b4b7bb")],
        sediment: "#8b8170",
        gully: "#36332e",
    },
    Palette {
        name: "olive",
        ground: &[(0.0, "#46472a"), (0.45, "#575733"), (0.8, "#666243"), (1.0, "#747059")],
        rock: &[(0.0, "#716d66"), (0.6, "#88847c"), (1.0, "#9c9891")],
        sediment: "#7a735a",
        gully: "#2f2d28",
    },
    Palette {
        name: "ochre",
        ground: &[(0.0, "#6f6146"), (0.35, "#8b7a58"), (0.75, "#9e8c66"), (1.0, "#ad9c78")],
        rock: &[(0.0, "#4e4033"), (0.5, "#604e3c"), (1.0, "#76644e")],
        sediment: "#a99a76",
        gully: "#29241f",
    },
    Palette {
        name: "desert",
        ground: &[(0.0, "#dcc195"), (0.4, "#d2a875"), (0.8, "#c38d5c"), (1.0, "#b57a4d")],
        rock: &[(0.0, "#a5653f"), (0.5, "#8f5236"), (1.0, "#7a4630")],
        sediment: "#e2cda2",
        gully: "#6a4630",
    },
    Palette {
        name: "badlands",
        ground: &[(0.0, "#b5552d"), (0.14, "#d68a4a"), (0.28, "#e8c38a"), (0.42, "#a0432a"), (0.56, "#d9a06a"), (0.7, "#8c3d27"), (0.85, "#e3c9a0"), (1.0, "#b05a35")],
        rock: &[(0.0, "#9a4627"), (0.14, "#b87440"), (0.28, "#caa574"), (0.42, "#843722"), (0.56, "#b9875a"), (0.7, "#723220"), (0.85, "#c4ab86"), (1.0, "#94492b")],
        sediment: "#d8b88c",
        gully: "#5e3222",
    },
    Palette {
        name: "highlands",
        ground: &[(0.0, "#3c6229"), (0.4, "#557634"), (0.75, "#75774a"), (1.0, "#8a8672")],
        rock: &[(0.0, "#67635c"), (0.6, "#7f7c76"), (1.0, "#96938e")],
        sediment: "#857858",
        gully: "#303b26",
    },
    Palette {
        name: "tundra",
        ground: &[(0.0, "#5c6848"), (0.35, "#777a5f"), (0.62, "#96948a"), (0.8, "#dcdfe1"), (1.0, "#f4f6f8")],
        rock: &[(0.0, "#5a5a56"), (0.6, "#767672"), (1.0, "#a3a5a7")],
        sediment: "#8b8878",
        gully: "#383a37",
    },
    Palette {
        name: "volcanic",
        ground: &[(0.0, "#3a3532"), (0.4, "#4a3f38"), (0.75, "#5c4d43"), (1.0, "#776b63")],
        rock: &[(0.0, "#292726"), (0.6, "#383432"), (1.0, "#4d4744")],
        sediment: "#685748",
        gully: "#1b1a1a",
    },
    Palette {
        name: "stone",
        ground: &[(0.0, "#83868a"), (0.6, "#9c9fa3"), (1.0, "#b6b9bd")],
        rock: &[(0.0, "#6a6d71"), (0.6, "#7f8286"), (1.0, "#999ca0")],
        sediment: "#a4a5a5",
        gully: "#45494e",
    },
    Palette {
        name: "tropical",
        ground: &[(0.0, "#e3d3a3"), (0.05, "#3f8a33"), (0.45, "#2c6e2a"), (0.8, "#456137"), (1.0, "#5f6650")],
        rock: &[(0.0, "#55544c"), (0.6, "#66655c"), (1.0, "#7a7a70")],
        sediment: "#8a7b55",
        gully: "#1f3319",
    },
];

const PALETTE_CHOICES: &[Choice] = &[
    Choice { value: "alpine", label: "Alpine", help: "Green valleys, olive and brown meadows, grey rock, snow on the summits." },
    Choice { value: "olive", label: "Olive ridge", help: "Olive grass on gentle slopes, grey rock on steep ones." },
    Choice { value: "ochre", label: "Ochre", help: "Dry ochre ground, dark brown rock in the gullies and on the cliffs." },
    Choice { value: "desert", label: "Desert", help: "Pale sand on the flats, red rock on the slopes." },
    Choice { value: "badlands", label: "Badlands", help: "Bands of red, orange and cream rock by height." },
    Choice { value: "highlands", label: "Highlands", help: "Green hills, olive moors, grey crags." },
    Choice { value: "tundra", label: "Tundra", help: "Olive moss, grey stone, snow." },
    Choice { value: "volcanic", label: "Volcanic", help: "Black basalt and ash, rusty slopes." },
    Choice { value: "stone", label: "Stone", help: "Bare grey stone, darker in the gullies." },
    Choice { value: "tropical", label: "Tropical", help: "White sand, deep greens, dark rock." },
    Choice { value: "custom", label: "Custom", help: "The gradients and colours under Custom palette." },
];

/// The real blocks a palette lays, zone by zone: the ground's over the
/// height (as its colours, from 0 to 1), the rock's, thin beds of rock by
/// height in turn (badlands), and the blocks of scree, deposits and the
/// water's paths. Minecraft ids, all of them in [`materials::MATERIALS`].
pub struct Blocks {
    pub ground: &'static [(f32, &'static str)],
    pub rock: &'static [(f32, &'static str)],
    pub strata: &'static [&'static str],
    pub scree: &'static str,
    pub sediment: &'static str,
    pub gully: &'static str,
}

const fn b(ground: &'static [(f32, &'static str)], rock: &'static [(f32, &'static str)], strata: &'static [&'static str], scree: &'static str, sediment: &'static str, gully: &'static str) -> Blocks {
    Blocks { ground, rock, strata, scree, sediment, gully }
}

/// Each palette's blocks, by its name (Custom has none: its colours become
/// the nearest blocks).
pub static PALETTE_BLOCKS: &[(&str, Blocks)] = &[
    ("alpine", b(&[(0.0, "minecraft:grass_block"), (0.52, "minecraft:coarse_dirt"), (0.7, "minecraft:stone"), (0.8, "minecraft:snow_block")], &[(0.0, "minecraft:stone"), (0.45, "minecraft:andesite"), (0.88, "minecraft:calcite")], &[], "minecraft:gravel", "minecraft:coarse_dirt", "minecraft:gravel")),
    ("olive", b(&[(0.0, "minecraft:grass_block"), (0.8, "minecraft:coarse_dirt")], &[(0.0, "minecraft:andesite"), (0.6, "minecraft:stone")], &[], "minecraft:gravel", "minecraft:coarse_dirt", "minecraft:coarse_dirt")),
    ("ochre", b(&[(0.0, "minecraft:coarse_dirt"), (0.45, "minecraft:packed_mud"), (0.85, "minecraft:sandstone")], &[(0.0, "minecraft:brown_terracotta"), (0.5, "minecraft:dripstone_block"), (0.9, "minecraft:granite")], &[], "minecraft:gravel", "minecraft:sand", "minecraft:mud")),
    ("desert", b(&[(0.0, "minecraft:sand"), (0.4, "minecraft:sandstone"), (0.75, "minecraft:red_sand")], &[(0.0, "minecraft:sandstone"), (0.35, "minecraft:orange_terracotta"), (0.7, "minecraft:terracotta")], &[], "minecraft:sand", "minecraft:sand", "minecraft:terracotta")),
    (
        "badlands",
        b(
            &[(0.0, "minecraft:red_sand"), (0.9, "minecraft:coarse_dirt")],
            &[(0.0, "minecraft:terracotta")],
            &["minecraft:terracotta", "minecraft:orange_terracotta", "minecraft:terracotta", "minecraft:red_terracotta", "minecraft:yellow_terracotta", "minecraft:terracotta", "minecraft:white_terracotta", "minecraft:orange_terracotta", "minecraft:brown_terracotta", "minecraft:light_gray_terracotta", "minecraft:red_terracotta"],
            "minecraft:red_sand",
            "minecraft:red_sand",
            "minecraft:coarse_dirt",
        ),
    ),
    ("highlands", b(&[(0.0, "minecraft:grass_block"), (0.75, "minecraft:coarse_dirt")], &[(0.0, "minecraft:andesite"), (0.6, "minecraft:stone")], &[], "minecraft:gravel", "minecraft:coarse_dirt", "minecraft:dirt")),
    ("tundra", b(&[(0.0, "minecraft:grass_block"), (0.35, "minecraft:coarse_dirt"), (0.62, "minecraft:stone"), (0.8, "minecraft:snow_block")], &[(0.0, "minecraft:stone"), (0.6, "minecraft:andesite"), (0.9, "minecraft:calcite")], &[], "minecraft:gravel", "minecraft:gravel", "minecraft:coarse_dirt")),
    ("volcanic", b(&[(0.0, "minecraft:smooth_basalt"), (0.4, "minecraft:tuff")], &[(0.0, "minecraft:blackstone"), (0.6, "minecraft:basalt")], &[], "minecraft:gravel", "minecraft:coarse_dirt", "minecraft:blackstone")),
    ("stone", b(&[(0.0, "minecraft:stone"), (0.6, "minecraft:andesite")], &[(0.0, "minecraft:stone"), (0.6, "minecraft:andesite")], &[], "minecraft:gravel", "minecraft:gravel", "minecraft:tuff")),
    ("tropical", b(&[(0.0, "minecraft:sand"), (0.05, "minecraft:grass_block"), (0.45, "minecraft:moss_block"), (0.8, "minecraft:coarse_dirt")], &[(0.0, "minecraft:stone"), (0.6, "minecraft:andesite")], &[], "minecraft:gravel", "minecraft:coarse_dirt", "minecraft:mud")),
];

/// The blocks of the palette named `name`.
pub fn blocks_of(name: &str) -> Option<&'static Blocks> {
    PALETTE_BLOCKS.iter().find(|(n, _)| *n == name).map(|(_, b)| b)
}

pub static SATMAP: NodeSpec = NodeSpec {
    id: "color.satmap",
    label: "SatMap",
    family: Family::Color,
    summary: "Colours the ground as satellite pictures of mountains do: by height and slope, darker in gullies and where water runs, sediment in the valleys, from a palette.",
    help: "Connect the relief to Height; connect an Erosion or Micro erosion node's Flow, Wear and Deposition masks too, and a Rock slide's Scree and Rock, for colours that follow its gullies, fans, scree and faces. The palette gives the ground's colours over the height (soil, grass, snow) and the rock's: slopes steeper than Rock from take the rock's, frayed by Variation. Hollows and the water's paths darken toward the gully colour, crests lighten (Cavity, Flow), worn ground shows rock (Wear), deposits take the sediment's colour (Deposition), scree a paler broken rock (Scree), and bare faces the rock's (Cliffs). Detail darkens and lightens the finest rills and ribs; Tones gives the rock beds and grain and the colours warmer and cooler patches. Auto spreads the palette from the relief's lowest to its highest ground. Custom uses the gradients and colours of Custom palette: start from a palette you like and change them. The colours are the preview's; the blocks follow the palette: Terrain gives each place the palette's block for its zone (the ground's by height, rock, thin beds of terracotta for Badlands, scree, deposits, the water's paths), in areas with organic edges. Feed the Map Output's Albedo with the colours: when its Terrain is left empty, Apply lays this palette's blocks (Custom has none: the blocks nearest to its colours). The Rock output is a mask of where rock shows, for Terrain layers.",
    keywords: &["satmap", "satellite", "colour", "color", "albedo", "palette", "texture", "lut", "gradient", "colorize", "colourize"],
    inputs: &[
        PortSpec::new("height", "Height", PortKind::Height, "The relief to colour."),
        PortSpec::new("flow", "Flow", PortKind::Mask, "Where water runs (an Erosion node's Flow): darkened toward the gully colour.").optional(),
        PortSpec::new("wear", "Wear", PortKind::Mask, "Where the ground was worn away (an Erosion node's Wear): rock shows.").optional(),
        PortSpec::new("deposition", "Deposition", PortKind::Mask, "Where sediment settled (an Erosion node's Deposition): the sediment colour.").optional(),
        PortSpec::new("scree", "Scree", PortKind::Mask, "Where scree lies (a Rock slide's Scree): broken rock, paler than the faces.").optional(),
        PortSpec::new("cliffs", "Cliffs", PortKind::Mask, "Bare faces (a Rock slide's Rock): the rock's colours, whatever the slope.").optional(),
    ],
    outputs: &[
        PortSpec::new("color", "Colour", PortKind::Color, "The colours, for the preview."),
        PortSpec::new("rock", "Rock", PortKind::Mask, "1 where the rock's colours show."),
        PortSpec::new("terrain", "Terrain", PortKind::Terrain, "The palette's blocks, zone by zone: what Apply lays."),
    ],
    params: &[
        ParamSpec::choice("palette", "Palette", PALETTE_CHOICES, "alpine", "The colours, after satellite pictures of real ranges, or Custom."),
        ParamSpec::flag("auto", "Auto", true, "Spread the palette from the relief's lowest to its highest ground."),
        ParamSpec::float("low", "Low", Unit::Blocks, 62.0, -4096.0, 4096.0, "The height that takes the palette's first colours, when Auto is off.").soft(-64.0, 320.0),
        ParamSpec::float("high", "High", Unit::Blocks, 300.0, -4096.0, 4096.0, "The height that takes its last colours, when Auto is off.").soft(-64.0, 320.0),
        ParamSpec::float("shift", "Shift", Unit::Ratio, 0.0, -1.0, 1.0, "Moves every colour up (negative) or down the slopes: snow lower, grass higher."),
        ParamSpec::float("rock_from", "Rock from", Unit::Degrees, 32.0, 0.0, 90.0, "The slope where the rock starts to show.").section(Section::Shape),
        ParamSpec::float("rock_to", "Rock at", Unit::Degrees, 48.0, 0.0, 90.0, "The slope where only rock shows.").section(Section::Shape),
        ParamSpec::float("cavity", "Cavity", Unit::Ratio, 0.8, 0.0, 2.0, "How much hollows darken and crests lighten.").section(Section::Shape),
        ParamSpec::float("cavity_size", "Cavity size", Unit::Blocks, 10.0, 1.0, 64.0, "The size of the hollows and crests measured.").section(Section::Shape),
        ParamSpec::float("detail", "Detail", Unit::Ratio, 0.6, 0.0, 2.0, "How much the finest hollows and crests, a block or two across, darken and lighten: every rill and rib.").section(Section::Shape),
        ParamSpec::float("flow_strength", "Flow", Unit::Ratio, 0.6, 0.0, 1.0, "How dark the water's paths are, from the Flow input.").section(Section::Shape),
        ParamSpec::float("wear_strength", "Wear", Unit::Ratio, 0.5, 0.0, 1.0, "How much worn ground shows rock, from the Wear input.").section(Section::Shape),
        ParamSpec::float("deposition_strength", "Deposition", Unit::Ratio, 0.7, 0.0, 1.0, "How much deposits take the sediment colour, from the Deposition input.").section(Section::Shape),
        ParamSpec::float("scree_strength", "Scree", Unit::Ratio, 0.7, 0.0, 1.0, "How much scree takes its paler colour, from the Scree input.").section(Section::Shape),
        ParamSpec::float("variation", "Variation", Unit::Ratio, 0.4, 0.0, 1.0, "How much the colours and the rock's edge vary from place to place.").section(Section::Detail),
        ParamSpec::float("variation_size", "Variation size", Unit::Blocks, 96.0, 8.0, 1024.0, "The size of the patches the colours vary in.").section(Section::Detail),
        ParamSpec::float("tones", "Tones", Unit::Ratio, 0.5, 0.0, 1.0, "How many tones the rock and the ground take: beds across the faces, a fine grain, warmer and cooler patches.").section(Section::Detail),
        ParamSpec::seed(),
        ParamSpec::gradient("ground", "Ground", &[(0.0, "#4a5a2c"), (0.3, "#66693a"), (0.55, "#7a7158"), (0.74, "#8b8780"), (0.82, "#dfe3e7"), (1.0, "#f4f6f8")], "The ground's colours over the height, when Palette is Custom.").section(Section::Advanced),
        ParamSpec::gradient("rock", "Rock", &[(0.0, "#5c5850"), (0.5, "#74716a"), (0.8, "#8a8883"), (1.0, "#b4b7bb")], "The rock's colours over the height, when Palette is Custom.").section(Section::Advanced),
        ParamSpec::color("sediment", "Sediment", "#8b8170", "The colour of deposits, when Palette is Custom.").section(Section::Advanced),
        ParamSpec::color("gully", "Gully", "#36332e", "The colour hollows and the water's paths darken toward, when Palette is Custom.").section(Section::Advanced),
    ],
    kernel: Kernel::Local { cpu: satmap_cpu, gpu: None, footprint: satmap_footprint },
    ..NodeSpec::BASE
};

/// Samples a side the cavity is measured over at `lod`.
fn cavity_radius(params: &Params, lod: u8) -> u32 {
    ((params.f("cavity_size") as f64 / Space::spacing(lod)).round() as u32).clamp(1, 12)
}

fn satmap_footprint(params: &Params, lod: u8, input: usize) -> Footprint {
    // The erosion's masks come from a coarser simulation: read a little
    // around, to smooth its steps.
    // Blocks are chosen a sample around too, to drop lone ones.
    let halo = if input == 0 { cavity_radius(params, lod).max(3) } else { MASK_RADIUS as u32 + 2 };
    Footprint { lod, halo, map: None }
}

/// Samples around a mask's sample it is averaged over.
const MASK_RADIUS: i32 = 1;

/// Entries of a gradient's table.
const LUT: usize = 256;

/// A gradient as a table of linear colours.
fn table(stops: &[(f64, [f32; 3])]) -> Vec<[f32; 3]> {
    (0..LUT).map(|k| eval_gradient(stops, k as f64 / (LUT - 1) as f64)).collect()
}

fn stops(s: &[(f64, &str)]) -> Vec<(f64, [f32; 3])> {
    s.iter().map(|(at, c)| (*at, parse_color(c).unwrap_or([0.5; 3]))).collect()
}

/// The palette's tables and colours, linear.
pub(crate) struct Lut {
    ground: Vec<[f32; 3]>,
    rock: Vec<[f32; 3]>,
    sediment: [f32; 3],
    gully: [f32; 3],
}

impl Lut {
    fn of(p: &Params) -> Self {
        match PALETTES.iter().find(|pal| pal.name == p.choice("palette")) {
            Some(pal) => Self::from_palette(pal),
            None => {
                let grad = |name: &str| match p.spec().param(name).map(|(i, _)| &p.values()[i]) {
                    Some(Value::Gradient(g)) => g.clone(),
                    _ => vec![(0.0, [0.5; 3]), (1.0, [0.5; 3])],
                };
                Self { ground: table(&grad("ground")), rock: table(&grad("rock")), sediment: p.color("sediment"), gully: p.color("gully") }
            }
        }
    }

    pub(crate) fn from_palette(pal: &Palette) -> Self {
        let lin = |c: &str| crate::params::linear(parse_color(c).unwrap_or([0.5; 3]));
        Self { ground: table(&stops(pal.ground)), rock: table(&stops(pal.rock)), sediment: lin(pal.sediment), gully: lin(pal.gully) }
    }

    #[inline]
    fn at(t: &[[f32; 3]], v: f32) -> [f32; 3] {
        let f = v.clamp(0.0, 1.0) * (LUT - 1) as f32;
        let i = (f as usize).min(LUT - 2);
        let w = f - i as f32;
        let (a, b) = (t[i], t[i + 1]);
        [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w, a[2] + (b[2] - a[2]) * w]
    }
}

#[inline]
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Summed areas of `g`'s first plane: `(w + 1) × (h + 1)` sums.
fn summed(g: &Grid) -> Vec<f64> {
    let (w, h) = (g.rect.w as usize, g.rect.h as usize);
    let mut s = vec![0.0f64; (w + 1) * (h + 1)];
    let d = g.plane(0);
    for j in 0..h {
        let mut row = 0.0f64;
        for i in 0..w {
            row += d[j * w + i] as f64;
            s[(j + 1) * (w + 1) + i + 1] = s[j * (w + 1) + i + 1] + row;
        }
    }
    s
}

/// A grid's box means of radius `r` around absolute samples.
struct Boxed<'a> {
    g: &'a Grid,
    sums: Vec<f64>,
}

impl<'a> Boxed<'a> {
    fn new(g: &'a Grid) -> Self {
        Self { g, sums: summed(g) }
    }

    #[inline]
    fn mean(&self, x: i32, z: i32, r: i32) -> f32 {
        let rect = self.g.rect;
        let (w, h) = (rect.w as i32, rect.h as i32);
        let (i0, j0) = ((x - r - rect.x).clamp(0, w) as usize, (z - r - rect.z).clamp(0, h) as usize);
        let (i1, j1) = ((x + r + 1 - rect.x).clamp(0, w) as usize, (z + r + 1 - rect.z).clamp(0, h) as usize);
        let gw = w as usize + 1;
        let count = ((i1 - i0) * (j1 - j0)).max(1) as f64;
        let s = &self.sums;
        ((s[j1 * gw + i1] - s[j0 * gw + i1] - s[j1 * gw + i0] + s[j0 * gw + i0]) / count) as f32
    }
}

fn satmap_cpu(ctx: &Ctx, inputs: &[Option<&Grid>], out: &mut [Vec<f32>]) {
    let h = inputs[0].expect("the satmap has its relief");
    let p = ctx.params;
    let lut = Lut::of(p);
    let (lo, hi) = match (p.flag("auto"), ctx.stats.first().copied().flatten()) {
        (true, Some(s)) => (s.min, s.max),
        _ => (p.f("low"), p.f("high")),
    };
    let span = if (hi - lo).abs() < 1e-6 { 1e-6 } else { hi - lo };
    let shift = p.f("shift");
    let (rock_from, rock_to) = (p.f("rock_from"), p.f("rock_to").max(p.f("rock_from") + 0.5));
    let (cavity, flow_k, wear_k, dep_k) = (p.f("cavity"), p.f("flow_strength"), p.f("wear_strength"), p.f("deposition_strength"));
    let var = p.f("variation");
    let vsize = p.f("variation_size").max(1.0) as f64;
    // Large patches move the colours along the gradient and the rock's
    // edge; finer ones vary the brightness.
    let patches = Fbm::new(vsize, 3, 0.5, ctx.seed);
    let grain = Fbm::new(vsize * 0.15, 2, 0.5, ctx.seed ^ 0x5a7e_11a5);
    // The rock's beds and the finest grain, in blocks.
    let beds = Fbm::new(40.0, 2, 0.5, ctx.seed ^ 0x0bed_5eed);
    let fine = Fbm::new(3.0, 2, 0.5, ctx.seed ^ 0x00f1_4e55);
    let (detail, tones, scree_k) = (p.f("detail"), p.f("tones"), p.f("scree_strength"));
    let spacing = ctx.spacing() as f32;
    let fine_depth = spacing * 0.75;
    let r = cavity_radius(p, ctx.lod) as i32;
    let heights = Boxed::new(h);
    let masks: Vec<Option<Boxed>> = inputs[1..6].iter().map(|m| m.map(Boxed::new)).collect();
    let mask = |m: usize, x: i32, z: i32| masks[m].as_ref().map(|b| b.mean(x, z, MASK_RADIUS).clamp(0.0, 1.0));
    // Hollows reach their darkest a quarter of the cavity's size deep.
    let depth = (p.f("cavity_size") * 0.25).max(spacing * 0.5);
    let n = ctx.rect.area();
    let w = ctx.rect.w as usize;
    let (o_col, rest) = out.split_at_mut(1);
    let (o_rock, o_terrain) = rest.split_at_mut(1);
    let (col, rock_out) = (&mut o_col[0], &mut o_rock[0]);
    if let Some(t) = o_terrain.first_mut() {
        materials_cpu(ctx, inputs, lo, span, t);
    }
    for k in 0..n {
        let (x, z) = (ctx.rect.x + (k % w) as i32, ctx.rect.z + (k / w) as i32);
        let v = h.at(x, z);
        let (wx, wz) = ctx.world(x, z);
        let (pv, gv) = if var > 0.0 { (patches.at(wx, wz), grain.at(wx, wz)) } else { (0.0, 0.0) };
        let t = (v - lo) / span - shift + var * 0.06 * pv;
        let dx = (h.at(x + 1, z) - h.at(x - 1, z)) / (2.0 * spacing);
        let dz = (h.at(x, z + 1) - h.at(x, z - 1)) / (2.0 * spacing);
        let slope = (dx * dx + dz * dz).sqrt().atan().to_degrees();
        // The rock's edge frays: some grass holds on steep ledges, some
        // rock shows through gentle ground.
        let jitter = var * (9.0 * pv + 6.0 * gv);
        let mut rock = smoothstep(rock_from, rock_to, slope + jitter);
        if let Some(wear) = mask(1, x, z) {
            rock = rock.max(wear * wear_k);
        }
        if let Some(cl) = mask(4, x, z) {
            rock = rock.max(cl);
        }
        let mut stone = Lut::at(&lut.rock, t);
        let fv = if tones > 0.0 { fine.at(wx, wz) } else { 0.0 };
        if tones > 0.0 {
            // Beds across the faces, wavering; a fine grain on them.
            let b = ((v + 6.0 * beds.at(wx, wz)) * (std::f32::consts::TAU / 7.0)).sin();
            let lit = 1.0 + tones * (0.14 * b + 0.12 * fv);
            stone = stone.map(|q| q * lit);
        }
        let mut ground = Lut::at(&lut.ground, t);
        if tones > 0.0 {
            let lit = 1.0 + tones * 0.07 * fv;
            ground = ground.map(|q| q * lit);
        }
        let mut c = mix(ground, stone, rock);
        if let Some(sc) = mask(3, x, z) {
            let broken = mix(stone, lut.sediment, 0.45).map(|q| q * 1.08);
            c = mix(c, broken, (sc * scree_k).min(1.0));
        }
        if let Some(dep) = mask(2, x, z) {
            c = mix(c, lut.sediment, (dep * dep_k * (1.0 - 0.6 * rock)).min(1.0));
        }
        if cavity > 0.0 {
            // Height over the mean around: crests above, hollows below.
            let d = (v - heights.mean(x, z, r)) / depth;
            let d = d.clamp(-1.0, 1.0);
            if d < 0.0 {
                c = mix(c, lut.gully, (-d * 0.55 * cavity).min(1.0));
            } else {
                let lift = 1.0 + 0.25 * cavity * d;
                c = c.map(|q| q * lift);
            }
        }
        if detail > 0.0 {
            // The finest hollows and ribs: every rill and crest.
            let d = ((v - heights.mean(x, z, 1)) / fine_depth).clamp(-1.0, 1.0);
            if d < 0.0 {
                c = mix(c, lut.gully, (-d * 0.4 * detail).min(1.0));
            } else {
                let lift = 1.0 + 0.2 * detail * d;
                c = c.map(|q| q * lift);
            }
        }
        if let Some(f) = mask(0, x, z) {
            // Gullies on slopes; on the flats, rivers only faintly.
            let on_slope = 0.3 + 0.7 * smoothstep(4.0, 20.0, slope);
            c = mix(c, lut.gully, (f * flow_k * on_slope).min(1.0));
        }
        let shade = 1.0 + var * 0.12 * gv;
        // Warmer and cooler patches.
        let warm = tones * 0.06 * pv;
        let tint = [shade * (1.0 + warm), shade, shade * (1.0 - warm)];
        for q in 0..3 {
            col[q * n + k] = (c[q] * tint[q]).max(0.0);
        }
        rock_out[k] = rock;
    }
}

/// A palette's blocks as terrain ids: the world's terrain of each block,
/// or its pending id ([`materials::PENDING`]) for Apply to make.
struct Ids {
    names: Vec<&'static str>,
    ids: Vec<f32>,
}

impl Ids {
    fn new(ctx: &Ctx, b: &Blocks) -> Self {
        let mut names: Vec<&'static str> = Vec::new();
        for n in b.ground.iter().map(|g| g.1).chain(b.rock.iter().map(|r| r.1)).chain(b.strata.iter().copied()).chain([b.scree, b.sediment, b.gully]) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
        let ids = names.iter().map(|n| ctx.env.block_terrain(n).or_else(|| materials::pending(n)).unwrap_or(0) as f32).collect();
        Self { names, ids }
    }

    fn of(&self, name: &str) -> u8 {
        self.names.iter().position(|n| *n == name).unwrap_or(0) as u8
    }
}

/// The block of a band list at `t`: the last whose start `t` passed.
fn band(list: &[(f32, &'static str)], t: f32) -> &'static str {
    list.iter().rev().find(|(at, _)| t >= *at).or(list.first()).map_or("minecraft:stone", |b| b.1)
}

/// Thin beds by height, as the game's badlands have them: one to five
/// blocks thick, each of the list's blocks in turn, never twice running.
/// Indices into `list`, from Y = -64 up.
fn beds(list: &[&str], seed: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(BEDS);
    let (mut k, mut last) = (0u32, usize::MAX);
    while out.len() < BEDS {
        let h = crate::noise::hash2(k, 0x5eed, seed);
        let thick = 1 + (h % 5) as usize;
        let mut pick = (h >> 8) as usize % list.len();
        if pick == last {
            pick = (pick + 1) % list.len();
        }
        last = pick;
        out.extend(std::iter::repeat_n(pick as u8, thick));
        k += 1;
    }
    out.truncate(BEDS);
    out
}

/// Heights the beds cover, from Y = -64.
const BEDS: usize = 640;

/// The palette's block for each place, by zone: scree, deposits and the
/// water's paths where their masks are strong, rock where the slope (of the
/// relief a little smoothed) or the masks say, the ground's by height
/// elsewhere. Thresholds waver with a noise a few blocks across, so that
/// zones meet along organic edges; a slight grain frays only the edges;
/// a block alike none of its four neighbours then takes its neighbours'.
fn materials_cpu(ctx: &Ctx, inputs: &[Option<&Grid>], lo: f32, span: f32, out: &mut [f32]) {
    let p = ctx.params;
    let Some(blocks) = blocks_of(p.choice("palette")) else {
        // Custom: no blocks of its own (the Map Output matches colours).
        out.fill(0.0);
        return;
    };
    let ids = Ids::new(ctx, blocks);
    let h = inputs[0].expect("the satmap has its relief");
    let heights = Boxed::new(h);
    let masks: Vec<Option<Boxed>> = inputs[1..6].iter().map(|m| m.map(Boxed::new)).collect();
    let mask = |m: usize, x: i32, z: i32| masks[m].as_ref().map(|b| b.mean(x, z, MASK_RADIUS).clamp(0.0, 1.0));
    let shift = p.f("shift");
    let (rock_from, rock_to) = (p.f("rock_from"), p.f("rock_to").max(p.f("rock_from") + 0.5));
    let (flow_k, wear_k, dep_k, scree_k) = (p.f("flow_strength"), p.f("wear_strength"), p.f("deposition_strength"), p.f("scree_strength"));
    let var = p.f("variation");
    let patches = Fbm::new(p.f("variation_size").max(1.0) as f64, 3, 0.5, ctx.seed);
    let grain = Fbm::new(p.f("variation_size").max(1.0) as f64 * 0.15, 2, 0.5, ctx.seed ^ 0x5a7e_11a5);
    let wave = Fbm::new(40.0, 2, 0.5, ctx.seed ^ 0x0bed_5eed);
    let edge = Fbm::new(7.0, 2, 0.5, ctx.seed ^ 0x00ed_6e5a);
    let strata: Vec<u8> = if blocks.strata.is_empty() { Vec::new() } else { beds(blocks.strata, ctx.seed).into_iter().map(|k| ids.of(blocks.strata[k as usize])).collect() };
    let spacing = ctx.spacing() as f32;
    let (scree, sediment, gully) = (ids.of(blocks.scree), ids.of(blocks.sediment), ids.of(blocks.gully));
    // Chosen a sample around the rect too, for the neighbours.
    let r = ctx.rect;
    let (w, d) = (r.w as usize + 2, r.h as usize + 2);
    let mut chosen = vec![0u8; w * d];
    for j in 0..d {
        for i in 0..w {
            let (x, z) = (r.x + i as i32 - 1, r.z + j as i32 - 1);
            let (wx, wz) = ctx.world(x, z);
            let v = h.at(x, z);
            // The edges of zones: a wavering of a few blocks, and a slight
            // grain that only tips places near an edge.
            let grain_k = (crate::noise::hash2(wx as i64 as u32, wz as i64 as u32, ctx.seed ^ 0x6ea1) & 0xffff) as f32 / 65535.0 - 0.5;
            let fray = 0.16 * edge.at(wx, wz) + 0.06 * grain_k;
            let (pv, gv) = if var > 0.0 { (patches.at(wx, wz), grain.at(wx, wz)) } else { (0.0, 0.0) };
            let mean = |dx: i32, dz: i32| heights.mean(x + dx, z + dz, 1);
            let dx = (mean(1, 0) - mean(-1, 0)) / (2.0 * spacing);
            let dz = (mean(0, 1) - mean(0, -1)) / (2.0 * spacing);
            let slope = (dx * dx + dz * dz).sqrt().atan().to_degrees();
            let mut rock = smoothstep(rock_from, rock_to, slope + var * (9.0 * pv + 6.0 * gv));
            if let Some(wear) = mask(1, x, z) {
                rock = rock.max(wear * wear_k);
            }
            if let Some(cl) = mask(4, x, z) {
                rock = rock.max(cl);
            }
            let t = (v - lo) / span - shift + var * 0.06 * pv + 0.02 * fray;
            let sc = mask(3, x, z).map_or(0.0, |m| m * scree_k);
            let dep = mask(2, x, z).map_or(0.0, |m| m * dep_k * (1.0 - 0.6 * rock));
            let on_slope = 0.3 + 0.7 * smoothstep(4.0, 20.0, slope);
            let fl = mask(0, x, z).map_or(0.0, |m| m * flow_k * on_slope);
            chosen[j * w + i] = if sc > 0.5 + fray {
                scree
            } else if dep > 0.45 + fray {
                sediment
            } else if fl > 0.55 + fray {
                gully
            } else if rock > 0.5 + fray {
                if strata.is_empty() {
                    ids.of(band(blocks.rock, t))
                } else {
                    // The beds waver a few blocks over the faces.
                    let y = v + 4.0 * wave.at(wx, wz) + 64.0;
                    strata[(y.floor().max(0.0) as usize).min(BEDS - 1)]
                }
            } else {
                ids.of(band(blocks.ground, t))
            };
        }
    }
    for j in 0..r.h as usize {
        for i in 0..r.w as usize {
            let at = |di: usize, dj: usize| chosen[(j + dj) * w + i + di];
            let c = at(1, 1);
            let four = [at(0, 1), at(2, 1), at(1, 0), at(1, 2)];
            let k = if four.contains(&c) {
                c
            } else {
                // Alone: the block most of its eight neighbours are.
                let around = [at(0, 0), at(1, 0), at(2, 0), at(0, 1), at(2, 1), at(0, 2), at(1, 2), at(2, 2)];
                *around.iter().max_by_key(|a| around.iter().filter(|b| b == a).count()).unwrap_or(&c)
            };
            out[j * r.w as usize + i] = ids.ids[k as usize];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::compile;
    use crate::engine::{Engine, never};
    use crate::model::Graph;
    use crate::space::Space;

    fn graph(palette: &str, extra: &str) -> Graph {
        let json = format!(
            r#"{{ "terrain": {{ "size": 2048, "seed": 7 }},
  "nodes": {{
    "m": {{ "type": "mountain.single" }},
    "e": {{ "type": "erosion.stream", "inputs": {{ "height": "m" }} }},
    "sat": {{ "type": "color.satmap", "inputs": {{ "height": "e", "flow": "e.flow", "wear": "e.wear", "deposition": "e.deposition" }}, "params": {{ "palette": "{palette}" {extra} }} }},
    "out": {{ "type": "output.map", "inputs": {{ "height": "e", "albedo": "sat" }} }}
  }} }}"#
        );
        Graph::from_json(&json).expect("the graph reads")
    }

    #[test]
    fn every_palette_is_listed_and_reads() {
        for pal in PALETTES {
            assert!(PALETTE_CHOICES.iter().any(|c| c.value == pal.name), "{}", pal.name);
            let l = Lut::from_palette(pal);
            assert!(l.ground.iter().chain(&l.rock).all(|c| c.iter().all(|v| (0.0..=1.0).contains(v))));
        }
    }

    #[test]
    fn olive_ground_is_green_and_its_rock_grey() {
        let lut = Lut::from_palette(PALETTES.iter().find(|p| p.name == "olive").unwrap());
        let (gr, rk) = (Lut::at(&lut.ground, 0.5), Lut::at(&lut.rock, 0.5));
        assert!(gr[1] > gr[2] + 0.01, "olive ground is green-yellow: {gr:?}");
        assert!((rk[0] - rk[2]).abs() < 0.05, "rock is grey: {rk:?}");
    }

    #[test]
    fn colours_follow_slope_and_gullies_on_an_eroded_mountain() {
        let engine = Engine::new(Default::default());
        let (c, diags) = compile(&graph("olive", ""), Space::new(2048), 512);
        assert!(diags.iter().all(|d| d.severity != crate::compile::Severity::Error), "{diags:?}");
        let lod = c.space.lod_for(512);
        let col = engine.whole(&c, c.output("albedo").unwrap(), lod, &never).unwrap();
        let sat = c.node("sat").unwrap();
        let rock = engine.whole(&c, (sat, 1), lod, &never).unwrap();
        let n = col.rect.area();
        let share = rock.data.iter().filter(|&&r| r > 0.5).count() as f32 / n as f32;
        assert!(share > 0.02 && share < 0.9, "some rock, not all: {share}");
        assert!(col.data.iter().all(|v| v.is_finite() && *v >= 0.0));
    }

    /// Colouring a 2048 × 2048 map at full detail, its relief and masks
    /// made first: `cargo test --release -p massif-terrain satmap_speed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn satmap_speed() {
        let engine = Engine::new(Default::default());
        let (c, _) = compile(&graph("ochre", ""), Space::new(2048), 512);
        let (e, sat) = (c.node("e").unwrap(), c.node("sat").unwrap());
        for p in 0..4 {
            engine.whole(&c, (e, p), 0, &never).unwrap();
        }
        let t0 = std::time::Instant::now();
        let col = engine.whole(&c, (sat, 0), 0, &never).unwrap();
        eprintln!("satmap 2048²: {:.0} ms ({} samples)", t0.elapsed().as_secs_f64() * 1000.0, col.rect.area());
    }
}
