//! Export hooks: code that runs on every chunk while a world is exported
//! (an extension's, see `massif_script::extension`), reads what the chunk
//! holds and adds fields of its own to it.
//!
//! A hook sees a [`ChunkView`]: the chunk's blocks as the export laid them
//! and the water of its columns, the eighths of a block over its whole
//! blocks included ([`massif_core::Tile::fluid_eighths`]). It gives back
//! named [`Tag`]s, written at the root of the chunk's compound after the
//! game's own fields. It changes no block, but may ask the export to
//! round the water's surface up to whole blocks rather than down. Hooks run for the versions that
//! store chunks as 1.18 does.

use crate::chunk::ExportContext;
use std::sync::Arc;

/// An NBT value a hook writes. A compound keeps its fields in order, so
/// that an export stays the same from one run to the next.
#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    String(String),
    ByteArray(Vec<i8>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
    List(Vec<Tag>),
    Compound(Vec<(String, Tag)>),
}

impl Tag {
    fn id(&self) -> u8 {
        match self {
            Tag::Byte(_) => 1,
            Tag::Short(_) => 2,
            Tag::Int(_) => 3,
            Tag::Long(_) => 4,
            Tag::Float(_) => 5,
            Tag::Double(_) => 6,
            Tag::ByteArray(_) => 7,
            Tag::String(_) => 8,
            Tag::List(_) => 9,
            Tag::Compound(_) => 10,
            Tag::IntArray(_) => 11,
            Tag::LongArray(_) => 12,
        }
    }

    /// Whether every element of each list is of the same type, as NBT
    /// wants.
    pub fn check(&self) -> Result<(), String> {
        match self {
            Tag::List(items) => {
                if let Some(first) = items.first()
                    && items.iter().any(|t| t.id() != first.id())
                {
                    return Err("the elements of an NBT list must all be of one type".into());
                }
                items.iter().try_for_each(Tag::check)
            }
            Tag::Compound(fields) => fields.iter().try_for_each(|(_, t)| t.check()),
            _ => Ok(()),
        }
    }

    fn write_payload(&self, out: &mut Vec<u8>) {
        match self {
            Tag::Byte(v) => out.push(*v as u8),
            Tag::Short(v) => out.extend_from_slice(&v.to_be_bytes()),
            Tag::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
            Tag::Long(v) => out.extend_from_slice(&v.to_be_bytes()),
            Tag::Float(v) => out.extend_from_slice(&v.to_be_bytes()),
            Tag::Double(v) => out.extend_from_slice(&v.to_be_bytes()),
            Tag::String(s) => write_string(out, s),
            Tag::ByteArray(v) => {
                out.extend_from_slice(&(v.len() as i32).to_be_bytes());
                out.extend(v.iter().map(|&b| b as u8));
            }
            Tag::IntArray(v) => {
                out.extend_from_slice(&(v.len() as i32).to_be_bytes());
                v.iter().for_each(|x| out.extend_from_slice(&x.to_be_bytes()));
            }
            Tag::LongArray(v) => {
                out.extend_from_slice(&(v.len() as i32).to_be_bytes());
                v.iter().for_each(|x| out.extend_from_slice(&x.to_be_bytes()));
            }
            Tag::List(items) => {
                out.push(items.first().map_or(0, Tag::id));
                out.extend_from_slice(&(items.len() as i32).to_be_bytes());
                items.iter().for_each(|t| t.write_payload(out));
            }
            Tag::Compound(fields) => {
                for (name, t) in fields {
                    write_named(out, name, t);
                }
                out.push(0);
            }
        }
    }
}

fn write_string(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    out.extend_from_slice(&(bytes.len().min(u16::MAX as usize) as u16).to_be_bytes());
    out.extend_from_slice(&bytes[..bytes.len().min(u16::MAX as usize)]);
}

fn write_named(out: &mut Vec<u8>, name: &str, t: &Tag) {
    out.push(t.id());
    write_string(out, name);
    t.write_payload(out);
}

/// Add `fields` to the root compound of the chunk `nbt` (a whole NBT
/// document, as [`crate::chunk::build_chunk`] gives it): before the End
/// that closes it.
pub fn splice(nbt: &mut Vec<u8>, fields: &[(String, Tag)]) {
    if fields.is_empty() || nbt.last() != Some(&0) {
        return;
    }
    nbt.pop();
    for (name, t) in fields {
        write_named(nbt, name, t);
    }
    nbt.push(0);
}

/// Code run on each chunk an export writes.
pub trait ChunkHook: Send + Sync {
    /// Its name, in an error.
    fn name(&self) -> &str;
    /// Whether the blocks part of which is water are written as water
    /// (the water's surface rounded up to whole blocks rather than down),
    /// for a mod that makes water of a part of a block.
    fn round_water_up(&self) -> bool {
        false
    }
    /// The fields to add to the chunk at the root of its compound.
    fn chunk(&self, view: &ChunkView) -> Result<Vec<(String, Tag)>, String>;
}

/// The hooks an export runs, in order.
#[derive(Clone, Default)]
pub struct Hooks(pub Vec<Arc<dyn ChunkHook>>);

impl std::fmt::Debug for Hooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.0.iter().map(|h| h.name())).finish()
    }
}

impl PartialEq for Hooks {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(&other.0).all(|(a, b)| Arc::ptr_eq(a, b))
    }
}

