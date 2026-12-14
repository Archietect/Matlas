//! Changes of a map as tiles, the unit both live editing between several
//! Massifs and the versions of `massif-vcs` work by: what a stroke or a
//! commit did to each tile it touched ([`TileDelta`]), written as one
//! message ([`encode`]), and put into another copy of the map ([`apply`]).
//!
//! A delta names the cells (4 × 4 columns, the cave biomes' cell) its
//! author changed. A live change ([`Session`]) puts only those into the
//! receiving map, so that two editors working on the same tile keep both
//! their work; where both changed a cell, the later in the server's order
//! wins. Live edits never block one another. Versions join two lines
//! three ways ([`merge_tile`]) and say where both changed ([`Overlap`]).

use crate::coords::TilePos;
use crate::fingerprint::Print;
use crate::level::{Blob, Level, LevelId, LevelKind};
use crate::patch::Remap;
use crate::registry::Registry;
use crate::tile::Tile;
use crate::world::World;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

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
    /// The cells (`z * CELLS + x`) changed, sorted; none: the whole tile
    /// (made or removed).
    pub cells: Vec<u16>,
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
                let cells = match (old, new) {
                    (Some(x), Some(y)) => match (Tile::decode(x), Tile::decode(y)) {
                        (Ok(x), Ok(y)) => changed_cells(&x, &y),
                        _ => Vec::new(),
                    },
                    _ => Vec::new(),
                };
                out.push(TileDelta { dim: d as u8, level: id, kind, pos, base: old.map(|b| Print::of(b)), cells, tile: new.cloned() });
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

/// The cells that differ between two tiles.
fn changed_cells(a: &Tile, b: &Tile) -> Vec<u16> {
    (0..CELLS * CELLS).filter(|&i| !a.cell_eq(b, i % CELLS, i / CELLS)).map(|i| i as u16).collect()
}

/// `from`'s cells `cells` put into `tile`, a run along a row at once
/// (copy_columns compacts the tile each time).
fn take_cells(tile: &mut Tile, from: &Tile, cells: &[u16]) {
    let mut k = 0;
    while k < cells.len() {
        let first = cells[k] as usize;
        let mut n = 1;
        while k + n < cells.len() && cells[k + n] as usize == first + n && (first + n) / CELLS == first / CELLS {
            n += 1;
        }
        let (cx, cz) = (first % CELLS, first / CELLS);
        tile.copy_columns(from, (cx * 4, (cx + n) * 4), (cz * 4, cz * 4 + 4));
        k += n;
    }
}

/// A tile of a map: dimension, level, place.
pub type Key = (u8, LevelId, TilePos);

impl TileDelta {
    pub fn key(&self) -> Key {
        (self.dim, self.level, self.pos)
    }
}

/// Puts a live change into `map`: only the cells it changed, but those of
/// `keep` (the map's own, which the server orders after it). A tile the map
/// does not have is left out unless the change made it: another player's
/// area goes further than this one. Whether the map changed.
pub fn put(map: &mut World, delta: &TileDelta, keep: &HashSet<u16>) -> bool {
    let Some(dim) = map.dims.get_mut(delta.dim as usize) else { return false };
    let level = match dim.levels.iter().position(|l| l.id == delta.level) {
        Some(i) => &mut dim.levels[i],
        None if delta.base.is_some() || delta.tile.is_none() => return false,
        None => {
            // shortcut: a level made here is named after its kind; send the level's name when it matters.
            dim.levels.push(Level::new(delta.level, delta.kind.label(), delta.kind));
            dim.levels.last_mut().expect("just pushed")
        }
    };
    let Some(theirs) = &delta.tile else { return keep.is_empty() && level.remove(delta.pos) };
    let Some(mine) = level.blob(delta.pos) else {
        if delta.base.is_some() {
            return false;
        }
        level.insert_blob(delta.pos, theirs.clone());
        return true;
    };
    let (Ok(mut tile), Ok(theirs)) = (Tile::decode(&mine), Tile::decode(theirs)) else { return false };
    let all: Vec<u16>;
    let cells = if delta.cells.is_empty() {
        all = (0..(CELLS * CELLS) as u16).collect();
        &all
    } else {
        &delta.cells
    };
    let cells: Vec<u16> = cells.iter().copied().filter(|c| !keep.contains(c)).collect();
    if cells.is_empty() {
        return false;
    }
    take_cells(&mut tile, &theirs, &cells);
    tile.compact();
    level.insert_blob(delta.pos, tile.encode().into());
    true
}

