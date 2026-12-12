//! Changes of a map as tiles, the unit both live editing between several
//! Massifs and the versions of `massif-vcs` work by: what a stroke or a
//! commit did to each tile it touched ([`TileDelta`]), written as one
//! message ([`encode`]), and put into another copy of the map ([`apply`]).
//!
//! A delta carries the fingerprint of the tile its author changed (its
//! *base*). Where the receiving map still has that tile, the delta's tile
//! is taken as it is. Where both changed it since, the two are joined cell
//! by cell (4 × 4 columns, the cave biomes' cell): the cells only the delta
//! changed are taken, those only the map changed are kept, and where both
//! changed the same cell the delta, the last to come, wins, and the merge
//! says so ([`Overlap`]). Live edits never block one another.

use crate::coords::TilePos;
use crate::fingerprint::Print;
use crate::level::{Blob, Level, LevelId, LevelKind};
use crate::tile::Tile;
use crate::world::World;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Cells of 4 × 4 columns along a tile's side.
pub const CELLS: usize = 32;

/// The tiles of each level of a dimension, by level, with its kind.
type Levels = HashMap<LevelId, (LevelKind, HashMap<TilePos, Blob>)>;

/// What a change did to one tile of one level.
#[derive(Debug, Clone, PartialEq)]
pub struct TileDelta {
    /// The dimension, by its place in the map.
    pub dim: u8,
    pub level: LevelId,
    /// The level's kind, to make it where the receiving map has none.
    pub kind: LevelKind,
    pub pos: TilePos,
    /// The fingerprint of the tile the author changed; `None`: there was
    /// none.
    pub base: Option<Print>,
    /// The tile now, a cold blob; `None`: removed.
    pub tile: Option<Blob>,
}

/// A tile where a change was joined over one the map had made to the same
/// cells: the change's won there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlap {
    pub dim: u8,
    pub level: LevelId,
    pub pos: TilePos,
    /// The cells (`z * CELLS + x`) taken over the map's; empty: the whole
    /// tile (one side had no tile, or the base was not to be had).
    pub cells: Vec<u16>,
}

/// The deltas from `before` to `after`, both cold (snapshots): every tile
/// of every level of every dimension whose blob differs, sorted. `None` if
/// one of them has a hot tile edited since it was encoded.
pub fn diff(before: &World, after: &World) -> Option<Vec<TileDelta>> {
    let mut out = Vec::new();
    for d in 0..before.dims.len().max(after.dims.len()) {
        let levels = |w: &World| -> Option<Levels> {
            let Some(dim) = w.dims.get(d) else { return Some(HashMap::new()) };
            dim.levels.iter().map(|l| Some((l.id, (l.kind, l.blobs()?.into_iter().collect())))).collect()
        };
        let (was, now) = (levels(before)?, levels(after)?);
        let mut ids: Vec<LevelId> = was.keys().chain(now.keys()).copied().collect();
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            let empty = HashMap::new();
            let (kind, a) = was.get(&id).map_or((None, &empty), |(k, t)| (Some(*k), t));
            let (kind, b) = now.get(&id).map_or((kind, &empty), |(k, t)| (Some(*k), t));
            let kind = kind.unwrap_or(LevelKind::Ground);
            let mut tiles: Vec<TilePos> = a.keys().chain(b.keys()).copied().collect();
            tiles.sort_unstable_by_key(|p| (p.z, p.x));
            tiles.dedup();
            for pos in tiles {
                let (old, new) = (a.get(&pos), b.get(&pos));
                if let (Some(x), Some(y)) = (old, new)
                    && crate::versions::same_blob(x, y)
                {
                    continue;
                }
                out.push(TileDelta { dim: d as u8, level: id, kind, pos, base: old.map(|b| Print::of(b)), tile: new.cloned() });
            }
        }
    }
    Some(out)
}

/// `theirs` joined into `mine`, cell by cell, from the tile both started
/// from (`None`: there was none, so every cell is theirs): the joined tile,
/// and the cells where both changed and theirs won.
pub fn merge_tile(base: Option<&Tile>, mine: &Tile, theirs: &Tile) -> (Tile, Vec<u16>) {
    let mut take = [[false; CELLS]; CELLS];
    let mut overlap = Vec::new();
    let mut all = true;
    for (cz, row) in take.iter_mut().enumerate() {
        for (cx, taken) in row.iter_mut().enumerate() {
            let theirs_changed = base.is_none_or(|b| !b.cell_eq(theirs, cx, cz));
            if theirs_changed && !mine.cell_eq(theirs, cx, cz) {
                *taken = true;
                if base.is_none_or(|b| !b.cell_eq(mine, cx, cz)) {
                    overlap.push((cz * CELLS + cx) as u16);
                }
            } else {
                all = false;
            }
        }
    }
    if all {
        return (theirs.clone(), overlap);
    }
    let mut out = mine.clone();
    // A run of cells along a row at once: copy_columns compacts the tile each time.
    for (cz, row) in take.iter().enumerate() {
        let mut cx = 0;
        while cx < CELLS {
            if !row[cx] {
                cx += 1;
                continue;
            }
            let start = cx;
            while cx < CELLS && row[cx] {
                cx += 1;
            }
            out.copy_columns(theirs, (start * 4, cx * 4), (cz * 4, cz * 4 + 4));
        }
    }
    (out, overlap)
}

