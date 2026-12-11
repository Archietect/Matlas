#!/usr/bin/env python3
"""Write the Conquest Trees block set (JSON) from Conquest Reforged's own
list of blocks, `conquest_wp.csv` (written beside its WorldPainter files):

    python3 -I tools/conquest_trees.py <conquest_wp.csv> > crates/massif-app/assets/workshop/conquest_trees.json

Each wood's blocks are looked up in the list, so that a block the mod does
not have is never named: a wood with no mossy logs keeps its plain ones, the
game's woods keep the game's logs (the mod gives them its branches). The
properties of every block the set can lay are written out, so that the
generator never writes one a block does not have.
"""

import csv
import json
import sys

rows = {}
with open(sys.argv[1], newline="") as f:
    for line in csv.reader(f):
        if line and ":" in line[0]:
            props = [p.split(":")[0] for p in line[2].split(",") if p] if len(line) > 2 else []
            rows[line[0]] = props

def has(b):
    return b in rows

# The mod's woods, and the game's log each of the game's goes by.
GAME = {"oak": "oak", "birch": "birch", "acacia": "acacia", "dark_oak": "dark_oak", "cherry": "cherry", "mangrove": "mangrove", "dark_spruce": "spruce", "palm": "jungle"}
woods = sorted({b[len("conquest:"):-len("_log_small_branch")] for b in rows if b.startswith("conquest:") and b.endswith("_log_small_branch") and not b.startswith("conquest:mossy_") and not b.startswith("conquest:ivy_covered_")})

def wood_vars(w):
    c = lambda s: f"conquest:{s}"
    mc = GAME.get(w)
    log = c(f"{w}_log") if has(c(f"{w}_log")) else f"minecraft:{mc or w}_log"
    bark = c(f"{w}_log_bark") if has(c(f"{w}_log_bark")) else f"minecraft:{mc or w}_wood"
    pick = lambda mossy, plain: mossy if has(mossy) else plain
    v = {
        "log": log,
        "bark": bark,
        "mossy_log": pick(c(f"mossy_{w}_log"), log),
        "mossy_bark": pick(c(f"mossy_{w}_log_bark"), pick(c(f"mossy_{w}_log"), bark)),
        "stairs": pick(c(f"{w}_log_stairs"), ""),
        "slab": pick(c(f"{w}_log_slab"), ""),
        "pillar": c(f"{w}_log_pillar"),
        "stump": c(f"{w}_log_stump"),
    }
    for k in ["large_branch", "branch", "small_branch"]:
        v[k] = c(f"{w}_log_{k}")
        v[f"mossy_{k}"] = pick(c(f"mossy_{w}_log_{k}"), v[k])
    return v

leaves = {}
# The game's leaves by their short names, as a species of the game's has them.
for l in ["oak", "birch", "spruce", "dark_oak", "acacia", "jungle", "mangrove", "cherry", "azalea", "flowering_azalea"]:
    leaves[l] = {"leaves_block": f"minecraft:{l}_leaves"}

# A conifer's needle plates, on the rim of its pads (two of each, as the
# mod's toggle picks), and the tips on top of a pine's: OBJ models. A leaf
# branch's facing names the side it holds to, a pine needle edge's the way
# it reaches.
PLATES = {
    "conquest:pine_needles": ("conquest:pine_needles_edge", "conquest:pine_needles_top"),
    "conquest:dark_spruce_needles": ("conquest:spruce_leaf_branch", None),
    "conquest:light_spruce_needles": ("conquest:light_spruce_leaf_branch", None),
    "conquest:larch_needles": ("conquest:larch_leaf_branch", None),
    "conquest:yellow_autumnal_larch_needles": ("conquest:yellow_larch_leaf_branch", None),
    "conquest:orange_autumnal_larch_needles": ("conquest:orange_larch_leaf_branch", None),
    "conquest:dead_spruce_needles": ("conquest:dead_spruce_leaf_branch", None),
    "spruce": ("conquest:spruce_leaf_branch", None),
}
FACING_IN = sorted({plate for plate, _ in PLATES.values() if plate.endswith("_leaf_branch")})
for l, (plate, top) in PLATES.items():
    assert has(plate), plate
    v = leaves.setdefault(l, {})
    v["needle_plate"] = f"{plate}[toggle=1]"
    v["needle_plate_b"] = f"{plate}[toggle=2]"
    if top:
        assert has(top), top
        v["needle_top"] = f"{top}[layers=8,toggle=1]"
        v["needle_top_b"] = f"{top}[layers=8,toggle=2]"

