//! A map kept in sync with a Minecraft world: what changes in the world
//! comes into the map as it is saved there, without importing it again by
//! hand. Every two seconds Massif reads the table of times at the head of
//! the world's region files (when each chunk was last written); the tiles
//! of the chunks written since are imported again, with the map's own
//! blocks and layers, and put in place of the map's, nothing else touched.
//!
//! Two ways in: **Keep in sync with the world** in File ▸ Import Minecraft
//! World (the world's own region files, as the game saves them), and the
//! link with the game, whose land Massif follows always (`world-<seq>` in
//! the link's folder, which the game writes when **Sync from the world** is
//! on in its G screen: the chunks the players changed, as the server sends
//! them; see `game_link`).

use massif_core::TilePos;
use massif_core::level::Blob;
use massif_core::registry::Registry;
use massif_core::voxel::{ChunkPos, VoxelChunk};
use massif_core::world::World;
use massif_legacy::minecraft::{McWorld, Options, RegionFile, region};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How often the world's region files are read for chunks written.
pub const EVERY: Duration = Duration::from_secs(2);

/// The chunks of a tile, a side.
const TILE_CHUNKS: i32 = massif_core::TILE_SIZE / 16;

/// Chunks' times by region file: when each was last written.
type Times = HashMap<PathBuf, Box<[u32; 1024]>>;

/// A tile imported again: its land (`None`: gone) and its sculpted chunks.
type Tile = (TilePos, Option<Blob>, Vec<(ChunkPos, Arc<VoxelChunk>)>);

/// A world the map follows.
pub struct WorldSync {
    world: McWorld,
    opts: Options,
    /// The map it keeps in sync (its generation).
    pub generation: u64,
    /// Each region file's times as last taken in.
    times: Times,
    checked: Instant,
    /// A sync is being imported.
    pub busy: bool,
}

/// The tiles to import again, away from the frames.
pub struct Resync {
    world: McWorld,
    opts: Options,
    tiles: BTreeSet<TilePos>,
    times: Times,
}

/// The tiles imported again: each one's land (`None`: gone from the world)
/// and sculpted chunks, with the map's registry and what the import added
/// to it.
pub struct Synced {
    pub generation: u64,
    kind: massif_core::world::DimensionKind,
    registry: Registry,
    tiles: Vec<Tile>,
    times: Times,
}

impl WorldSync {
    /// Follows `world` as `opts` imported it into the map `generation`,
    /// from the world as it is now.
    pub fn new(world: McWorld, opts: Options, generation: u64) -> WorldSync {
        let mut sync = WorldSync { world, opts, generation, times: HashMap::new(), checked: Instant::now(), busy: false };
        sync.times = sync.read_times().0;
        sync
    }

    /// The dimension's region files now (the game may have made new ones).
    fn regions(&self) -> Vec<RegionFile> {
        let dim = self.world.dimension(self.opts.dimension);
        match dim.and_then(|d| d.regions.first()).and_then(|r| r.path.parent()) {
            Some(dir) => region::region_files(dir),
            None => Vec::new(),
        }
    }

    /// The times of the region files the area reaches, and the chunks of
    /// the area written since those of `self.times`.
    fn read_times(&self) -> (Times, Vec<(i32, i32)>) {
        let (mut times, mut written) = (HashMap::new(), Vec::new());
        for r in self.regions() {
            if self.opts.area.is_some_and(|[x0, z0, x1, z1]| r.x * 32 + 31 < x0 || r.x * 32 > x1 || r.z * 32 + 31 < z0 || r.z * 32 > z1) {
                continue;
            }
            // Being written by the game: read at the next beat.
            let Ok(now) = region::times(&r.path) else { continue };
            let before = self.times.get(&r.path);
            for (i, t) in now.iter().enumerate() {
                let (x, z) = (r.x * 32 + (i % 32) as i32, r.z * 32 + (i / 32) as i32);
                if *t != before.map_or(0, |b| b[i]) && self.opts.area.is_none_or(|[x0, z0, x1, z1]| (x0..=x1).contains(&x) && (z0..=z1).contains(&z)) {
                    written.push((x, z));
                }
            }
            times.insert(r.path.clone(), now);
        }
        (times, written)
    }