/// One of this editor's changes, to take back or make again: per tile, the
/// cells it changed, as they were and as it left them.
type Step = Vec<(Key, Vec<u16>, Option<Blob>, Option<Blob>)>;

/// Deltas put in one message at most: a whole-map change goes in several.
const BATCH: usize = 64;
/// Changes of one's own that can be taken back.
const UNDO_STEPS: usize = 100;

/// Tiles and the cells changed in each.
type Cells = Vec<(Key, Vec<u16>)>;

/// One editor's side of a live session. The server puts every change in one
/// order and sends it to all, its author too; a cell two changed holds what
/// the later one made of it. So a change arriving from another is put in
/// but for the cells of ours it does not know yet (not come back from the
/// server, or not sent), which come after it: all end the same.
pub struct Session {
    /// The map as sent and received.
    last: World,
    seq: u64,
    /// Sent, not come back: the cells of each tile.
    pending: VecDeque<(u64, Cells)>,
    undo: Vec<Step>,
    redo: Vec<Step>,
}

impl Session {
    /// A session starting from `map`, as every editor has it.
    pub fn new(map: &mut World) -> Session {
        Session { last: map.snapshot(), seq: 0, pending: VecDeque::new(), undo: Vec::new(), redo: Vec::new() }
    }

    /// What `map` changed since the last call, as messages to send, each
    /// with its number. A change of one's own, to take back.
    pub fn send(&mut self, map: &mut World) -> Vec<(u64, Vec<u8>)> {
        let (messages, step) = self.changes(map);
        if !step.is_empty() {
            self.redo.clear();
            self.undo.push(step);
            if self.undo.len() > UNDO_STEPS {
                self.undo.remove(0);
            }
        }
        messages
    }

    fn changes(&mut self, map: &mut World) -> (Vec<(u64, Vec<u8>)>, Step) {
        let now = map.snapshot();
        let Some(deltas) = diff(&self.last, &now) else { return (Vec::new(), Step::new()) };
        let step = deltas.iter().map(|d| (d.key(), d.cells.clone(), blob_at(&self.last, d.key()), d.tile.clone())).collect();
        let messages = deltas
            .chunks(BATCH)
            .map(|batch| {
                self.seq += 1;
                self.pending.push_back((self.seq, batch.iter().map(|d| (d.key(), d.cells.clone())).collect()));
                (self.seq, encode(&now.registry, batch))
            })
            .collect();
        self.last = now;
        (messages, step)
    }

    /// Our message `seq` came back from the server: what comes after it in
    /// the server's order goes over it.
    pub fn confirmed(&mut self, seq: u64) {
        self.pending.retain(|p| p.0 > seq);
    }

    /// The cells of a tile sent and not come back.
    fn pending_cells(&self, key: Key) -> HashSet<u16> {
        self.pending.iter().flat_map(|p| &p.1).filter(|t| t.0 == key).flat_map(|t| if t.1.is_empty() { (0..(CELLS * CELLS) as u16).collect() } else { t.1.clone() }).collect()
    }

    /// Puts another editor's message into `map`. Returns its changes, the
    /// numbers read as this map's: for the link with the game to take in too.
    pub fn receive(&mut self, map: &mut World, message: &[u8]) -> Result<Vec<TileDelta>, DeltaError> {
        let (registry, mut deltas) = decode(message)?;
        let remap = Remap::into(&registry, &mut map.registry);
        self.last.registry = map.registry.clone();
        for d in &mut deltas {
            d.tile = d.tile.as_ref().map(|b| remap.tile(b));
            let pending = self.pending_cells(d.key());
            // Drawn here and not sent yet: it stays, and goes out after.
            let mut keep = pending.clone();
            if let (Some(a), Some(b)) = (blob_at(&self.last, d.key()), current(map, d.key()))
                && let (Ok(a), Ok(b)) = (Tile::decode(&a), Tile::decode(&b))
            {
                keep.extend(changed_cells(&a, &b));
            }
            put(&mut self.last, d, &pending);
            put(map, d, &keep);
        }
        Ok(deltas)
    }

