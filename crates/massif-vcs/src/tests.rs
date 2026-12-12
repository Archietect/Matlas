use super::*;
use massif_core::world::WorldMeta;

/// A store in a folder of its own, removed after.
struct Temp(std::path::PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("massif-vcs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Temp(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn map() -> World {
    let mut w = World::new(WorldMeta::default());
    for x in 0..2 {
        w.dims[0].ground_mut().insert(TilePos::new(x, 0), Tile::ground(64.0, 1, massif_core::tile::NO_FLUID));
    }
    w.snapshot()
}

fn raise(w: &World, pos: TilePos, (x0, x1): (usize, usize), h: f32) -> World {
    let mut w = w.clone();
    let tile = w.dims[0].ground_mut().tile_mut(pos).unwrap();
    for z in 0..4 {
        for x in x0..x1 {
            tile.top.set(z * 128 + x, h);
        }
    }
    w.snapshot()
}

fn top(w: &World, pos: TilePos, x: usize) -> f32 {
    w.dims[0].ground().view(pos).unwrap().top.get(x)
}

fn commit(store: &dyn VcsStore, parent: Option<Id>, before: &World, after: &World, branch: &str, at: u64) -> Id {
    let p = prepare(parent, before, after, "ana", "edit", branch, at).unwrap().expect("something changed");
    persist(store, &p).unwrap();
    p.commit.id
}

/// Commits kept, read back once the store is opened again: a version's
/// tiles put back into a blank map make it again; its log goes back to
/// the first.
#[test]
fn commits_keep_and_check_out() {
    let dir = Temp::new("keep");
    let empty = World::new(WorldMeta::default()).snapshot();
    let first = map();
    let second = raise(&first, TilePos::new(0, 0), (0, 8), 80.0);
    let (c1, c2) = {
        let store = SqliteStore::open(&dir.0).unwrap();
        let c1 = commit(&store, None, &empty, &first, "main", 1);
        assert!(prepare(Some(c1), &first, &first, "ana", "nothing", "main", 2).unwrap().is_none());
        (c1, commit(&store, Some(c1), &first, &second, "main", 2))
    };
    let store = SqliteStore::open(&dir.0).unwrap();
    assert_eq!(store.branches().unwrap(), vec![Branch { name: "main".into(), head: c2 }]);
    let c = store.commit(c2).unwrap().unwrap();
    assert_eq!((c.parents.clone(), c.tiles.len()), (vec![c1], 1));
    assert_eq!(c, Commit::new(vec![c1], "ana", "edit", "main", 2, c.tiles.clone()), "the id follows from the content");
    assert_eq!(log(&store, c2).unwrap().iter().map(|c| c.id).collect::<Vec<_>>(), vec![c2, c1]);
    let mut out = World::new(WorldMeta::default());
    checkout(&store, c2, &mut out).unwrap();
    assert_eq!(live::diff(&second, &out.snapshot()).unwrap(), vec![]);
    checkout(&store, c1, &mut out).unwrap();
    assert_eq!(live::diff(&first, &out.snapshot()).unwrap(), vec![]);
    // A branch that moved meanwhile refuses a commit made on its old head.
    let stale = prepare(Some(c1), &first, &raise(&first, TilePos::new(1, 0), (0, 4), 70.0), "bo", "late", "main", 3).unwrap().unwrap();
    assert!(matches!(persist(&store, &stale), Err(VcsError::Moved(_))));
    assert_eq!(store.branches().unwrap()[0].head, c2);
}

/// Two branches changing the same tile join cell by cell: what only one
/// changed is kept, the cell both changed goes to the branch merged, and
/// the merge says where.
#[test]
fn branches_merge_by_cell() {
    let dir = Temp::new("merge");
    let store = SqliteStore::open(&dir.0).unwrap();
    let empty = World::new(WorldMeta::default()).snapshot();
    let base = map();
    let c0 = commit(&store, None, &empty, &base, "main", 1);
    assert!(store.move_branch("rivers", None, c0).unwrap());
    let p = TilePos::new(0, 0);
    let ours = raise(&base, p, (0, 8), 80.0);
    let theirs = raise(&raise(&base, p, (4, 12), 90.0), TilePos::new(1, 0), (0, 4), 70.0);
    let co = commit(&store, Some(c0), &base, &ours, "main", 2);
    let ct = commit(&store, Some(c0), &base, &theirs, "rivers", 3);
    assert_eq!(merge_base(&store, co, ct).unwrap(), Some(c0));
    let (merged, overlaps) = merge(&store, co, ct, "ana", "rivers in", 4).unwrap();
    assert_eq!(merged.commit.parents, vec![co, ct]);
    assert_eq!(overlaps, vec![Overlap { dim: 0, level: base.dims[0].ground().id, pos: p, cells: vec![1] }]);
    persist(&store, &merged).unwrap();
    let mut out = World::new(WorldMeta::default());
    checkout(&store, merged.commit.id, &mut out).unwrap();
    assert_eq!((top(&out, p, 0), top(&out, p, 5), top(&out, p, 10), top(&out, TilePos::new(1, 0), 1)), (80.0, 90.0, 90.0, 70.0));
    assert!(matches!(merge(&store, co, Id::random(), "ana", "x", 5), Err(VcsError::Missing(_))));
}

/// The writer keeps commits in order from its thread; a tile damaged on
/// disk is refused when read.
#[test]
fn the_writer_keeps_in_the_background_and_damage_is_seen() {
    let dir = Temp::new("writer");
    let writer = Writer::spawn(dir.0.clone()).unwrap();
    let empty = World::new(WorldMeta::default()).snapshot();
    let first = map();
    let p1 = prepare(None, &empty, &first, "ana", "first", "main", 1).unwrap().unwrap();
    let second = raise(&first, TilePos::new(0, 0), (0, 128), 99.0);
    let p2 = prepare(Some(p1.commit.id), &first, &second, "ana", "second", "main", 2).unwrap().unwrap();
    let (id2, print) = (p2.commit.id, p2.blobs[0].0);
    writer.keep(p1);
    writer.keep(p2);
    writer.flush();
    assert!(writer.kept.try_iter().all(|(_, r)| r.is_ok()));
    let store = SqliteStore::open(&dir.0).unwrap();
    assert_eq!(store.branches().unwrap()[0].head, id2);
    let hex = print.hex();
    let file = dir.0.join("blobs").join(&hex[..2]).join(&hex);
    let mut bytes = std::fs::read(&file).unwrap();
    bytes[0] ^= 1;
    std::fs::write(&file, bytes).unwrap();
    assert!(matches!(store.blob(print), Err(VcsError::Damaged(_))));
    assert!(matches!(checkout(&store, id2, &mut World::new(WorldMeta::default())), Err(VcsError::Damaged(_))));
}
