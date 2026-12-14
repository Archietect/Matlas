//! A map's versions: committed from the map as it is, sent to a server
//! store and got from it. All over [`VcsStore`], whatever keeps either.

use crate::{CommitTile, Prepared, Result, VcsError, VcsStore, blob, get, log, merge, persist, prepared, state};
use massif_core::fingerprint::Print;
use massif_core::live::Overlap;
use massif_core::versions::Id;
use massif_core::world::World;
use massif_core::{TilePos, level::Blob};
use std::collections::HashSet;

/// The head of branch `name`.
pub(crate) fn head(store: &dyn VcsStore, name: &str) -> Result<Option<Id>> {
    Ok(store.branches()?.into_iter().find(|b| b.name == name).map(|b| b.head))
}

/// The commit of `map` (cold) as it is over the head of `branch`; `None`
/// when its tiles are that version's.
pub fn commit_map(store: &dyn VcsStore, branch: &str, map: &World, author: &str, message: &str, created: u64) -> Result<Option<Prepared>> {
    let parent = head(store, branch)?;
    let mut was = match parent {
        Some(id) => state(store, id)?,
        None => Default::default(),
    };
    let (mut tiles, mut blobs) = (Vec::new(), Vec::new());
    for (d, dim) in map.dims.iter().enumerate() {
        for level in &dim.levels {
            for (pos, bytes) in level.blobs().ok_or(VcsError::NotFrozen)? {
                let print = Print::of(&bytes);
                let before = was.remove(&(d as u8, level.id, pos.z, pos.x)).map(|v| v.1);
                if before != Some(print) {
                    tiles.push(CommitTile { dim: d as u8, level: level.id, kind: level.kind, pos, before, after: Some(print) });
                    blobs.push((print, bytes));
                }
            }
        }
    }
    // What the version has and the map no longer does.
    tiles.extend(was.into_iter().map(|((dim, level, z, x), (kind, print))| CommitTile { dim, level, kind, pos: TilePos::new(x, z), before: Some(print), after: None }));
    if tiles.is_empty() {
        return Ok(None);
    }
    Ok(Some(prepared(parent.into_iter().collect(), author, message, branch, created, &map.registry, tiles, blobs)))
}

/// Copies version `id` and those it comes from that `to` lacks, oldest
/// first, each with its tiles first: a version there is always whole.
fn copy(from: &dyn VcsStore, to: &dyn VcsStore, id: Id) -> Result<usize> {
    let (mut stack, mut missing, mut seen) = (vec![id], Vec::new(), HashSet::new());
    while let Some(id) = stack.pop() {
        if seen.insert(id) && to.commit(id)?.is_none() {
            let c = get(from, id)?;
            stack.extend(&c.parents);
            missing.push(c);
        }
    }
    // A commit after all its parents among those missing.
    let mut waiting: HashSet<Id> = missing.iter().map(|c| c.id).collect();
    let count = missing.len();
    while !missing.is_empty() {
        let ready = missing.iter().position(|c| c.parents.iter().all(|p| !waiting.contains(p))).unwrap_or(0);
        let c = missing.swap_remove(ready);
        for print in c.tiles.iter().filter_map(|t| t.after).chain([c.registry]) {
            if !to.has_blob(print)? {
                let bytes: Blob = blob(from, print)?;
                to.put_blob(print, &bytes)?;
            }
        }
        waiting.remove(&c.id);
        to.put_commit(&c)?;
    }
    Ok(count)
}

/// Sends branch `name` to `remote`; the versions it did not have. Refused
/// ([`VcsError::Moved`]) if the remote's holds versions this one does not:
/// pull first.
pub fn push(local: &dyn VcsStore, remote: &dyn VcsStore, name: &str) -> Result<usize> {
    let Some(mine) = head(local, name)? else { return Ok(0) };
    let theirs = head(remote, name)?;
    if theirs == Some(mine) {
        return Ok(0);
    }
    if let Some(theirs) = theirs
        && !log(local, mine)?.iter().any(|c| c.id == theirs)
    {
        return Err(VcsError::Moved(name.into()));
    }
    let count = copy(local, remote, mine)?;
    if remote.move_branch(name, theirs, mine)? { Ok(count) } else { Err(VcsError::Moved(name.into())) }
}

/// What [`pull`] brought.
#[derive(Debug, PartialEq)]
pub struct Pulled {
    /// The branch's head now.
    pub head: Id,
    /// Where both changed the same cells and the server's won, when the two
    /// lines had to be merged.
    pub overlaps: Vec<Overlap>,
}

/// Gets branch `name` from `remote`: its new versions, the local branch
/// moved onto them, or merged with them when both went on apart. `None`
/// when the remote has nothing this one lacks.
pub fn pull(local: &dyn VcsStore, remote: &dyn VcsStore, name: &str, author: &str, created: u64) -> Result<Option<Pulled>> {
    let Some(theirs) = head(remote, name)? else { return Ok(None) };
    copy(remote, local, theirs)?;
    let mine = head(local, name)?;
    if let Some(mine) = mine {
        if log(local, mine)?.iter().any(|c| c.id == theirs) {
            return Ok(None);
        }
        if !log(local, theirs)?.iter().any(|c| c.id == mine) {
            let (mut merged, overlaps) = merge(local, mine, theirs, author, "Merge from the server", created)?;
            // The server's line may be named otherwise: the merge goes on ours.
            merged.commit.branch = name.into();
            persist(local, &merged)?;
            return Ok(Some(Pulled { head: merged.commit.id, overlaps }));
        }
    }
    if local.move_branch(name, mine, theirs)? { Ok(Some(Pulled { head: theirs, overlaps: Vec::new() })) } else { Err(VcsError::Moved(name.into())) }
}
