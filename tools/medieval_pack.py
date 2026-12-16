#!/usr/bin/env python3
"""Build the schematics of Massif's Medieval village pack from the generator
scripts of its buildings (church.py, chapel.py, townhall.py, market.py).

    python3 -I tools/medieval_pack.py [scripts folder] [out folder]

The scripts folder defaults to ~/Documents/Massif-builds, the out folder to
crates/massif-structures/assets/medieval. The scripts are run on copies in
a folder of their own, so that the scripts' folder is left as it is. Written:

    church/eglise_base.schem, church/eglise_2_clochers.schem   (church.py, VARIANT=one, twin)
    chapel/chapelle.schem                                       (chapel.py)
    town_hall/mairie.schem                                      (townhall.py)
    market/stall_a_<colour>.schem, stall_b_<colour>.schem,
    stall_c_<colour>.schem, stall_d_smithy.schem                (market.py, its four stalls cut apart)

The stalls A, B and C come in seven colours, each striped with white: the
wool of their canopy swapped for the colour. A builder may retouch any file
keeping its name and size; the app reads them as they are.
"""
import gzip, json, os, pathlib, shutil, struct, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
SCRIPTS = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else pathlib.Path.home() / "Documents" / "Massif-builds"
OUT = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else HERE.parent / "crates" / "massif-structures" / "assets" / "medieval"
COLOURS = ["red", "yellow", "cyan", "lime", "blue", "orange", "purple"]
# The stalls of market.py, in its coordinates: x and z from and to, and the
# colour of their canopy.
STALLS = {"a": ((0, 2), (0, 3), "red"), "b": ((6, 10), (0, 3), "yellow"), "c": ((14, 18), (-1, 5), "cyan"), "d": ((21, 25), (-1, 3), None)}


def run(script, work, env=None):
    shutil.copy(SCRIPTS / script, work / script)
    subprocess.run([sys.executable, "-I", str(work / script), str(work)], check=True, cwd=work, env={**os.environ, **(env or {})}, stdout=subprocess.DEVNULL)


def write_schem(path, grid):
    """`grid`: (x, y, z) from 0 → block (without "minecraft:"). The empties
    open to the outside become structure_void, those inside air, as the
    scripts write them."""
    W = max(p[0] for p in grid) + 1
    H = max(p[1] for p in grid) + 1
    L = max(p[2] for p in grid) + 1
    out, stack = set(), []
    for x in range(W):
        for z in range(L):
            for y in range(H):
                if (x in (0, W - 1) or z in (0, L - 1) or y == H - 1) and (x, y, z) not in grid:
                    stack.append((x, y, z))
    while stack:
        p = stack.pop()
        if p in out or p in grid:
            continue
        x, y, z = p
        if not (0 <= x < W and 0 <= y < H and 0 <= z < L):
            continue
        out.add(p)
        stack += [(x + 1, y, z), (x - 1, y, z), (x, y + 1, z), (x, y - 1, z), (x, y, z + 1), (x, y, z - 1)]

    def state(p):
        return "minecraft:" + grid[p] if p in grid else "minecraft:structure_void" if p in out else "minecraft:air"

    def s(t):
        b = t.encode()
        return struct.pack(">H", len(b)) + b

    def tag(t, name, payload):
        return bytes([t]) + s(name) + payload

    palette, data = {}, bytearray()
    for y in range(H):
        for z in range(L):
            for x in range(W):
                i = palette.setdefault(state((x, y, z)), len(palette))
                while True:
                    b = i & 0x7F
                    i >>= 7
                    data.append(b | (0x80 if i else 0))
                    if not i:
                        break
    pal = b"".join(tag(3, k, struct.pack(">i", v)) for k, v in palette.items()) + b"\0"
    body = (tag(3, "Version", struct.pack(">i", 2)) + tag(3, "DataVersion", struct.pack(">i", 4671)) +
            tag(2, "Width", struct.pack(">h", W)) + tag(2, "Height", struct.pack(">h", H)) + tag(2, "Length", struct.pack(">h", L)) +
            tag(11, "Offset", struct.pack(">i3i", 3, 0, 0, 0)) + tag(3, "PaletteMax", struct.pack(">i", len(palette))) +
            tag(10, "Palette", pal) + tag(7, "BlockData", struct.pack(">i", len(data)) + bytes(data)) +
            tag(9, "BlockEntities", bytes([10]) + struct.pack(">i", 0)) + b"\0")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(gzip.compress(tag(10, "Schematic", body), mtime=0))
    return W, H, L


def main():
    with tempfile.TemporaryDirectory() as tmp:
        work = pathlib.Path(tmp)
        run("church.py", work, {"VARIANT": "one"})
        run("church.py", work, {"VARIANT": "twin"})
        run("chapel.py", work)
        run("townhall.py", work)
        run("market.py", work)
        for name, folder in (("eglise_base", "church"), ("eglise_2_clochers", "church"), ("chapelle", "chapel"), ("mairie", "town_hall")):
            (OUT / folder).mkdir(parents=True, exist_ok=True)
            shutil.copy(work / f"{name}.schem", OUT / folder / f"{name}.schem")
            print(f"{folder}/{name}.schem")
        # The stalls, cut out of market.py's row of them. Its json holds the
        # blocks from its lowest corner: market.py's coordinates less theirs.
        market = json.loads((work / "etals_test.json").read_text())
        blocks = {tuple(int(c) for c in k.split(",")): b for k, b in market["blocks"].items()}
        # market.py's lowest corner: x 0, y 0, z -1 (stall C's canopy).
        ox, oy, oz = 0, 0, -1
        for key, ((x0, x1), (z0, z1), colour) in STALLS.items():
            part = {}
            for (x, y, z), b in blocks.items():
                mx, mz = x + ox, z + oz
                if x0 <= mx <= x1 and z0 <= mz <= z1:
                    part[(mx - x0, y + oy, mz - z0)] = b
            if colour is None:
                size = write_schem(OUT / "market" / "stall_d_smithy.schem", part)
                print("market/stall_d_smithy.schem", size)
                continue
            for c in COLOURS:
                swapped = {p: b.replace(f"{colour}_wool", f"{c}_wool").replace(f"{colour}_carpet", f"{c}_carpet") for p, b in part.items()}
                size = write_schem(OUT / "market" / f"stall_{key}_{c}.schem", swapped)
                print(f"market/stall_{key}_{c}.schem", size)


if __name__ == "__main__":
    main()
