//! The shapes of the blocks that are not whole cubes, as the 3D views draw
//! them: stairs (facing, half, shape), slabs, fences and their gates,
//! walls, panes and bars, doors, trapdoors, carpets, paths, beds, chests,
//! torches, lanterns, ladders, signs, pots and small plants, as boxes in
//! sixteenths of a block, read from the block's state as the game's models
//! lay them.

/// A box in a block, in sixteenths: `[x0, y0, z0, x1, y1, z1]`.
pub type Box16 = [u8; 6];

/// How a block is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// A whole cube.
    Full,
    /// These boxes (none: nothing drawn, as a button).
    Boxes(Vec<Box16>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    North,
    South,
    East,
    West,
}

impl Side {
    fn of(s: &str) -> Option<Side> {
        match s {
            "north" => Some(Side::North),
            "south" => Some(Side::South),
            "east" => Some(Side::East),
            "west" => Some(Side::West),
            _ => None,
        }
    }

    fn opposite(self) -> Side {
        match self {
            Side::North => Side::South,
            Side::South => Side::North,
            Side::East => Side::West,
            Side::West => Side::East,
        }
    }

    /// On the left of one facing this way (seen from above, turning
    /// counter-clockwise).
    fn left(self) -> Side {
        match self {
            Side::North => Side::West,
            Side::West => Side::South,
            Side::South => Side::East,
            Side::East => Side::North,
        }
    }

    fn right(self) -> Side {
        self.left().opposite()
    }

    /// The span along x and along z of the part of a block `depth`
    /// sixteenths deep against this side.
    fn against(self, depth: u8) -> ([u8; 2], [u8; 2]) {
        match self {
            Side::North => ([0, 16], [0, depth]),
            Side::South => ([0, 16], [16 - depth, 16]),
            Side::West => ([0, depth], [0, 16]),
            Side::East => ([16 - depth, 16], [0, 16]),
        }
    }
}

fn bx(x: [u8; 2], y: [u8; 2], z: [u8; 2]) -> Box16 {
    [x[0], y[0], z[0], x[1], y[1], z[1]]
}

/// A plate `depth` sixteenths thick against side `s`, from `y0` to `y1`.
fn plate(s: Side, depth: u8, y: [u8; 2]) -> Box16 {
    let (x, z) = s.against(depth);
    bx(x, y, z)
}

/// The quarter of a block where the halves against `a` and `b` meet.
fn quarter(a: Side, b: Side, y: [u8; 2]) -> Box16 {
    let (ax, az) = a.against(8);
    let (bxx, bz) = b.against(8);
    let x = [ax[0].max(bxx[0]), ax[1].min(bxx[1])];
    let z = [az[0].max(bz[0]), az[1].min(bz[1])];
    bx(x, y, z)
}