    /// Takes back this editor's last change, where it still stands: the
    /// cells others changed since keep theirs. Returns the messages to
    /// send; `None` with nothing to take back.
    pub fn undo(&mut self, map: &mut World) -> Option<Vec<(u64, Vec<u8>)>> {
        let step = self.undo.pop()?;
        self.redo.push(step.clone());
        Some(self.turn(map, step, true))
    }

    /// Makes again the change last taken back.
    pub fn redo(&mut self, map: &mut World) -> Option<Vec<(u64, Vec<u8>)>> {
        let step = self.redo.pop()?;
        self.undo.push(step.clone());
        Some(self.turn(map, step, false))
    }

    fn turn(&mut self, map: &mut World, step: Step, back: bool) -> Vec<(u64, Vec<u8>)> {
        // What is drawn and not sent is its own change first.
        let mut messages = self.send_kept(map);
        for (key, cells, before, after) in step {
            let (from, to) = if back { (after, before) } else { (before, after) };
            let now = current(map, key);
            let Some(dim) = map.dims.get_mut(key.0 as usize) else { continue };
            let Some(level) = dim.levels.iter_mut().find(|l| l.id == key.1) else { continue };
            match (now, from, to) {
                (Some(now), Some(from), Some(to)) => {
                    let (Ok(mut tile), Ok(from), Ok(to)) = (Tile::decode(&now), Tile::decode(&from), Tile::decode(&to)) else { continue };
                    let ours: Vec<u16> = cells.iter().copied().filter(|&c| tile.cell_eq(&from, c as usize % CELLS, c as usize / CELLS)).collect();
                    take_cells(&mut tile, &to, &ours);
                    tile.compact();
                    level.insert_blob(key.2, tile.encode().into());
                }
                // A tile made or removed: only while it stands as we left it.
                (None, None, Some(to)) => level.insert_blob(key.2, to),
                (Some(now), Some(from), None) if crate::versions::same_blob(&now, &from) => {
                    level.remove(key.2);
                }
                _ => {}
            }
        }
        messages.extend(self.changes(map).0);
        messages
    }

    /// Sends what is not sent, as a change of one's own, keeping what can
    /// be made again.
    fn send_kept(&mut self, map: &mut World) -> Vec<(u64, Vec<u8>)> {
        let (messages, step) = self.changes(map);
        if !step.is_empty() {
            self.undo.insert(self.undo.len().saturating_sub(1), step);
        }
        messages
    }
}

fn level_of(map: &World, key: Key) -> Option<&Level> {
    map.dims.get(key.0 as usize)?.levels.iter().find(|l| l.id == key.1)
}

/// The blob of a tile of a cold map.
fn blob_at(map: &World, key: Key) -> Option<Blob> {
    level_of(map, key)?.cached_blob(key.2)
}

/// The blob of a tile of a map being edited, encoded if need be.
fn current(map: &World, key: Key) -> Option<Blob> {
    let level = level_of(map, key)?;
    level.cached_blob(key.2).or_else(|| level.view(key.2).map(|t| t.encode().into()))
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
    cells: Vec<u16>,
    /// The tile's fingerprint and length in the bytes after the manifest;
    /// none for a tile removed.
    tile: Option<(Print, u32)>,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    /// What the numbers in the tiles refer to: the author's.
    registry: Registry,
    tiles: Vec<Entry>,
}

/// The longest a manifest is read to, inflated: a message is another
/// computer's.
const MANIFEST_MAX: usize = 64 << 20;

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

