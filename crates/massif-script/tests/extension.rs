//! Extensions' export hooks, and the Water Levels extension (the official
//! package's code, `extensions/water-levels/main.luau`, kept the same as in
//! Massif-extensions).

use massif_anvil::{ExportOptions, Progress, Target, export};
use massif_core::generate::{GenParams, Landform, generate};
use massif_core::{TilePos, World};
use massif_script::extension::{Extension, Registered};
use std::io::Read;
use std::path::Path;

const WATER_LEVELS: &str = include_str!("extensions/water-levels/main.luau");

fn ext(name: &str, source: &str) -> Extension {
    Extension { id: format!("test.{name}"), name: name.into(), file: "main.luau".into(), source: source.into() }
}

/// A flat tile whose first chunk holds a pool: the ground at 60, the water
/// over it up to 63 and, in its western half, 5 eighths more.
fn pool() -> World {
    let mut w = generate(&GenParams { tiles_x: 1, tiles_z: 1, landform: Landform::Flat, ..GenParams::default() });
    let pos = TilePos::new(0, 0);
    let tile = w.dims[0].levels[0].tile_mut(pos).unwrap();
    for z in 0..16 {
        for x in 0..16 {
            let cell = massif_core::coords::cell_index(x, z);
            tile.top.set(cell, 60.0);
            tile.fluid.set(cell, 63);
            tile.fluid_eighths.set(cell, if x < 8 { 5 } else { 0 });
        }
    }
    w
}

/// The NBT of chunk `(0, 0)` of an export in `dir`.
fn chunk_00(dir: &Path) -> fastnbt::Value {
    let bytes = std::fs::read(dir.join("region/r.0.0.mca")).unwrap();
    let offset = u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]]) as usize * 4096;
    let len = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
    assert_eq!(bytes[offset + 4], 2, "zlib");
    let mut nbt = Vec::new();
    flate2::read::ZlibDecoder::new(&bytes[offset + 5..offset + 4 + len]).read_to_end(&mut nbt).unwrap();
    fastnbt::from_bytes(&nbt).unwrap()
}

fn export_with(world: &mut World, name: &str, exts: &[Extension]) -> fastnbt::Value {
    let dir = std::env::temp_dir().join(format!("massif-ext-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut options = ExportOptions { target: Target::release("1.20.1").unwrap(), ..ExportOptions::default() };
    for e in exts {
        options.hooks.0.push(e.export_hook().unwrap().expect("an export hook"));
    }
    export(&world.snapshot(), &dir, &options, &Progress::default()).unwrap();
    let chunk = chunk_00(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    chunk
}

fn field<'a>(v: &'a fastnbt::Value, name: &str) -> Option<&'a fastnbt::Value> {
    let fastnbt::Value::Compound(c) = v else { panic!("a compound") };
    c.get(name)
}

#[test]
fn an_extension_registers_an_export_hook_and_fails_plainly() {
    assert_eq!(ext("wl", WATER_LEVELS).probe().unwrap(), Registered { export_hook: true, round_water_up: true });
    assert_eq!(ext("none", "local x = 1").probe().unwrap(), Registered::default());
    // The sandbox: no io, globals read-only.
    assert!(ext("io", "io.open('x')").probe().is_err());
    assert!(ext("globals", "massif.on_export_chunk = nil").probe().is_err());
    // A hook stuck in a loop is stopped, and the export says which.
    let stuck = ext("stuck", "massif.on_export_chunk(function(chunk) while true do end end)");
    let dir = std::env::temp_dir().join(format!("massif-ext-stuck-{}", std::process::id()));
    let mut options = ExportOptions { target: Target::release("1.20.1").unwrap(), ..ExportOptions::default() };
    options.hooks.0.push(stuck.export_hook().unwrap().unwrap());
    let e = export(&pool().snapshot(), &dir, &options, &Progress::default()).unwrap_err().to_string();
    assert!(e.contains("stuck") && e.contains("longer than"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn water_levels_writes_the_eighths_of_the_waterline() {
    let mut world = pool();
    // What the hook sees: the blocks at the waterline, the round-up asked
    // for by Water Levels laying water there where there are eighths.
    let probe = ext("probe", r#"
massif.on_export_chunk(function(chunk)
    local wet = chunk:block(0, 63, 0)
    local dry = chunk:block(15, 63, 0)
    local top, eighths = chunk:water(0, 0)
    chunk:put("test:probe", { wet = wet, dry = dry, top = top, eighths = eighths, still = chunk:still_water(0, 62, 0), pos = nbt.int_array({ chunk.x, chunk.z }) })
end)"#);
    let plain = export_with(&mut world, "plain", std::slice::from_ref(&probe));
    assert!(field(&plain, "waterlevels:levels").is_none());
    let p = field(&plain, "test:probe").unwrap();
    assert_eq!(field(p, "wet"), Some(&fastnbt::Value::String("minecraft:air".into())), "the game's water rounds down");
    let both = export_with(&mut world, "levels", &[ext("Water Levels", WATER_LEVELS), probe]);
    let p = field(&both, "test:probe").unwrap();
    assert_eq!(field(p, "wet"), Some(&fastnbt::Value::String("minecraft:water".into())));
    assert_eq!(field(p, "dry"), Some(&fastnbt::Value::String("minecraft:air".into())));
    assert_eq!(field(p, "top"), Some(&fastnbt::Value::Int(63)));
    assert_eq!(field(p, "eighths"), Some(&fastnbt::Value::Int(5)));
    assert_eq!(field(p, "still"), Some(&fastnbt::Value::Byte(1)));
    assert_eq!(field(p, "pos"), Some(&fastnbt::Value::IntArray(fastnbt::IntArray::new(vec![0, 0]))));

    // The compound, read back: one layer, at 63, columns 0 to 7 of each row
    // at 5 eighths, the rest 0.
    let levels = field(&both, "waterlevels:levels").expect("the Water Levels compound");
    assert_eq!(field(levels, "y"), Some(&fastnbt::Value::IntArray(fastnbt::IntArray::new(vec![63]))));
    let Some(fastnbt::Value::ByteArray(bytes)) = field(levels, "levels") else { panic!("levels is a byte array") };
    assert_eq!(bytes.len(), 128);
    for z in 0..16 {
        for x in 0..16 {
            let i = z * 16 + x;
            let b = bytes[i / 2] as u8;
            let level = if i % 2 == 0 { b & 15 } else { b >> 4 };
            assert_eq!(level, if x < 8 { 5 } else { 0 }, "at ({x}, {z})");
        }
    }
    // Chunks without eighths get nothing.
    let mut dry = world.clone();
    let tile = dry.dims[0].levels[0].tile_mut(TilePos::new(0, 0)).unwrap();
    for cell in 0..128 * 128 {
        tile.fluid_eighths.set(cell, 0);
    }
    assert!(field(&export_with(&mut dry, "dry", &[ext("Water Levels", WATER_LEVELS)]), "waterlevels:levels").is_none());
}