impl Hooks {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether one of them rounds the water up.
    pub fn round_water_up(&self) -> bool {
        self.0.iter().any(|h| h.round_water_up())
    }

    /// Run every hook on `view` and add what they give to `nbt`.
    pub fn apply(&self, view: &ChunkView, nbt: &mut Vec<u8>) -> Result<(), String> {
        for h in &self.0 {
            let fields = h.chunk(view).map_err(|e| format!("the extension {}: {e}", h.name()))?;
            for (_, t) in &fields {
                t.check().map_err(|e| format!("the extension {}: {e}", h.name()))?;
            }
            splice(nbt, &fields);
        }
        Ok(())
    }
}

/// The water of a column: its blocks of water end under `top` (the first
/// block over them), and `eighths` (1 to 7) of the block at `top` more
/// would be water where a mod makes water of a part of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Water {
    pub top: i32,
    pub eighths: u8,
}

/// A chunk as a hook sees it. Its columns are `x` and `z` from 0 to 15,
/// west to east and north to south.
pub struct ChunkView<'a> {
    /// The chunk's position, in chunks.
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub(crate) ctx: &'a ExportContext<'a>,
    /// The blocks, `((y - min_y) * 16 + z) * 16 + x`, those past the end
    /// being air.
    pub(crate) blocks: &'a [u16],
    /// The water of each column, `z * 16 + x`.
    pub(crate) water: [Option<Water>; 256],
}

impl<'a> ChunkView<'a> {
    /// The chunk at `(cx, cz)` (in `0..8`) of `tile`, its blocks as
    /// [`crate::chunk::Scratch::chunk`] holds them once built.
    pub fn of(ctx: &'a ExportContext<'a>, stack: &massif_core::compose::TileStack, tile: massif_core::coords::TilePos, cx: usize, cz: usize, blocks: &'a [u16]) -> Self {
        let ground = stack.ground();
        let mut water = [None; 256];
        for lz in 0..16 {
            for lx in 0..16 {
                let cell = massif_core::coords::cell_index(cx * 16 + lx, cz * 16 + lz);
                let level = ground.fluid.get(cell);
                if level != massif_core::tile::NO_FLUID {
                    water[lz << 4 | lx] = Some(Water { top: level as i32, eighths: ground.fluid_eighths.get(cell).min(7) as u8 });
                }
            }
        }
        let (ox, oz) = tile.origin();
        ChunkView { chunk_x: (ox >> 4) + cx as i32, chunk_z: (oz >> 4) + cz as i32, min_y: ctx.min_y, max_y: ctx.max_y, ctx, blocks, water }
    }

    fn state(&self, x: i32, y: i32, z: i32) -> u16 {
        if !(0..16).contains(&x) || !(0..16).contains(&z) || y < self.min_y || y >= self.max_y {
            return 0;
        }
        let i = (((y - self.min_y) as usize) << 8) | ((z as usize) << 4) | x as usize;
        self.blocks.get(i).copied().unwrap_or(0)
    }

    /// The block at `(x, y, z)` of the chunk: its id and properties.
    pub fn block(&self, x: i32, y: i32, z: i32) -> (&str, &[(String, String)]) {
        self.ctx.state(self.state(x, y, z)).unwrap_or(("minecraft:air", &[]))
    }

    /// Whether the block at `(x, y, z)` holds still water: water standing
    /// still (`level=0`) or a block with `waterlogged=true`.
    pub fn still_water(&self, x: i32, y: i32, z: i32) -> bool {
        let (name, props) = self.block(x, y, z);
        if name == "minecraft:water" {
            return props.iter().all(|(k, v)| k != "level" || v == "0");
        }
        props.iter().any(|(k, v)| k == "waterlogged" && v == "true")
    }

    /// The water of column `(x, z)`, if it has any.
    pub fn water(&self, x: i32, z: i32) -> Option<Water> {
        ((0..16).contains(&x) && (0..16).contains(&z)).then(|| self.water[(z as usize) << 4 | x as usize]).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spliced_fields_read_back() {
        let mut w = crate::nbt::NbtWriter::new();
        w.int("DataVersion", 3465);
        w.end();
        let mut nbt = w.into_bytes();
        let fields = vec![("waterlevels:levels".to_owned(), Tag::Compound(vec![("y".into(), Tag::IntArray(vec![62, 63])), ("levels".into(), Tag::ByteArray(vec![1, -2, 3])), ("names".into(), Tag::List(vec![Tag::String("é".into())]))]))];
        splice(&mut nbt, &fields);
        let v: fastnbt::Value = fastnbt::from_bytes(&nbt).unwrap();
        let fastnbt::Value::Compound(root) = v else { panic!() };
        assert_eq!(root["DataVersion"], fastnbt::Value::Int(3465));
        let fastnbt::Value::Compound(levels) = &root["waterlevels:levels"] else { panic!() };
        assert_eq!(levels["y"], fastnbt::Value::IntArray(fastnbt::IntArray::new(vec![62, 63])));
        assert_eq!(levels["levels"], fastnbt::Value::ByteArray(fastnbt::ByteArray::new(vec![1, -2, 3])));
        assert_eq!(levels["names"], fastnbt::Value::List(vec![fastnbt::Value::String("é".into())]));
        assert!(Tag::List(vec![Tag::Int(1), Tag::Byte(1)]).check().is_err());
    }
}