/// Puts `delta` into `map`, joined with what the map changed of the tile
/// since the delta's base; `base` gives a tile's blob by its fingerprint
/// (a version store, or the tiles last seen), for the join. The tile is
/// left hot. The overlap, if the delta won over the map's own change
/// somewhere; nothing for a dimension the map lacks.
pub fn apply(map: &mut World, delta: &TileDelta, base: impl Fn(Print) -> Option<Blob>) -> Option<Overlap> {
    let dim = map.dims.get_mut(delta.dim as usize)?;
    let level = match dim.levels.iter().position(|l| l.id == delta.level) {
        Some(i) => &mut dim.levels[i],
        None if delta.tile.is_none() => return None,
        None => {
            // shortcut: a level made here is named after its kind; send the level's name when live editing makes levels.
            dim.levels.push(Level::new(delta.level, delta.kind.label(), delta.kind));
            dim.levels.last_mut().expect("just pushed")
        }
    };
    let mine = level.blob(delta.pos);
    let mine_print = mine.as_ref().map(|b| Print::of(b));
    if mine_print == delta.base || mine_print == delta.tile.as_ref().map(|b| Print::of(b)) {
        // Not changed here since, or changed the same.
        level.restore(delta.pos, delta.tile.clone());
        return None;
    }
    let whole = Overlap { dim: delta.dim, level: delta.level, pos: delta.pos, cells: Vec::new() };
    let joined = (|| {
        let (mine, theirs) = (Tile::decode(mine.as_ref()?).ok()?, Tile::decode(delta.tile.as_ref()?).ok()?);
        let base = match delta.base {
            Some(p) => Some(Tile::decode(&base(p)?).ok()?),
            None => None,
        };
        Some(merge_tile(base.as_ref(), &mine, &theirs))
    })();
    match joined {
        Some((tile, cells)) => {
            level.insert(delta.pos, tile);
            (!cells.is_empty()).then_some(Overlap { cells, ..whole })
        }
        None => {
            level.restore(delta.pos, delta.tile.clone());
            Some(whole)
        }
    }
}

/// The tag a message of deltas starts with, and its version.
const MAGIC: &[u8; 4] = b"MDLT";
const VERSION: u16 = 1;

#[derive(Serialize, Deserialize)]
struct Entry {
    dim: u8,
    level: LevelId,
    kind: LevelKind,
    x: i32,
    z: i32,
    base: Option<Print>,
    /// The tile's fingerprint and length in the bytes after the manifest;
    /// none for a tile removed.
    tile: Option<(Print, u32)>,
}

/// Why a message of deltas could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeltaError {
    #[error("not a message of tile changes")]
    NotDeltas,
    #[error("written by a newer Massif (version {0})")]
    Newer(u16),
    #[error("damaged: {0}")]
    Damaged(String),
}

/// Deltas as one message: `MDLT`, a version (u16), the length of the JSON
/// manifest (u32) and the manifest, then the tiles' blobs one after the
/// other. The blobs are compressed already, so the message is not again.
pub fn encode(deltas: &[TileDelta]) -> Vec<u8> {
    let manifest: Vec<Entry> = deltas.iter().map(|d| Entry { dim: d.dim, level: d.level, kind: d.kind, x: d.pos.x, z: d.pos.z, base: d.base, tile: d.tile.as_ref().map(|b| (Print::of(b), b.len() as u32)) }).collect();
    let json = serde_json::to_vec(&manifest).expect("a manifest serializes");
    let mut out = Vec::with_capacity(10 + json.len() + deltas.iter().filter_map(|d| d.tile.as_ref()).map(|b| b.len()).sum::<usize>());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&json);
    for blob in deltas.iter().filter_map(|d| d.tile.as_ref()) {
        out.extend_from_slice(blob);
    }
    out
}

