"""Writes Massif's curated example graphs (the Terrain Generator's Quick starts).

python3 tools/make_examples.py crates/massif-terrain/examples/graphs (then render the pictures: see crates/massif-app/assets/examples)
Each graph: frames per step with a description, a note on the key nodes,
outputs wired (Height, Water, Albedo, Biome, Temperature, Humidity).
"""
import json, os, sys

SMOOTH = [[0, 0], [0.25, 0.1], [0.75, 0.9], [1, 1]]


class G:
    def __init__(self, size, seed, label, description):
        self.g = {"format": "massif.terrain-graph", "version": 3, "terrain": {"seed": seed}, "nodes": {}, "frames": {}}
        if size:
            self.g["terrain"]["size"] = size
        self.label, self.description = label, description
        self.frame_id = None

    def frame(self, fid, title, color, description):
        self.g["frames"][fid] = {"title": title, "color": color, "description": description, "members": []}
        self.frame_id = fid

    def n(self, nid, kind, inputs=None, params=None, note=None, name=None):
        node = {"type": kind}
        if inputs: node["inputs"] = inputs
        if params: node["params"] = params
        if note: node["note"] = note
        if name: node["name"] = name
        self.g["nodes"][nid] = node
        self.g["frames"][self.frame_id]["members"].append(nid)
        return nid

    def climate(self, height, warm, cold, toward=90, lapse=6, inland=1500, water=None, peaks=170):
        self.frame("f_climate", "Climate and biomes", "#a35d9b", "Temperature falls toward the cold side and with height; humidity comes from the sea; the game's biomes follow both.")
        self.n("temperature", "climate.temperature", {"height": height}, {"toward": toward, "warm": warm, "cold": cold, "lapse": lapse, "variation": 2})
        self.n("humidity", "climate.humidity", {"height": height}, {"inland": inland, "variation": 0.12, "irregularity": 0.6})
        ins = {"temperature": "temperature", "humidity": "humidity", "height": height}
        if water:
            ins["water"] = water
        self.n("biomes", "climate.biomes", ins, {"peaks": peaks, "wiggle": 0.5, "wiggle_scale": 220})

    def layout(self):
        n = self.g["nodes"]

        def deps(k):
            return [v.split(".")[0] for v in n[k].get("inputs", {}).values()]

        memo = {}

        def depth(k):
            if k not in memo:
                memo[k] = 1 + max([depth(d) for d in deps(k) if d in n] or [-1])
            return memo[k]

        ui, y0 = {}, 0
        for f in self.g["frames"].values():
            cols = {}
            for m in f["members"]:
                cols.setdefault(depth(m), []).append(m)
            rows = max(len(v) for v in cols.values())
            for d, ms in cols.items():
                for i, m in enumerate(ms):
                    ui[m] = {"pos": [d * 250.0, y0 + 60 + i * 150.0]}
            y0 += rows * 150 + 160
        self.g["ui"] = ui

    def write(self, path):
        self.layout()
        json.dump(self.g, open(path, "w"), indent=1)


def output(g, inputs):
    g.frame("f_out", "Map Output", "#4b5563", "What the map takes: the ground, the water, the colours its blocks are chosen from, and the climate and biomes.")
    g.n("out", "output.map", inputs)


EXAMPLES = []


def example(fn):
    EXAMPLES.append(fn)
    return fn