    /// Every [`EVERY`], unless a sync is being imported: the tiles of the
    /// chunks written in the world since the last time, to import again.
    pub fn poll(&mut self) -> Option<Resync> {
        if self.busy || self.checked.elapsed() < EVERY {
            return None;
        }
        self.checked = Instant::now();
        let (times, written) = self.read_times();
        if written.is_empty() {
            self.times = times;
            return None;
        }
        let tiles = written.iter().map(|&(x, z)| TilePos::new(x.div_euclid(TILE_CHUNKS), z.div_euclid(TILE_CHUNKS))).collect();
        let mut world = self.world.clone();
        if let Some(d) = world.dimensions.iter_mut().find(|d| d.kind == self.opts.dimension) {
            d.regions = self.regions();
        }
        Some(Resync { world, opts: self.opts.clone(), tiles, times })
    }

    /// The area grown to `area` (the game's Whole world asked again, with
    /// chunks it had not sent): the chunks it adds are read at the next
    /// beat, as if written since.
    pub fn grow(&mut self, area: [i32; 4]) {
        let Some([x0, z0, x1, z1]) = self.opts.area.replace(area) else { return };
        for r in self.regions() {
            let Some(times) = self.times.get_mut(&r.path) else { continue };
            for (i, t) in times.iter_mut().enumerate() {
                let (x, z) = (r.x * 32 + (i % 32) as i32, r.z * 32 + (i / 32) as i32);
                if !((x0..=x1).contains(&x) && (z0..=z1).contains(&z)) {
                    *t = 0;
                }
            }
        }
    }

    /// A sync put in the map (or not, `None`): the world is read from then
    /// on as it was then.
    pub fn done(&mut self, synced: Option<&Synced>) {
        self.busy = false;
        if let Some(s) = synced {
            self.times.clone_from(&s.times);
        }
    }
}

impl Resync {
    /// Imports each tile again with the map's `registry` (what it adds to
    /// it kept for the next), as much of it as the first import took.
    /// `None` when a chunk could not be read, the game writing it then:
    /// tried again at the next beat.
    pub fn run(self, mut registry: Registry, generation: u64) -> Result<Option<Synced>, String> {
        let mut tiles = Vec::new();
        for pos in &self.tiles {
            let mut area = [pos.x * TILE_CHUNKS, pos.z * TILE_CHUNKS, (pos.x + 1) * TILE_CHUNKS - 1, (pos.z + 1) * TILE_CHUNKS - 1];
            if let Some([x0, z0, x1, z1]) = self.opts.area {
                area = [area[0].max(x0), area[1].max(z0), area[2].min(x1), area[3].min(z1)];
            }
            let opts = Options { area: Some(area), ..self.opts.clone() };
            let (mut world, _, damaged) = match massif_legacy::minecraft::import_with(&self.world, &opts, registry.clone(), None) {
                Ok(done) => done,
                // Nothing left there: the tile goes.
                Err(massif_legacy::ImportError::Unsupported(_)) => {
                    tiles.push((*pos, None, Vec::new()));
                    continue;
                }
                Err(e) => return Err(e.to_string()),
            };
            if damaged > 0 {
                return Ok(None);
            }
            let Some(dim) = world.dims.first_mut() else { continue };
            let blob = dim.ground_mut().blob(*pos);
            let voxels = dim.voxels.in_tile(*pos).map(|(p, _)| p).collect::<Vec<_>>().into_iter().filter_map(|p| Some((p, dim.voxels.get_shared(p)?))).collect();
            tiles.push((*pos, blob, voxels));
            registry = world.registry;
        }
        Ok(Some(Synced { generation, kind: self.opts.dimension, registry, tiles, times: self.times }))
    }
}