THICK = ["5", "1", "4", "2", "3"]  # The pillars' and stumps' layers, 2 to 12 pixels wide.
SIDES = ["east", "north", "south", "up", "west"]
def r(block, shape="Plain", mossy=None):
    out = {"block": block, "shape": shape}
    if mossy:
        out["mossy"] = mossy
    return out
branch = lambda k: r("{" + k + "}", {"Connected": {"sides": SIDES}}, "{mossy_" + k + "}")
roles = {
    # (A pine's thick grey bark below its orange: the lower part of the
    # tree in the wood's lower log, where it has one.)
    "Trunk": dict(r("{log}", "Axis", "{mossy_log}"), mix={"block": "{lower_log}", "above": 0.0, "scale": 1.0, "below": 0.4}),
    "Bark": dict(r("{bark}", "Axis", "{mossy_bark}"), mix={"block": "{lower_bark}", "above": 0.0, "scale": 1.0, "below": 0.4}),
    "TrunkThin": r("{pillar}", {"Thickness": {"prop": "layer", "values": THICK}}),
    "Branch": branch("large_branch"),
    "BranchThin": branch("branch"),
    "Twig": branch("small_branch"),
    "Root": branch("large_branch"),
    "Stump": r("{stump}", {"Thickness": {"prop": "layer", "values": THICK}}),
    "Flare": r("{stairs}", "Stair"),
    "FlareSlab": r("{slab}"),
    "Leaves": r("{leaves_block}", "Leaves"),
    "Needles": dict(r("{needle_plate}", "Facing"), mix={"block": "{needle_plate_b}", "above": 0.5, "scale": 0.9}),
    "Top": dict(r("{needle_top}"), mix={"block": "{needle_top_b}", "above": 0.5, "scale": 0.9}),
    "Ground": r("minecraft:rooted_dirt"),
    "GroundLight": r("minecraft:coarse_dirt"),
    "Vine": r("minecraft:vine", "Vine"),
    "Moss": r("minecraft:moss_carpet"),
}
wood_table = {w: wood_vars(w) for w in woods}
# Scots pine: orange above, grey and furrowed below.
for w in ["orange_pine"]:
    if w in wood_table:
        wood_table[w]["lower_log"] = "conquest:pine_log"
        wood_table[w]["lower_bark"] = "conquest:pine_log_bark"
# The game's woods by the game's names too (a species of the game's set to
# Conquest Trees): spruce as the mod's dark spruce, jungle as its palm.
for game, mod in [("spruce", "dark_spruce"), ("jungle", "palm")]:
    wood_table[game] = wood_table[mod]
blocks = set()
for v in wood_table.values():
    blocks.update(b for b in v.values() if ":" in b)
for v in leaves.values():
    blocks.update(b.split("[")[0] for b in v.values())
CONQUEST_LEAVES = [b for b in rows if b.startswith("conquest:") and (b.endswith("_leaves") or b.endswith("_needles")) and "distance" in rows[b]]
blocks.update(CONQUEST_LEAVES)
props = {b: rows[b] for b in sorted(blocks) if b in rows}
missing = sorted(b for b in blocks if b.startswith("conquest:") and b not in rows)
assert not missing, missing

out = {
    "id": "conquest_trees",
    "name": "Conquest Trees",
    "experimental": True,
    "requires": ["conquest"],
    "fine": True,
    "vars": {"leaves_block": "conquest:{leaves}"},
    "woods": wood_table,
    "leaves": leaves,
    "roles": roles,
    "props": props,
    "facing_in": FACING_IN,
}
# Woods the mod does not name: its own blocks by the same names.
out["vars"].update({k: v.replace("conquest:ash_", "conquest:{wood}_").replace("conquest:mossy_ash_", "conquest:mossy_{wood}_") for k, v in wood_vars("ash").items()})
json.dump(out, sys.stdout, indent=1, sort_keys=True)
print()
print(f"{len(woods)} woods, {len(props)} blocks", file=sys.stderr)