@example
def alpine_massif():
    g = G(2048, 7, "Alpine massif", "A range worn by its rivers, its high valleys scoured by ice, gullies and scree on every face, snow above 210.")
    g.frame("f_shape", "1 · Shape", "#8d96a3", "A chain along a drawn crest, with spurs down its flanks: the raw relief, smooth and young.")
    g.n("range", "mountain.range", params={"spine": [{"x": 0.08, "z": 0.62}, {"x": 0.32, "z": 0.42}, {"x": 0.55, "z": 0.5}, {"x": 0.78, "z": 0.36}, {"x": 0.95, "z": 0.44}], "height": 270, "base": 66, "width": 1700, "peak_spacing": 360, "spurs": 0.7, "sharpness": 0.6, "roughness": 0.45, "warp": 0.4}, note="Draw the crest on the viewer: the chain follows it.")
    g.frame("f_erode", "2 · Rivers, then ice", "#5b6f7c", "Erosion cuts branching valleys and leaves sharp ridges; Glacial valleys turns the large valleys into U-shaped troughs.")
    g.n("erode", "erosion.stream@3", {"height": "range"}, {"duration": 2.2, "downcutting": 0.4, "scale": 40, "removal": 0.25}, note="The erosion that makes mountains look like mountains: longer Duration, deeper valleys.")
    g.n("glacial", "ice.valleys", {"height": "erode.height"}, {"depth": 26, "width": 150, "smallest": 350, "shape": 0.55, "ela": 120})
    g.frame("f_detail", "3 · Gullies and scree", "#6b7280", "Micro erosion carves the fine gullies on every slope; Rock slide sheds the steep faces into scree at their feet.")
    g.n("micro", "erosion.micro", {"height": "glacial.height"}, {"strength": 1.1, "scale": 12})
    g.n("slide", "erosion.rockslide", {"height": "micro.height"}, {"amount": 6, "angle": 42})
    g.n("rivers", "water.rivers", {"height": "slide.height"}, {"threshold": 0.78, "width": 9, "depth": 2, "lakes": 0.5}, note="Water in the largest valley floors, lakes behind the moraines.")
    g.frame("f_colour", "4 · Colours", "#b08d57", "SatMap colours the ground as satellite pictures of the Alps: meadows low, rock on the steep faces, snow high, every gully and fan taken from the erosion's masks.")
    g.n("snow", "mask.snow", {"height": "rivers.height"}, {"line": 195, "softness": 22, "max_slope": 40, "north_bias": 25, "drift": 0.6, "breakup": 0.4})
    g.n("satmap", "color.satmap", {"height": "rivers.height", "flow": "erode.flow", "wear": "erode.wear", "deposition": "erode.deposition", "scree": "slide.scree", "cliffs": "slide.rock"}, {"palette": "alpine", "auto": False, "low": 66, "high": 265})
    g.climate("rivers.height", 22, 6, water="rivers.water", peaks=165)
    output(g, {"height": "rivers.height", "water": "rivers.water", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity", "mask.snow": "snow", "mask.flow": "erode.flow"})
    return "alpine-massif", g


@example
def canyon_country():
    g = G(2048, 5, "Canyon country", "A high plateau cut by one great canyon and its side canyons, walls stepped by hard beds, buttes left standing.")
    g.frame("f_shape", "1 · Canyon Lands", "#c0643c", "A composite: open it (double-click) to see the plateau, the drawn course, the long erosion and the beds of rock that make the steps.")
    g.n("canyons", "massif:canyon-lands", params={"path": [{"x": 0, "z": 0.4, "depth": 0.6, "width": 0.7}, {"x": 0.25, "z": 0.55}, {"x": 0.45, "z": 0.42}, {"x": 0.65, "z": 0.6, "depth": 1.1, "width": 1.2}, {"x": 1, "z": 0.66, "depth": 1.2, "width": 1.5}], "plateau": 150, "fall": -50, "erosion": 8, "strata": 18, "scree": 8}, note="Draw the main canyon's course: side canyons branch from it.")
    g.n("rivers", "water.rivers", {"height": "canyons.height"}, {"threshold": 0.7, "width": 12, "depth": 3, "lakes": 0.3})
    g.frame("f_colour", "2 · Colours", "#b08d57", "The badlands palette lays bands of red, orange and cream rock by height; the scree and bare faces from the composite's masks.")
    g.n("satmap", "color.satmap", {"height": "rivers.height", "flow": "canyons.flow", "scree": "canyons.scree", "cliffs": "canyons.rock"}, {"palette": "badlands", "auto": False, "low": 60, "high": 175, "tones": 0.8})
    g.climate("rivers.height", 36, 28, inland=500, water="rivers.water")
    output(g, {"height": "rivers.height", "water": "rivers.water", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity"})
    return "canyon-country", g


@example
def coastal_continent():
    g = G(2048, 41, "Coastal continent", "A ragged coast with beaches and a shelf, a mountain range inland, smoothed and levelled into one land, then worn by rivers.")
    g.frame("f_land", "1 · Land and sea", "#3f7fb5", "Coastline makes the shore, the shelf and the rolling land; its Land mask, through Levels and Blur, says where the mountains may rise: fully inland, fading toward the coast. Blend adds the range only there.")
    g.n("coast", "coast.coastline", params={"outline": [{"x": 0.05, "z": 0.08}, {"x": 0.45, "z": 0.04}, {"x": 0.95, "z": 0.1}, {"x": 0.97, "z": 0.5}, {"x": 0.8, "z": 0.62}, {"x": 0.62, "z": 0.55}, {"x": 0.5, "z": 0.75}, {"x": 0.3, "z": 0.68}, {"x": 0.12, "z": 0.8}, {"x": 0.03, "z": 0.45}], "height": 40, "inland": 500, "beach": 50, "shelf": 300, "depth": 40, "roughness": 0.65, "hills": 0.45})
    g.n("range", "mountain.range", params={"spine": [{"x": 0.12, "z": 0.3}, {"x": 0.4, "z": 0.25}, {"x": 0.62, "z": 0.32}, {"x": 0.88, "z": 0.25}], "height": 190, "base": 0, "width": 900, "peak_spacing": 300, "sharpness": 0.55})
    g.n("land_levels", "adjust.levels", {"in": "coast.land"}, {"in_low": 0.5, "in_high": 0.9, "out_low": 0, "out_high": 1}, note="Levels firms up the soft edge of the land mask (raise In low to pull it further from the shore).")
    g.n("inland", "adjust.blur", {"in": "land_levels"}, {"radius": 220}, note="Blur softens it, so that the mountains fade out before the coast instead of standing on the beach.")
    g.n("ranged", "combine.blend@2", {"in.1": "coast.height", "in.2": "range", "mask.2": "inland"}, {"mode": "add"}, name="Mountains on the land")
    g.frame("f_erode", "2 · Erosion and rivers", "#4e8a3e", "One Erosion over the whole land: valleys down to the sea, deltas at the mouths; Rivers then lays water in them.")
    g.n("erode", "erosion.stream@3", {"height": "ranged"}, {"duration": 1.6, "scale": 40, "removal": 0.3, "base": 62})
    g.n("micro", "erosion.micro", {"height": "erode.height"}, {"strength": 0.8, "scale": 12})
    g.n("rivers", "water.rivers", {"height": "micro.height"}, {"threshold": 0.5, "width": 12, "depth": 4, "lakes": 0.4})
    g.frame("f_colour", "3 · Colours", "#b08d57", "Highlands: green lowlands, olive moors, grey crags, the gullies and deposits from the erosion.")
    g.n("satmap", "color.satmap", {"height": "rivers.height", "flow": "erode.flow", "wear": "erode.wear", "deposition": "erode.deposition"}, {"palette": "highlands", "auto": False, "low": 60, "high": 240})
    g.climate("rivers.height", 24, 4, inland=900, water="rivers.water")
    output(g, {"height": "rivers.height", "water": "rivers.water", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity", "mask.flow": "erode.flow"})
    return "coastal-continent", g


@example
def volcanic_island():
    g = G(2048, 21, "Volcanic island", "A stratovolcano rising from the sea on its own island, its flanks cut by gullies, a crater at the top, black beaches around.")
    g.frame("f_shape", "1 · Island and volcano", "#7a4a3a", "An Island gives the shore and the shelf; the Volcano is added on top of it, smaller cones on its flanks.")
    g.n("island", "coast.island", params={"center": [{"x": 0.5, "z": 0.52}], "radius": 820, "height": 30, "elongation": 0.25, "angle": 20, "beach": 30, "shelf": 220, "depth": 50, "roughness": 0.6, "outline_scale": 380})
    g.n("volcano", "mountain.volcano", params={"volcanoes": [{"x": 0.5, "z": 0.5, "height": 190, "radius": 560}], "kind": "strato", "base": 0, "crater": 0.12, "crater_depth": 40, "gullies": 0.7, "gully_count": 24, "cones": 3})
    g.n("raw", "combine.blend@2", {"in.1": "island", "in.2": "volcano.height", "mask.2": "island.land"}, {"mode": "add"}, name="Volcano on the island")
    g.frame("f_erode", "2 · Wear", "#6b7280", "Micro erosion deepens the gullies down the flanks; Rock slide sheds the crater's walls.")
    g.n("micro", "erosion.micro", {"height": "raw"}, {"strength": 1.3, "scale": 14})
    g.n("slide", "erosion.rockslide", {"height": "micro.height"}, {"amount": 5, "angle": 40})
    g.frame("f_colour", "3 · Colours", "#b08d57", "Volcanic black and rust on the cone, Tropical greens on the lower slopes, mixed by height.")
    g.n("c_volcanic", "color.satmap", {"height": "slide.height", "scree": "slide.scree", "cliffs": "slide.rock"}, {"palette": "volcanic", "auto": False, "low": 70, "high": 260})
    g.n("c_green", "color.satmap", {"height": "slide.height"}, {"palette": "olive", "auto": False, "low": 60, "high": 150})
    g.n("upper", "mask.height", {"height": "slide.height"}, {"from": 95, "to": 160, "softness": 30})
    g.n("satmap", "color.mix@2", {"in.1": "c_green", "in.2": "c_volcanic", "mask.2": "upper"}, name="Green below, ash above")
    g.climate("slide.height", 30, 26, inland=600)
    output(g, {"height": "slide.height", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity"})
    return "volcanic-island", g


@example
def dunes_and_mesas():
    g = G(2048, 23, "Dunes and mesas", "A sand sea of transverse dunes and great star dunes, flat-topped mesas and buttes standing out of it.")
    g.frame("f_sand", "1 · Sand sea", "#d9b26a", "Two Dunes nodes: long crests across the wind, and a few great star dunes where patches of noise say.")
    g.n("swell", "noise.fbm", params={"scale": 1400, "height": 12, "base": 66, "octaves": 5})
    g.n("dunes", "land.dunes", params={"kind": "transverse", "direction": 60, "wavelength": 110, "height": 12, "base": 0, "irregularity": 0.8, "ripples": 0.4})
    g.n("stars", "land.dunes", params={"kind": "star", "direction": 60, "wavelength": 380, "height": 24, "base": 0, "irregularity": 0.5})
    g.n("patches", "noise.fbm", params={"scale": 900, "height": 1, "base": 0, "octaves": 3, "seed": 31})
    g.n("star_mask", "mask.threshold", {"mask": "patches"}, {"at": 0.6, "softness": 0.12})
    g.n("sand", "combine.blend@2", {"in.1": "swell", "in.2": "dunes", "in.3": "stars", "mask.3": "star_mask"}, {"mode": "add"}, name="Sand sea")
    g.frame("f_mesas", "2 · Mesas", "#c0643c", "Mesas replace the sand where their own mask says; Rock slide gives their walls talus aprons.")
    g.n("mesas", "plateau.mesa", params={"height": 70, "base": 70, "scale": 480, "coverage": 0.3, "cliff": 0.78, "layers": 5, "talus": 0.5, "dissection": 0.45})
    g.n("land", "combine.blend@2", {"in.1": "sand", "in.2": "mesas", "mask.2": "mesas.mask"}, {"mode": "max"}, name="Mesas in the sand")
    g.n("slide", "erosion.rockslide", {"height": "land"}, {"amount": 4, "angle": 50, "talus": 34})
    g.frame("f_colour", "3 · Colours", "#b08d57", "Pale sand on the flats from the desert palette, banded rock on the mesas from the badlands palette.")
    g.n("c_sand", "color.satmap", {"height": "slide.height"}, {"palette": "desert", "auto": False, "low": 60, "high": 140})
    g.n("c_rock", "color.satmap", {"height": "slide.height", "scree": "slide.scree", "cliffs": "slide.rock"}, {"palette": "badlands", "auto": False, "low": 70, "high": 150, "tones": 0.8})
    g.n("rock_mask", "mask.expand", {"mask": "mesas.mask"}, {"radius": 12})
    g.n("satmap", "color.mix@2", {"in.1": "c_sand", "in.2": "c_rock", "mask.2": "rock_mask"}, name="Sand, rock on the mesas")
    g.climate("slide.height", 38, 34, inland=300)
    output(g, {"height": "slide.height", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity"})
    return "dunes-and-mesas", g


@example
def river_valley():
    g = G(2048, 12, "River valley", "Wooded hills drained by a branching river, lakes held in the hollows, the water wired to the map.")
    g.frame("f_hills", "1 · Hills", "#4e8a3e", "Eroded noise for rolling hills, tilted down toward the south-east so that the rivers all leave one way.")
    g.n("hills", "noise.eroded", params={"scale": 900, "height": 90, "base": 70, "erosion": 2, "roughness": 0.5})
    g.n("tilt", "pattern.gradient", params={"ends": [{"x": 0.1, "z": 0.1}, {"x": 0.9, "z": 0.9}], "height": -30, "base": 0})
    g.n("tilted", "combine.blend@2", {"in.1": "hills", "in.2": "tilt"}, {"mode": "add"})
    g.frame("f_erode", "2 · Erosion", "#5b6f7c", "Erosion cuts the valleys the rivers will follow, broad and gentle (low downcutting).")
    g.n("erode", "erosion.stream@3", {"height": "tilted"}, {"duration": 2.0, "downcutting": 0.25, "scale": 36, "removal": 0.25})
    g.frame("f_water", "3 · Rivers and lakes", "#2f6fa6", "Rivers lays a river wherever enough land drains, widening downstream, and keeps lakes in the deeper hollows. Its Water output goes to the Map Output's Water.")
    g.n("rivers", "water.rivers", {"height": "erode.height"}, {"threshold": 0.45, "width": 18, "depth": 5, "banks": 1.4, "meander": 0.8, "lakes": 0.8}, note="Wire Water to the Map Output, not only Height, or the beds stay dry.")
    g.frame("f_colour", "4 · Colours", "#b08d57", "Olive grass, darker in the gullies, sediment on the valley floors.")
    g.n("satmap", "color.satmap", {"height": "rivers.height", "flow": "erode.flow", "deposition": "erode.deposition"}, {"palette": "olive", "auto": False, "low": 50, "high": 180})
    g.climate("rivers.height", 18, 12, inland=2500, water="rivers.water")
    output(g, {"height": "rivers.height", "water": "rivers.water", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity", "mask.rivers": "rivers.rivers"})
    return "river-valley", g


@example
def tropical_archipelago():
    g = G(2048, 31, "Tropical archipelago", "An arc of green islands in a warm shallow sea, white beaches, reefs of shallow water between them.")
    g.frame("f_islands", "1 · Islands", "#3f7fb5", "Archipelago scatters islands along a drawn arc, many small and a few large, with their shelves; two placed by hand.")
    g.n("islands", "coast.archipelago", params={"count": 12, "smallest": 40, "largest": 260, "height": 48, "chain": [{"x": 0.1, "z": 0.7}, {"x": 0.35, "z": 0.4}, {"x": 0.65, "z": 0.35}, {"x": 0.9, "z": 0.55}], "spread": 260, "islands": [{"x": 0.42, "z": 0.42, "radius": 300, "height": 70}, {"x": 0.7, "z": 0.4, "radius": 220, "height": 55}], "beach": 30, "shelf": 300, "depth": 30, "roughness": 0.6, "hills": 0.55})
    g.frame("f_erode", "2 · Wear", "#6b7280", "Micro erosion furrows the island hills.")
    g.n("micro", "erosion.micro", {"height": "islands"}, {"strength": 0.9, "scale": 12})
    g.frame("f_colour", "3 · Colours", "#b08d57", "White sand, deep greens and dark rock.")
    g.n("satmap", "color.satmap", {"height": "micro.height"}, {"palette": "tropical", "auto": False, "low": 58, "high": 130})
    g.climate("micro.height", 32, 28, inland=800)
    output(g, {"height": "micro.height", "albedo": "satmap", "biome": "biomes.biome", "temperature": "temperature.temperature", "humidity": "humidity"})
    return "tropical-archipelago", g


if __name__ == "__main__":
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    meta = []
    for fn in EXAMPLES:
        name, g = fn()
        g.write(os.path.join(out, name + ".terrain.json"))
        meta.append((name, g.label, g.description))
    json.dump(meta, open(os.path.join(out, "examples.json"), "w"), indent=1)
    print(len(meta), "examples")