/// The shape of a block by its state, `minecraft:oak_stairs[facing=east,…]`.
pub fn shape_of(state: &str) -> Shape {
    let (id, props) = match state.split_once('[') {
        Some((id, rest)) => (id, rest.trim_end_matches(']')),
        None => (state, ""),
    };
    let name = id.rsplit(':').next().unwrap_or(id);
    let prop = |key: &str| props.split(',').find_map(|p| p.trim().split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v));
    let facing = prop("facing").and_then(Side::of).unwrap_or(Side::North);
    let on = |key: &str| prop(key).is_some_and(|v| v != "false" && v != "none");
    let sides = [Side::North, Side::South, Side::East, Side::West];
    let side_key = |s: Side| match s {
        Side::North => "north",
        Side::South => "south",
        Side::East => "east",
        Side::West => "west",
    };
    let boxes = |b: Vec<Box16>| Shape::Boxes(b);
    if name.ends_with("_stairs") {
        let top = prop("half") == Some("top");
        let (base, step) = if top { ([8, 16], [0, 8]) } else { ([0, 8], [8, 16]) };
        let mut b = vec![bx([0, 16], base, [0, 16])];
        let (x, z) = facing.against(8);
        match prop("shape").unwrap_or("straight") {
            "outer_left" => b.push(quarter(facing, facing.left(), step)),
            "outer_right" => b.push(quarter(facing, facing.right(), step)),
            "inner_left" => {
                b.push(bx(x, step, z));
                b.push(quarter(facing.opposite(), facing.left(), step));
            }
            "inner_right" => {
                b.push(bx(x, step, z));
                b.push(quarter(facing.opposite(), facing.right(), step));
            }
            _ => b.push(bx(x, step, z)),
        }
        return boxes(b);
    }
    if name.ends_with("_slab") {
        return match prop("type") {
            Some("top") => boxes(vec![bx([0, 16], [8, 16], [0, 16])]),
            Some("double") => Shape::Full,
            _ => boxes(vec![bx([0, 16], [0, 8], [0, 16])]),
        };
    }
    if name.ends_with("_fence_gate") {
        let lift = if on("in_wall") { 3 } else { 0 };
        let y = |a: u8, b: u8| [a - lift, b - lift];
        let along_x = matches!(facing, Side::North | Side::South);
        let place = |a: [u8; 2]| if along_x { (a, [7, 9]) } else { ([7, 9], a) };
        let mut b = Vec::new();
        for post in [[0, 2], [14, 16]] {
            let (x, z) = place(post);
            b.push(bx(x, y(5, 16), z));
        }
        if !on("open") {
            for bar in [y(6, 9), y(12, 15)] {
                let (x, z) = place([2, 14]);
                b.push(bx(x, bar, z));
            }
        }
        return boxes(b);
    }
    if name.ends_with("_fence") {
        let mut b = vec![bx([6, 10], [0, 16], [6, 10])];
        for s in sides.into_iter().filter(|&s| on(side_key(s))) {
            for y in [[6, 9], [12, 15]] {
                b.push(arm(s, [7, 9], y, 6));
            }
        }
        return boxes(b);
    }
    if name.ends_with("_wall") && !name.contains("wall_") {
        let mut b = Vec::new();
        if on("up") || sides.iter().all(|&s| !on(side_key(s))) {
            b.push(bx([4, 12], [0, 16], [4, 12]));
        }
        for s in sides {
            match prop(side_key(s)) {
                Some("low") => b.push(arm(s, [5, 11], [0, 14], 4)),
                Some("tall") => b.push(arm(s, [5, 11], [0, 16], 4)),
                _ => {}
            }
        }
        return boxes(b);
    }
    if name.ends_with("_pane") || name == "iron_bars" {
        let mut b = vec![bx([7, 9], [0, 16], [7, 9])];
        for s in sides.into_iter().filter(|&s| on(side_key(s))) {
            b.push(arm(s, [7, 9], [0, 16], 7));
        }
        return boxes(b);
    }
    if name.ends_with("_door") {
        let s = if on("open") {
            if prop("hinge") == Some("right") { facing.right() } else { facing.left() }
        } else {
            facing.opposite()
        };
        return boxes(vec![plate(s, 3, [0, 16])]);
    }
    if name.ends_with("_trapdoor") {
        return boxes(vec![if on("open") {
            plate(facing.opposite(), 3, [0, 16])
        } else if prop("half") == Some("top") {
            bx([0, 16], [13, 16], [0, 16])
        } else {
            bx([0, 16], [0, 3], [0, 16])
        }]);
    }
    if name.ends_with("_carpet") || name.ends_with("rail") {
        return boxes(vec![bx([0, 16], [0, 1], [0, 16])]);
    }
    if name.ends_with("_pressure_plate") {
        return boxes(vec![bx([1, 15], [0, 1], [1, 15])]);
    }
    if name == "snow" {
        let layers = prop("layers").and_then(|v| v.parse::<u8>().ok()).unwrap_or(1).clamp(1, 8);
        return if layers == 8 { Shape::Full } else { boxes(vec![bx([0, 16], [0, layers * 2], [0, 16])]) };
    }
    if name == "dirt_path" || name == "farmland" {
        return boxes(vec![bx([0, 16], [0, 15], [0, 16])]);
    }
    if name.ends_with("_bed") {
        return boxes(vec![bx([0, 16], [0, 9], [0, 16])]);
    }
    if name.ends_with("chest") {
        return boxes(vec![bx([1, 15], [0, 14], [1, 15])]);
    }
    if name.ends_with("wall_torch") {
        let (x, z) = facing.opposite().against(3);
        let mid = |a: [u8; 2]| if a == [0, 16] { [7, 9] } else { a };
        return boxes(vec![bx(mid(x), [3, 13], mid(z))]);
    }
    if name.ends_with("torch") || name == "end_rod" || name == "lightning_rod" {
        return boxes(vec![bx([7, 9], [0, 10], [7, 9])]);
    }
    if name.ends_with("lantern") {
        return boxes(vec![if on("hanging") { bx([5, 11], [1, 10], [5, 11]) } else { bx([5, 11], [0, 9], [5, 11]) }]);
    }
    if name == "ladder" || name == "vine" {
        return boxes(vec![plate(facing.opposite(), 1, [0, 16])]);
    }
    if name.ends_with("_wall_sign") || name.ends_with("_wall_hanging_sign") {
        let (x, z) = facing.opposite().against(2);
        return boxes(vec![bx(x, [4, 12], z)]);
    }
    if name.ends_with("_sign") {
        return boxes(vec![bx([7, 9], [0, 9], [7, 9]), bx([0, 16], [9, 16], [7, 9])]);
    }
    if name == "flower_pot" || name.starts_with("potted_") {
        return boxes(vec![bx([5, 11], [0, 6], [5, 11])]);
    }
    if name.ends_with("_button") || name == "lever" || name == "tripwire" || name == "redstone_wire" || name.ends_with("_banner") || name.ends_with("_head") || name.ends_with("_skull") {
        return boxes(Vec::new());
    }
    if small_plant(name) {
        return boxes(vec![bx([4, 12], [0, 12], [4, 12])]);
    }
    Shape::Full
}

