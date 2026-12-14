//! Versions of a map kept as Git keeps code: a commit names the tiles it
//! changed (by their fingerprints, before and after) and the commits it
//! comes from; a branch names its last commit; a merge joins two lines
//! cell by cell (see `massif_core::live`). The tiles themselves are kept
//! once each, by fingerprint, apart from the records.
//!
//! [`VcsStore`] is where they are kept: [`SqliteStore`] on this computer
//! (a map's own versions, offline, and what waits to be pushed); a server
//! store shares the same logic later. [`Writer`] keeps them from a thread
//! of its own, so that recording a commit never holds up editing.

use massif_core::TilePos;
use massif_core::fingerprint::Print;
use massif_core::level::{Blob, LevelId, LevelKind};
use massif_core::live::{self, Overlap, TileDelta};
use massif_core::patch::Remap;
use massif_core::registry::Registry;
use massif_core::tile::Tile;
use massif_core::versions::Id;
use massif_core::world::World;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

#[cfg(feature = "postgres")]
mod pg;
mod sqlite;
mod sync;
mod writer;

#[cfg(feature = "postgres")]
pub use pg::PgStore;
pub use sqlite::SqliteStore;
pub use sync::{Pulled, commit_map, pull, push};
pub use writer::Writer;

/// A tile a commit changed, by fingerprints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitTile {
    pub dim: u8,
    pub level: LevelId,
    pub kind: LevelKind,
    pub pos: TilePos,
    /// The tile before, in the commit's first parent; `None`: none.
    pub before: Option<Print>,
    /// The tile after; `None`: removed.
    pub after: Option<Print>,
}

/// A version of the map: what changed since its first parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// Derived from everything else, so that the same commit has the same
    /// id wherever it is made.
    pub id: Id,
    /// None for the first, one, or two for a merge (the line merged into,
    /// then the one merged).
    pub parents: Vec<Id>,
    pub author: String,
    pub message: String,
    /// The branch it was made on.
    pub branch: String,
    /// Seconds since 1970 (UTC).
    pub created: u64,
    /// What the numbers in the tiles refer to: the map's registry, kept
    /// with the tiles under its fingerprint.
    pub registry: Print,
    /// Sorted by dimension, level, row, column.
    pub tiles: Vec<CommitTile>,
}

impl Commit {
    /// A commit of these changes, its id derived from them.
    pub fn new(parents: Vec<Id>, author: &str, message: &str, branch: &str, created: u64, registry: Print, mut tiles: Vec<CommitTile>) -> Commit {
        tiles.sort_unstable_by_key(|t| (t.dim, t.level, t.pos.z, t.pos.x));
        let mut parts: Vec<Vec<u8>> = parents.iter().map(|p| p.0.to_vec()).collect();
        parts.extend([author.as_bytes().to_vec(), message.as_bytes().to_vec(), branch.as_bytes().to_vec(), created.to_le_bytes().to_vec(), registry.0.to_vec()]);
        let print = |p: Option<Print>| p.map_or([0; 16], |p| p.0);
        parts.extend(tiles.iter().map(|t| [&[t.dim][..], &t.level.0.to_le_bytes(), &[t.kind as u8], &t.pos.x.to_le_bytes(), &t.pos.z.to_le_bytes(), &print(t.before), &print(t.after)].concat()));
        let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        Commit { id: Id::derived(&refs), parents, author: author.into(), message: message.into(), branch: branch.into(), created, registry, tiles }
    }
}

/// A line of versions: its name and its last commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch {
    pub name: String,
    pub head: Id,
}

#[derive(Debug, thiserror::Error)]
pub enum VcsError {
    #[error("the version store could not be read or written: {0}")]
    Store(String),
    #[error("version {0} is not in the store")]
    Missing(Id),
    #[error("tile {0:?} is not in the store")]
    MissingTile(Print),
    #[error("tile {0:?} is damaged: its bytes no longer match its fingerprint")]
    Damaged(Print),
    #[error("branch “{0}” moved meanwhile: get its new commits first")]
    Moved(String),
    #[error("the map has tiles changed since they were last encoded: snapshot it first")]
    NotFrozen,
    #[error("the versions have no common ancestor")]
    Unrelated,
}

pub type Result<T> = std::result::Result<T, VcsError>;

/// Where versions are kept. The tiles a commit names are put in before
/// the commit, so a commit read always has its tiles.
pub trait VcsStore {
    fn put_blob(&self, print: Print, bytes: &[u8]) -> Result<()>;
    /// The tile of that fingerprint, checked against it.
    fn blob(&self, print: Print) -> Result<Option<Blob>>;
    fn has_blob(&self, print: Print) -> Result<bool>;
    fn put_commit(&self, commit: &Commit) -> Result<()>;
    fn commit(&self, id: Id) -> Result<Option<Commit>>;
    fn branches(&self) -> Result<Vec<Branch>>;
    /// Moves branch `name` from `from` (`None`: the branch is new) to `to`;
    /// false, and nothing moved, if it no longer stands on `from`.
    fn move_branch(&self, name: &str, from: Option<Id>, to: Id) -> Result<bool>;
}