/// The deltas [`encode`] wrote, each tile checked against its fingerprint.
pub fn decode(bytes: &[u8]) -> Result<Vec<TileDelta>, DeltaError> {
    if bytes.len() < 10 || &bytes[..4] != MAGIC {
        return Err(DeltaError::NotDeltas);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version > VERSION {
        return Err(DeltaError::Newer(version));
    }
    let len = u32::from_le_bytes(bytes[6..10].try_into().expect("4 bytes")) as usize;
    let json = bytes.get(10..10 + len).ok_or_else(|| DeltaError::Damaged("cut short".into()))?;
    let manifest: Vec<Entry> = serde_json::from_slice(json).map_err(|e| DeltaError::Damaged(e.to_string()))?;
    let mut at = 10 + len;
    let mut out = Vec::with_capacity(manifest.len());
    for e in manifest {
        let tile = match e.tile {
            Some((print, n)) => {
                let blob = bytes.get(at..at + n as usize).ok_or_else(|| DeltaError::Damaged("cut short".into()))?;
                at += n as usize;
                if Print::of(blob) != print {
                    return Err(DeltaError::Damaged(format!("tile {}, {} differs from its fingerprint", e.x, e.z)));
                }
                Some(Blob::from(blob))
            }
            None => None,
        };
        out.push(TileDelta { dim: e.dim, level: e.level, kind: e.kind, pos: TilePos::new(e.x, e.z), base: e.base, tile });
    }
    if at != bytes.len() {
        return Err(DeltaError::Damaged("bytes left over".into()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldMeta;

    fn map() -> World {
        let mut w = World::new(WorldMeta::default());
        for x in 0..2 {
            w.dims[0].ground_mut().insert(TilePos::new(x, 0), Tile::ground(64.0, 1, crate::tile::NO_FLUID));
        }
        w.snapshot()
    }

    /// Raises the columns `x0..x1` × `z0..z1` of tile `pos` to `h`.
    fn raise(w: &mut World, pos: TilePos, (x0, x1): (usize, usize), (z0, z1): (usize, usize), h: f32) {
        let tile = w.dims[0].ground_mut().tile_mut(pos).unwrap();
        for z in z0..z1 {
            for x in x0..x1 {
                tile.top.set(z * 128 + x, h);
            }
        }
    }

    fn top(w: &World, pos: TilePos, x: usize, z: usize) -> f32 {
        w.dims[0].ground().view(pos).unwrap().top.get(z * 128 + x)
    }

    /// Two copies edited apart, each one's change put into the other: both
    /// end the same whichever comes first, the shared cell going to the
    /// one put last and said.
    #[test]
    fn two_copies_join_by_cell_in_either_order() {
        let base = map();
        let p = TilePos::new(0, 0);
        let (mut a, mut b) = (base.clone(), base.clone());
        raise(&mut a, p, (0, 8), (0, 4), 80.0);
        raise(&mut b, p, (4, 12), (0, 4), 90.0);
        raise(&mut b, TilePos::new(1, 0), (0, 4), (0, 4), 70.0);
        let (a, b) = (a.snapshot(), b.snapshot());
        let (da, db) = (diff(&base, &a).unwrap(), diff(&base, &b).unwrap());
        assert_eq!((da.len(), db.len()), (1, 2));
        let blobs: HashMap<Print, Blob> = base.dims[0].ground().blobs().unwrap().into_iter().map(|(_, b)| (Print::of(&b), b)).collect();
        let lookup = |p: Print| blobs.get(&p).cloned();
        // b's change put into a: b's 90 wins the cell both changed (columns 4..8).
        let mut a_then_b = a.clone();
        let overlaps: Vec<Overlap> = db.iter().filter_map(|d| apply(&mut a_then_b, d, lookup)).collect();
        assert_eq!(overlaps, vec![Overlap { dim: 0, level: da[0].level, pos: p, cells: vec![1] }]);
        assert_eq!((top(&a_then_b, p, 0, 0), top(&a_then_b, p, 5, 0), top(&a_then_b, p, 10, 0), top(&a_then_b, TilePos::new(1, 0), 1, 1)), (80.0, 90.0, 90.0, 70.0));
        // a's put into b: a's 80 wins it.
        let mut b_then_a = b.clone();
        assert_eq!(da.iter().filter_map(|d| apply(&mut b_then_a, d, lookup)).count(), 1);
        assert_eq!((top(&b_then_a, p, 0, 0), top(&b_then_a, p, 5, 0), top(&b_then_a, p, 10, 0)), (80.0, 80.0, 90.0));
        // Put into the base, a change is taken whole, nothing said.
        let mut fresh = base.clone();
        assert!(da.iter().all(|d| apply(&mut fresh, d, lookup).is_none()));
        assert_eq!(diff(&a, &fresh.snapshot()).unwrap(), vec![]);
    }

    /// A message reads back as written; a damaged one is refused.
    #[test]
    fn deltas_read_back_and_damage_is_refused() {
        let base = map();
        let mut now = base.clone();
        raise(&mut now, TilePos::new(0, 0), (0, 128), (0, 128), 100.0);
        now.dims[0].ground_mut().remove(TilePos::new(1, 0));
        let deltas = diff(&base, &now.snapshot()).unwrap();
        assert_eq!(deltas.iter().map(|d| d.tile.is_some()).collect::<Vec<_>>(), vec![true, false]);
        let bytes = encode(&deltas);
        assert_eq!(decode(&bytes).unwrap(), deltas);
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(matches!(decode(&bad), Err(DeltaError::Damaged(_))));
        assert!(matches!(decode(&bytes[..bytes.len() - 1]), Err(DeltaError::Damaged(_))));
        assert_eq!(decode(b"PNG...."), Err(DeltaError::NotDeltas));
        let mut newer = bytes;
        newer[4] = 9;
        assert_eq!(decode(&newer), Err(DeltaError::Newer(9)));
    }
}