/// An arm from the middle of a block to side `s`, `w` wide across, from
/// `y0` to `y1`, starting `from` sixteenths off the side it leaves.
fn arm(s: Side, w: [u8; 2], y: [u8; 2], from: u8) -> Box16 {
    match s {
        Side::North => bx(w, y, [0, 16 - from]),
        Side::South => bx(w, y, [from, 16]),
        Side::West => bx([0, 16 - from], y, w),
        Side::East => bx([from, 16], y, w),
    }
}

/// Whether a block is a plant the game draws as two crossed faces (grass,
/// ferns, flowers, saplings, crops, bushes), one block high or two.
pub fn is_cross(id: &str) -> bool {
    let name = id.split('[').next().unwrap_or(id);
    let name = name.rsplit(':').next().unwrap_or(name);
    small_plant(name) || is_double_plant(name) || matches!(name, "seagrass" | "pink_petals_" | "bush" | "firefly_bush" | "short_dry_grass" | "tall_dry_grass" | "cactus_flower" | "open_eyeblossom" | "closed_eyeblossom" | "pitcher_plant" | "nether_sprouts" | "crimson_roots" | "warped_roots")
}

/// [`is_cross`], or a block of the game's (or a mod's) whose model is the
/// game's cross, as `cat` reads them.
pub fn crossed(state: &str, cat: Option<&massif_assets::Catalogue>) -> bool {
    is_cross(state) || cat.and_then(|c| c.block(state)).is_some_and(|b| b.cross)
}

/// The plants two blocks high.
pub fn is_double_plant(name: &str) -> bool {
    let name = name.split('[').next().unwrap_or(name);
    let name = name.rsplit(':').next().unwrap_or(name);
    matches!(name, "tall_grass" | "large_fern" | "sunflower" | "lilac" | "rose_bush" | "peony" | "tall_seagrass" | "pitcher_plant")
}

/// The plants drawn as crosses in the game: a small box here.
fn small_plant(name: &str) -> bool {
    name.ends_with("_sapling")
        || name.ends_with("_tulip")
        || name.ends_with("_mushroom")
        || matches!(
            name,
            "dandelion" | "poppy" | "blue_orchid" | "allium" | "azure_bluet" | "oxeye_daisy" | "cornflower" | "lily_of_the_valley" | "torchflower" | "wither_rose" | "short_grass" | "grass" | "fern" | "dead_bush" | "wheat" | "carrots" | "potatoes" | "beetroots" | "sweet_berry_bush" | "sugar_cane" | "bamboo"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxes(state: &str) -> Vec<Box16> {
        match shape_of(state) {
            Shape::Boxes(b) => b,
            Shape::Full => panic!("{state} drawn whole"),
        }
    }

    #[test]
    fn stairs_rise_toward_their_facing() {
        // Facing east: the step over the east half, as the game's model.
        assert_eq!(boxes("minecraft:oak_stairs[facing=east,half=bottom,shape=straight,waterlogged=false]"), vec![[0, 0, 0, 16, 8, 16], [8, 8, 0, 16, 16, 16]]);
        // Upside down: the slab on top, the step under it.
        assert_eq!(boxes("minecraft:oak_stairs[facing=north,half=top,shape=straight]"), vec![[0, 8, 0, 16, 16, 16], [0, 0, 0, 16, 8, 8]]);
        // An outer corner: a quarter, on the left of the facing (north of east).
        assert_eq!(boxes("minecraft:oak_stairs[facing=east,half=bottom,shape=outer_left]")[1], [8, 8, 0, 16, 16, 8]);
        // An inner corner: the half and a quarter on the right (south).
        assert_eq!(boxes("minecraft:oak_stairs[facing=east,half=bottom,shape=inner_right]")[1..], [[8, 8, 0, 16, 16, 16], [0, 8, 8, 8, 16, 16]]);
    }

    #[test]
    fn slabs_fences_and_whole_blocks() {
        assert_eq!(boxes("minecraft:spruce_slab[type=top]"), vec![[0, 8, 0, 16, 16, 16]]);
        assert_eq!(shape_of("minecraft:spruce_slab[type=double]"), Shape::Full);
        assert_eq!(boxes("minecraft:oak_fence[east=true,north=false,south=false,west=false]").len(), 3);
        assert_eq!(boxes("minecraft:glass_pane[east=false,north=false,south=false,west=false]"), vec![[7, 0, 7, 9, 16, 9]]);
        assert_eq!(boxes("minecraft:oak_door[facing=east,half=lower,hinge=left,open=false]"), vec![[0, 0, 0, 3, 16, 16]]);
        assert_eq!(boxes("minecraft:dirt_path"), vec![[0, 0, 0, 16, 15, 16]]);
        assert_eq!(shape_of("minecraft:oak_planks"), Shape::Full);
        assert_eq!(shape_of("minecraft:stripped_oak_log[axis=y]"), Shape::Full);
        assert_eq!(boxes("minecraft:wall_torch[facing=south]"), vec![[7, 3, 0, 9, 13, 3]]);
        assert_eq!(boxes("minecraft:cobblestone_wall[east=low,north=none,south=none,up=true,west=low]").len(), 3);
    }
}