/// The tiles of a version: by dimension, level, row, column, each with
/// its level's kind and fingerprint.
pub type State = BTreeMap<(u8, LevelId, i32, i32), (LevelKind, Print)>;

/// A commit made, not yet kept: its record and the tiles it brings.
#[derive(Debug, Clone)]
pub struct Prepared {
    pub commit: Commit,
    pub blobs: Vec<(Print, Blob)>,
}

/// The commit from `before` to `after` (both cold), on `branch` after
/// `parent`; `None` when nothing changed. Worked out on the caller's
/// thread, without touching the store.
pub fn prepare(parent: Option<Id>, before: &World, after: &World, author: &str, message: &str, branch: &str, created: u64) -> Result<Option<Prepared>> {
    let deltas = live::diff(before, after).ok_or(VcsError::NotFrozen)?;
    if deltas.is_empty() {
        return Ok(None);
    }
    Ok(Some(of_deltas(parent.into_iter().collect(), &deltas, &after.registry, author, message, branch, created)))
}

fn of_deltas(parents: Vec<Id>, deltas: &[TileDelta], registry: &Registry, author: &str, message: &str, branch: &str, created: u64) -> Prepared {
    let mut blobs = Vec::new();
    let tiles = deltas
        .iter()
        .map(|d| {
            let after = d.tile.as_ref().map(|b| {
                let p = Print::of(b);
                blobs.push((p, b.clone()));
                p
            });
            CommitTile { dim: d.dim, level: d.level, kind: d.kind, pos: d.pos, before: d.base, after }
        })
        .collect();
    prepared(parents, author, message, branch, created, registry, tiles, blobs)
}

/// The record of a commit, its registry kept with its tiles.
#[allow(clippy::too_many_arguments)]
fn prepared(parents: Vec<Id>, author: &str, message: &str, branch: &str, created: u64, registry: &Registry, tiles: Vec<CommitTile>, mut blobs: Vec<(Print, Blob)>) -> Prepared {
    let json = Blob::from(serde_json::to_vec(registry).expect("a registry serializes"));
    let print = Print::of(&json);
    blobs.push((print, json));
    Prepared { commit: Commit::new(parents, author, message, branch, created, print, tiles), blobs }
}

fn registry(store: &dyn VcsStore, print: Print) -> Result<Registry> {
    serde_json::from_slice(&blob(store, print)?).map_err(|_| VcsError::Damaged(print))
}

/// Keeps a commit: its tiles the store lacks, then its record, then moves
/// its branch onto it from its first parent. Refused, with nothing moved,
/// if the branch moved meanwhile (the record and tiles stay, unreferenced).
pub fn persist(store: &dyn VcsStore, prepared: &Prepared) -> Result<()> {
    for (print, blob) in &prepared.blobs {
        if !store.has_blob(*print)? {
            store.put_blob(*print, blob)?;
        }
    }
    let c = &prepared.commit;
    store.put_commit(c)?;
    if store.move_branch(&c.branch, c.parents.first().copied(), c.id)? { Ok(()) } else { Err(VcsError::Moved(c.branch.clone())) }
}

fn get(store: &dyn VcsStore, id: Id) -> Result<Commit> {
    store.commit(id)?.ok_or(VcsError::Missing(id))
}

fn blob(store: &dyn VcsStore, print: Print) -> Result<Blob> {
    store.blob(print)?.ok_or(VcsError::MissingTile(print))
}

/// The tiles of version `id`: its first parents' changes, oldest first.
pub fn state(store: &dyn VcsStore, id: Id) -> Result<State> {
    let mut chain = vec![get(store, id)?];
    while let Some(&parent) = chain.last().and_then(|c| c.parents.first()) {
        chain.push(get(store, parent)?);
    }
    let mut out = State::new();
    for c in chain.iter().rev() {
        for t in &c.tiles {
            let key = (t.dim, t.level, t.pos.z, t.pos.x);
            match t.after {
                Some(p) => out.insert(key, (t.kind, p)),
                None => out.remove(&key),
            };
        }
    }
    Ok(out)
}

/// Every version `id` comes from, itself included, newest first.
pub fn log(store: &dyn VcsStore, id: Id) -> Result<Vec<Commit>> {
    let (mut seen, mut queue, mut out) = (HashSet::from([id]), VecDeque::from([id]), Vec::new());
    while let Some(id) = queue.pop_front() {
        let c = get(store, id)?;
        queue.extend(c.parents.iter().copied().filter(|p| seen.insert(*p)));
        out.push(c);
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.created));
    Ok(out)
}

/// The nearest version both `a` and `b` come from.
pub fn merge_base(store: &dyn VcsStore, a: Id, b: Id) -> Result<Option<Id>> {
    let ancestors: HashSet<Id> = log(store, a)?.into_iter().map(|c| c.id).collect();
    let (mut seen, mut queue) = (HashSet::from([b]), VecDeque::from([b]));
    while let Some(id) = queue.pop_front() {
        if ancestors.contains(&id) {
            return Ok(Some(id));
        }
        queue.extend(get(store, id)?.parents.into_iter().filter(|p| seen.insert(*p)));
    }
    Ok(None)
}