/// Deltas as one message: `MDLT`, a version (u16), the length of the
/// manifest (u32) and the manifest (JSON, zstd), then the tiles' blobs one
/// after the other, compressed already.
pub fn encode(registry: &Registry, deltas: &[TileDelta]) -> Vec<u8> {
    let tiles = deltas.iter().map(|d| Entry { dim: d.dim, level: d.level, kind: d.kind, x: d.pos.x, z: d.pos.z, base: d.base, cells: d.cells.clone(), tile: d.tile.as_ref().map(|b| (Print::of(b), b.len() as u32)) }).collect();
    let json = serde_json::to_vec(&Manifest { registry: registry.clone(), tiles }).expect("a manifest serializes");
    let packed = crate::codec::zstd_compress(&json);
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(packed.len() as u32).to_le_bytes());
    out.extend_from_slice(&packed);
    for blob in deltas.iter().filter_map(|d| d.tile.as_ref()) {
        out.extend_from_slice(blob);
    }
    out
}

/// What [`encode`] wrote, each tile checked against its fingerprint.
pub fn decode(bytes: &[u8]) -> Result<(Registry, Vec<TileDelta>), DeltaError> {
    let damaged = |e: &str| DeltaError::Damaged(e.into());
    if bytes.len() < 10 || &bytes[..4] != MAGIC {
        return Err(DeltaError::NotDeltas);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version > VERSION {
        return Err(DeltaError::Newer(version));
    }
    let len = u32::from_le_bytes(bytes[6..10].try_into().expect("4 bytes")) as usize;
    let packed = bytes.get(10..10usize.saturating_add(len)).ok_or_else(|| damaged("cut short"))?;
    let json = zstd::bulk::decompress(packed, MANIFEST_MAX).map_err(|e| damaged(&e.to_string()))?;
    let manifest: Manifest = serde_json::from_slice(&json).map_err(|e| damaged(&e.to_string()))?;
    let mut at = 10 + len;
    let mut out = Vec::with_capacity(manifest.tiles.len());
    for e in manifest.tiles {
        if e.cells.iter().any(|&c| c as usize >= CELLS * CELLS) {
            return Err(damaged("a cell outside its tile"));
        }
        let tile = match e.tile {
            Some((print, n)) => {
                let blob = bytes.get(at..at.saturating_add(n as usize)).ok_or_else(|| damaged("cut short"))?;
                at += n as usize;
                if Print::of(blob) != print {
                    return Err(damaged("a tile differs from its fingerprint"));
                }
                Some(Blob::from(blob))
            }
            None => None,
        };
        out.push(TileDelta { dim: e.dim, level: e.level, kind: e.kind, pos: TilePos::new(e.x, e.z), base: e.base, cells: e.cells, tile });
    }
    if at != bytes.len() {
        return Err(damaged("bytes left over"));
    }
    Ok((manifest.registry, out))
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

    /// Raises the columns `x0..x1` × `0..4` of tile `pos` to `h`.
    fn raise(w: &mut World, pos: TilePos, (x0, x1): (usize, usize), h: f32) {
        let tile = w.dims[0].ground_mut().tile_mut(pos).unwrap();
        for z in 0..4 {
            for x in x0..x1 {
                tile.top.set(z * 128 + x, h);
            }
        }
    }

    fn tops(w: &World) -> [f32; 3] {
        let tile = w.dims[0].ground().view(TilePos::new(0, 0)).unwrap();
        [tile.top.get(0), tile.top.get(5), tile.top.get(10)]
    }

    /// Three editors changing at once, the server's order b, a, c: each
    /// puts the others' changes as they arrive and all end the same, the
    /// last in that order holding each cell, one's own unsent kept.
    #[test]
    fn editors_end_the_same_in_the_servers_order() {
        let p = TilePos::new(0, 0);
        let (mut a, mut b, mut c) = (map(), map(), map());
        let (mut sa, mut sb, mut sc) = (Session::new(&mut a), Session::new(&mut b), Session::new(&mut c));
        raise(&mut a, p, (0, 8), 80.0);
        raise(&mut b, p, (4, 12), 90.0);
        raise(&mut c, p, (8, 12), 70.0);
        let (ma, mb, mc) = (sa.send(&mut a), sb.send(&mut b), sc.send(&mut c));
        // a gets b (before its own in the order), its own back, then c.
        sa.receive(&mut a, &mb[0].1).unwrap();
        sa.confirmed(ma[0].0);
        sa.receive(&mut a, &mc[0].1).unwrap();
        // b gets its own back, then a, then c.
        sb.confirmed(mb[0].0);
        sb.receive(&mut b, &ma[0].1).unwrap();
        sb.receive(&mut b, &mc[0].1).unwrap();
        // c gets b and a before its own.
        sc.receive(&mut c, &mb[0].1).unwrap();
        sc.receive(&mut c, &ma[0].1).unwrap();
        sc.confirmed(mc[0].0);
        assert_eq!((tops(&a), tops(&b), tops(&c)), ([80.0, 80.0, 70.0], [80.0, 80.0, 70.0], [80.0, 80.0, 70.0]));
        // Nothing received is sent back.
        assert!(sa.send(&mut a).is_empty() && sb.send(&mut b).is_empty() && sc.send(&mut c).is_empty());
        // Drawn and not sent, a change arriving over the same cell leaves it.
        raise(&mut a, p, (0, 4), 100.0);
        raise(&mut b, p, (0, 8), 60.0);
        let mb = sb.send(&mut b);
        sa.receive(&mut a, &mb[0].1).unwrap();
        assert_eq!(tops(&a), [100.0, 60.0, 70.0]);
    }

    /// Undo takes back one's own cells only, those others changed since
    /// keeping theirs; redo makes them again.
    #[test]
    fn undo_takes_back_only_ones_own() {
        let p = TilePos::new(0, 0);
        let (mut a, mut b) = (map(), map());
        let (mut sa, mut sb) = (Session::new(&mut a), Session::new(&mut b));
        raise(&mut a, p, (0, 8), 80.0);
        let ma = sa.send(&mut a);
        sa.confirmed(ma[0].0);
        sb.receive(&mut b, &ma[0].1).unwrap();
        raise(&mut b, p, (4, 12), 90.0);
        let mb = sb.send(&mut b);
        sa.receive(&mut a, &mb[0].1).unwrap();
        let back = sa.undo(&mut a).unwrap();
        assert_eq!(tops(&a), [64.0, 90.0, 90.0], "b's work stays");
        sa.confirmed(back[0].0);
        sb.receive(&mut b, &back[0].1).unwrap();
        assert_eq!(tops(&b), [64.0, 90.0, 90.0]);
        assert!(sa.send(&mut a).is_empty(), "the undo is sent once");
        sa.redo(&mut a).unwrap();
        assert_eq!(tops(&a), [80.0, 90.0, 90.0]);
        assert!(sa.redo(&mut a).is_none());
    }

    /// A message reads back as written; a damaged one is refused. A tile
    /// the receiver does not have is left out.
    #[test]
    fn deltas_read_back_and_damage_is_refused() {
        let base = map();
        let mut now = base.clone();
        raise(&mut now, TilePos::new(0, 0), (0, 128), 100.0);
        now.dims[0].ground_mut().remove(TilePos::new(1, 0));
        let deltas = diff(&base, &now.snapshot()).unwrap();
        assert_eq!(deltas.iter().map(|d| (d.cells.len(), d.tile.is_some())).collect::<Vec<_>>(), vec![(32, true), (0, false)]);
        let bytes = encode(&base.registry, &deltas);
        assert_eq!(decode(&bytes).unwrap().1, deltas);
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(matches!(decode(&bad), Err(DeltaError::Damaged(_))));
        assert!(matches!(decode(&bytes[..bytes.len() - 1]), Err(DeltaError::Damaged(_))));
        assert_eq!(decode(b"PNG......."), Err(DeltaError::NotDeltas));
        let mut newer = bytes;
        newer[4] = 9;
        assert_eq!(decode(&newer), Err(DeltaError::Newer(9)));
        let mut elsewhere = World::new(WorldMeta::default());
        assert!(!put(&mut elsewhere, &deltas[0], &HashSet::new()));
        assert!(elsewhere.dims[0].ground().is_empty());
    }
}