impl Synced {
    /// Puts the tiles in the map's dimension of the world's, in place of its own,
    /// with the blocks and layers the import added. Not a step to undo:
    /// the world changed, not the map, and undoing what was made in Massif
    /// does not take back what the players built.
    // shortcut: an undo of a change of the map's settings made before a sync gives back a registry without what the sync added; keep the registry out of the settings' steps if syncs and settings meet.
    /// Returns the tiles that changed: a chunk the game sent again as it was
    /// (its state alone changed, or it was only loaded) changes none.
    pub fn apply(self, map: &mut World) -> usize {
        let Some(d) = map.dims.iter_mut().find(|d| d.kind == self.kind) else { return 0 };
        let mut changed = 0;
        for (pos, blob, voxels) in self.tiles {
            let same = d.ground_mut().blob(pos) == blob && {
                let mut had: Vec<(ChunkPos, &VoxelChunk)> = d.voxels.in_tile(pos).collect();
                had.sort_by_key(|(p, _)| *p);
                let mut now: Vec<(ChunkPos, &VoxelChunk)> = voxels.iter().map(|(p, v)| (*p, &**v)).collect();
                now.sort_by_key(|(p, _)| *p);
                had == now
            };
            if same {
                continue;
            }
            changed += 1;
            match blob {
                Some(blob) => d.ground_mut().insert_blob(pos, blob),
                None => {
                    d.ground_mut().remove(pos);
                }
            }
            for p in d.voxels.in_tile(pos).map(|(p, _)| p).collect::<Vec<_>>() {
                d.voxels.remove(p);
            }
            for (p, v) in voxels {
                d.voxels.insert(p, v);
            }
        }
        if changed > 0 {
            map.registry = self.registry;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use massif_anvil::{ExportOptions, Progress};
    use massif_core::ops::{Surface, height_at};

    #[test]
    fn the_tiles_written_in_the_world_come_into_the_map_with_its_own_blocks() {
        use massif_core::generate::{GenParams, generate};
        let tmp = |name: &str| {
            let d = std::env::temp_dir().join(format!("massif-sync-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            d
        };
        let (a, b) = (tmp("a"), tmp("b"));
        // A map with grass and trees (kept in sculpted chunks), exported as the world.
        let mut map = generate(&GenParams { tiles_x: 2, tiles_z: 2, seed: 11, ..GenParams::default() });
        let grass = map.registry.cover_by_name("Grass").unwrap();
        let oaks = massif_core::treepack::TreeKind::BigOak.install(&mut map.registry);
        let positions: Vec<TilePos> = map.dims[0].ground().positions().collect();
        for p in &positions {
            let t = map.dims[0].ground_mut().tile_mut(*p).unwrap();
            (0..massif_core::TILE_AREA).for_each(|i| {
                t.cover.set(i, grass);
                t.objects.set(i, oaks);
            });
        }
        massif_anvil::export(&map.snapshot(), &a, &ExportOptions::default(), &Progress::default()).unwrap();
        let world = massif_legacy::minecraft::scan(std::slice::from_ref(&a)).unwrap();
        let opts = Options::new(&world, massif_core::world::DimensionKind::Overworld);
        let (mut imported, _) = massif_legacy::minecraft::import(&world, &opts, None).unwrap();
        let mut sync = WorldSync::new(world, opts.clone(), 1);
        sync.checked -= EVERY;
        assert!(sync.poll().is_none(), "nothing written since");

        // One tile raised in the world: its chunks written again, the others as they were.
        let (raised, kept) = (positions[0], positions[3]);
        let at = |p: TilePos| (p.x * 128 + 64, p.z * 128 + 64);
        let height = |w: &World, p: TilePos| height_at(&w.dims[0], 0, at(p).0, at(p).1, Surface::Top).map(massif_core::compose::block_top);
        let kept_before = height(&imported, kept);
        (0..massif_core::TILE_AREA).for_each(|i| map.dims[0].ground_mut().tile_mut(raised).unwrap().top.set(i, 90.0));
        massif_anvil::export(&map.snapshot(), &b, &ExportOptions::default(), &Progress::default()).unwrap();
        for r in region::region_files(&a.join("region")) {
            let old = region::times(&r.path).unwrap();
            let mut bytes = std::fs::read(b.join("region").join(r.path.file_name().unwrap())).unwrap();
            for (i, t) in old.iter().enumerate() {
                let (x, z) = (r.x * 32 + (i % 32) as i32, r.z * 32 + (i / 32) as i32);
                let t = if TilePos::new(x.div_euclid(TILE_CHUNKS), z.div_euclid(TILE_CHUNKS)) == raised { t + 10 } else { *t };
                bytes[4096 + i * 4..4100 + i * 4].copy_from_slice(&t.to_be_bytes());
            }
            std::fs::write(&r.path, bytes).unwrap();
        }
        sync.checked -= EVERY;
        let resync = sync.poll().expect("the tile written");
        assert_eq!(resync.tiles, BTreeSet::from([raised]));
        let synced = resync.run(imported.registry.clone(), 1).unwrap().expect("every chunk read");
        sync.done(Some(&synced));
        let (terrains, covers) = (imported.registry.terrains.len(), imported.registry.covers.len());
        assert_eq!(synced.apply(&mut imported), 1);
        // Its terrains, its covers and the blocks of its trees taken again, not made anew.
        assert_eq!((imported.registry.terrains.len(), imported.registry.covers.len()), (terrains, covers));
        let now = height(&imported, raised).unwrap();
        assert!((89..=91).contains(&now), "the raised tile is at {now}");
        assert_eq!(height(&imported, kept), kept_before);
        sync.checked -= EVERY;
        assert!(sync.poll().is_none(), "taken in");

        // The raised tile's chunks saved again as they are, as the game does with chunks it only loaded: read, and nothing changed.
        for r in region::region_files(&a.join("region")) {
            let mut bytes = std::fs::read(&r.path).unwrap();
            for i in 0..1024 {
                let (x, z) = (r.x * 32 + (i % 32) as i32, r.z * 32 + (i / 32) as i32);
                let t = u32::from_be_bytes(bytes[4096 + i * 4..4100 + i * 4].try_into().unwrap());
                if t != 0 && TilePos::new(x.div_euclid(TILE_CHUNKS), z.div_euclid(TILE_CHUNKS)) == raised {
                    bytes[4096 + i * 4..4100 + i * 4].copy_from_slice(&(t + 20).to_be_bytes());
                }
            }
            std::fs::write(&r.path, bytes).unwrap();
        }
        sync.checked -= EVERY;
        let resync = sync.poll().expect("the tile saved again");
        assert_eq!(resync.tiles, BTreeSet::from([raised]));
        let synced = resync.run(imported.registry.clone(), 1).unwrap().expect("every chunk read");
        assert_eq!(synced.apply(&mut imported), 0, "a tile saved as it was changes nothing");

        // Followed on the raised tile alone, then on all four, as when the
        // game's Whole world adds chunks: the three added come in, though
        // written before.
        let world = massif_legacy::minecraft::scan(std::slice::from_ref(&a)).unwrap();
        let tile = |p: TilePos| [p.x * TILE_CHUNKS, p.z * TILE_CHUNKS, (p.x + 1) * TILE_CHUNKS - 1, (p.z + 1) * TILE_CHUNKS - 1];
        let mut part = WorldSync::new(world, Options { area: Some(tile(raised)), ..opts.clone() }, 1);
        let all = positions.iter().map(|&p| tile(p)).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap();
        part.grow(all);
        part.checked -= EVERY;
        let added = part.poll().expect("the chunks added");
        assert_eq!(added.tiles, positions.iter().copied().filter(|&p| p != raised).collect());
        let _ = (std::fs::remove_dir_all(&a), std::fs::remove_dir_all(&b));
    }
}