/// Puts version `id`'s tiles into `map`: those it changed are replaced,
/// those it lacks removed, the levels it has made where the map lacks
/// them. Tiles only: the map's settings, registry and other dimensions'
/// data stay as they are.
pub fn checkout(store: &dyn VcsStore, id: Id, map: &mut World) -> Result<()> {
    let state = state(store, id)?;
    let remap = Remap::into(&registry(store, get(store, id)?.registry)?, &mut map.registry);
    for (d, dim) in map.dims.iter_mut().enumerate() {
        for level in &mut dim.levels {
            let gone: Vec<TilePos> = level.positions().filter(|p| !state.contains_key(&(d as u8, level.id, p.z, p.x))).collect();
            for p in gone {
                level.remove(p);
            }
        }
    }
    for (&(d, id, z, x), &(kind, print)) in &state {
        let Some(dim) = map.dims.get_mut(d as usize) else { continue };
        let level = match dim.levels.iter().position(|l| l.id == id) {
            Some(i) => &mut dim.levels[i],
            None => {
                dim.levels.push(massif_core::level::Level::new(id, kind.label(), kind));
                dim.levels.last_mut().expect("just pushed")
            }
        };
        let pos = TilePos::new(x, z);
        let have = level.blob(pos).map(|b| Print::of(&b));
        if remap.identity {
            if have != Some(print) {
                level.insert_blob(pos, blob(store, print)?);
            }
        } else {
            let tile = remap.tile(&blob(store, print)?);
            if have != Some(Print::of(&tile)) {
                level.insert_blob(pos, tile);
            }
        }
    }
    Ok(())
}

/// Joins version `theirs` into `ours`: the merge commit, on `ours`'s
/// branch with both as parents, and where both changed the same cells
/// (theirs won there). Tiles only one side changed are that side's.
pub fn merge(store: &dyn VcsStore, ours: Id, theirs: Id, author: &str, message: &str, created: u64) -> Result<(Prepared, Vec<Overlap>)> {
    let base = merge_base(store, ours, theirs)?.ok_or(VcsError::Unrelated)?;
    let (b, o, mut t) = (state(store, base)?, state(store, ours)?, state(store, theirs)?);
    let ours_commit = get(store, ours)?;
    let branch = ours_commit.branch;
    // Theirs, their numbers read as ours: a terrain each added apart stays itself.
    let mut joined_registry = registry(store, ours_commit.registry)?;
    let remap = Remap::into(&registry(store, get(store, theirs)?.registry)?, &mut joined_registry);
    let mut renumbered = HashMap::new();
    if !remap.identity {
        for (key, v) in &mut t {
            if b.get(key).map(|v| v.1) != Some(v.1) {
                let tile = remap.tile(&blob(store, v.1)?);
                v.1 = Print::of(&tile);
                renumbered.insert(v.1, tile);
            }
        }
    }
    let theirs_blob = |p: Print| renumbered.get(&p).cloned().map_or_else(|| blob(store, p), Ok);
    let print = |s: &State, k: &(u8, LevelId, i32, i32)| s.get(k).map(|v| v.1);
    let mut keys: Vec<_> = b.keys().chain(o.keys()).chain(t.keys()).copied().collect();
    keys.sort_unstable();
    keys.dedup();
    let (mut deltas, mut overlaps) = (Vec::new(), Vec::new());
    for k in keys {
        let (pb, po, pt) = (print(&b, &k), print(&o, &k), print(&t, &k));
        if pt == pb || pt == po {
            continue;
        }
        let (dim, level, z, x) = k;
        let kind = t.get(&k).or(o.get(&k)).map_or(LevelKind::Ground, |v| v.0);
        let pos = TilePos::new(x, z);
        let tile = match (po == pb, pb, po, pt) {
            // Only theirs changed it, or one side has no tile: theirs whole.
            (true, ..) | (_, _, None, _) | (_, _, _, None) => {
                if po != pb {
                    overlaps.push(Overlap { dim, level, pos, cells: Vec::new() });
                }
                pt.map(theirs_blob).transpose()?
            }
            (false, base, Some(po), Some(pt)) => {
                let decode = |p: Print, bytes: Result<Blob>| -> Result<Tile> { Tile::decode(&bytes?).map_err(|_| VcsError::Damaged(p)) };
                let base = base.map(|p| decode(p, blob(store, p))).transpose()?;
                let (joined, cells) = live::merge_tile(base.as_ref(), &decode(po, blob(store, po))?, &decode(pt, theirs_blob(pt))?);
                if !cells.is_empty() {
                    overlaps.push(Overlap { dim, level, pos, cells });
                }
                let mut joined = joined;
                joined.compact();
                Some(Blob::from(joined.encode()))
            }
        };
        deltas.push(TileDelta { dim, level, kind, pos, base: po, cells: Vec::new(), tile });
    }
    Ok((of_deltas(vec![ours, theirs], &deltas, &joined_registry, author, message, &branch, created), overlaps))
}

#[cfg(test)]
mod tests;
