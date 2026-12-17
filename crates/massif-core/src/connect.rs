//! The states that join blocks to their neighbours, as the game sets them
//! when a block is placed: glass panes and iron bars, fences and walls
//! reach out to what stands beside them (`north=true`, `east=low`), a wall
//! has a post (`up=true`) where it turns or ends. A schematic written by a
//! script often has none of them, and a pane without them is a thin post.

use std::collections::HashMap;

/// What kind of joining block a state is, if one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Pane,
    Fence { nether: bool },
    Wall,
}

fn name_of(state: &str) -> &str {
    state.split('[').next().unwrap_or(state)
}

fn kind(state: &str) -> Option<Kind> {
    let n = name_of(state);
    if n.ends_with("glass_pane") || n == "minecraft:iron_bars" {
        Some(Kind::Pane)
    } else if n.ends_with("_fence") {
        Some(Kind::Fence { nether: n == "minecraft:nether_brick_fence" })
    } else if n.ends_with("_wall") && !n.ends_with("_sign") {
        Some(Kind::Wall)
    } else {
        None
    }
}

/// Whether `state` is a whole block with solid sides, which panes, fences
/// and walls join (stairs, slabs, plants and the like are not).
fn solid(state: &str) -> bool {
    const NOT: [&str; 36] = [
        "air", "water", "lava", "stairs", "slab", "trapdoor", "door", "fence", "_wall", "pane", "bars", "torch", "carpet", "sign", "button", "lever", "rail", "chain", "campfire", "flower_pot", "potted_", "sapling", "fern", "vine", "ladder", "banner", "_bed", "candle", "flower", "tulip", "orchid", "bush", "pressure_plate", "_head", "skull", "lily_pad",
    ];
    const PLANTS: [&str; 10] = ["short_grass", "tall_grass", "grass", "poppy", "dandelion", "cornflower", "azure_bluet", "oxeye_daisy", "allium", "lily_of_the_valley"];
    let n = name_of(state).trim_start_matches("minecraft:");
    let lantern = n == "lantern" || n == "soul_lantern";
    !lantern && n != "snow" && !PLANTS.contains(&n) && !NOT.iter().any(|w| n.contains(w))
}

/// The property `key` of `state`, if it has one.
fn prop<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    let inner = state.split_once('[')?.1.trim_end_matches(']');
    inner.split(',').find_map(|kv| kv.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
}

/// Whether a block of `kind` joins `other`, its neighbour.
fn joins(kind: Kind, other: &str) -> bool {
    let o = self::kind(other);
    let gate = name_of(other).ends_with("_fence_gate");
    match kind {
        Kind::Pane => matches!(o, Some(Kind::Pane) | Some(Kind::Wall)) || solid(other),
        Kind::Fence { nether } => matches!(o, Some(Kind::Fence { nether: n }) if n == nether) || gate || solid(other),
        Kind::Wall => matches!(o, Some(Kind::Wall) | Some(Kind::Pane)) || gate || solid(other),
    }
}

/// Whether `state` is a joining block without its joining states.
pub fn lacks_joins(state: &str) -> bool {
    kind(state).is_some() && prop(state, "north").is_none()
}

/// The joining blocks of `blocks` that have none of their joining states,
/// given them from their neighbours. Those that have them already are left
/// as they are: a builder may have set them on purpose.
pub fn connect(blocks: &mut HashMap<[i32; 3], String>) {
    let mut changes = Vec::new();
    for (p, state) in blocks.iter() {
        let Some(k) = kind(state) else { continue };
        if prop(state, "north").is_some() {
            continue;
        }
        let at = |dx: i32, dy: i32, dz: i32| blocks.get(&[p[0] + dx, p[1] + dy, p[2] + dz]).map(String::as_str);
        let side = |dx: i32, dz: i32| at(dx, 0, dz).is_some_and(|o| joins(k, o));
        let (n, e, s, w) = (side(0, -1), side(1, 0), side(0, 1), side(-1, 0));
        let wet = prop(state, "waterlogged").unwrap_or("false");
        let name = name_of(state);
        let new = match k {
            Kind::Wall => {
                let above = at(0, 1, 0);
                let tall = above.is_some_and(solid);
                let v = |j: bool| if !j { "none" } else if tall { "tall" } else { "low" };
                // A post where it ends, turns or carries a wall above.
                let straight = (n && s && !e && !w) || (e && w && !n && !s);
                let up = !straight || above.is_some_and(|a| kind(a) == Some(Kind::Wall));
                format!("{name}[east={},north={},south={},up={up},waterlogged={wet},west={}]", v(e), v(n), v(s), v(w))
            }
            _ => format!("{name}[east={e},north={n},south={s},waterlogged={wet},west={w}]"),
        };
        changes.push((*p, new));
    }
    for (p, s) in changes {
        blocks.insert(p, s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_walls_and_fences_join_their_neighbours() {
        let mut b: HashMap<[i32; 3], String> = HashMap::new();
        // A window row of three panes between two stone walls, along x.
        b.insert([0, 0, 0], "minecraft:stone_bricks".into());
        for x in 1..=3 {
            b.insert([x, 0, 0], "minecraft:glass_pane".into());
        }
        b.insert([4, 0, 0], "minecraft:stone_bricks".into());
        // A wall line along z, and a fence turning a corner.
        for z in 2..=4 {
            b.insert([0, 0, z], "minecraft:cobblestone_wall".into());
        }
        b.insert([6, 0, 0], "minecraft:spruce_fence".into());
        b.insert([7, 0, 0], "minecraft:spruce_fence".into());
        b.insert([6, 0, 1], "minecraft:spruce_fence".into());
        // One set by hand stays.
        b.insert([9, 0, 0], "minecraft:glass_pane[east=false,north=true,south=true,waterlogged=false,west=false]".into());
        connect(&mut b);
        assert_eq!(b[&[2, 0, 0]], "minecraft:glass_pane[east=true,north=false,south=false,waterlogged=false,west=true]");
        assert_eq!(b[&[1, 0, 0]], "minecraft:glass_pane[east=true,north=false,south=false,waterlogged=false,west=true]");
        assert_eq!(b[&[0, 0, 3]], "minecraft:cobblestone_wall[east=none,north=low,south=low,up=false,waterlogged=false,west=none]");
        assert!(b[&[0, 0, 4]].contains("north=low") && b[&[0, 0, 4]].contains("up=true"), "{}", b[&[0, 0, 4]]);
        assert_eq!(b[&[6, 0, 0]], "minecraft:spruce_fence[east=true,north=false,south=true,waterlogged=false,west=false]");
        assert!(b[&[9, 0, 0]].contains("north=true"));
    }
}
