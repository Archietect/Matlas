//! Level of detail, shared by the views that draw the map in 3D (the 3D
//! View and the player's view, the Diorama, the Render's preview), as the
//! Distant Horizons mod does for the game: every block within the view
//! distance (Settings ▸ Graphics), then a column every 2, 4, 8… blocks in
//! rings twice as far each, out to the edge of the map. A ring costs about
//! as much as the one inside it (four times the land, a quarter of the
//! columns), so the whole map stands for little more than the land around
//! the camera.
//!
//! What a view built is kept and only made finer: a tile is built again
//! when it changes, or when the camera comes near enough that it needs more
//! columns, never coarser as the camera goes away (nothing pops back).
//! Loading the whole map (Settings ▸ Graphics ▸ Load) builds every block
//! everywhere, as before.

/// The coarsest level: a column every 64 blocks (2 × 2 a tile).
pub const MAX_LEVEL: u8 = 6;

/// The rings of detail around a point, every block within `full` blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rings {
    /// Where the rings are centred, in blocks (x, z).
    pub at: (f64, f64),
    /// Every block within this distance; `None` every block everywhere (the
    /// whole map loaded).
    pub full: Option<f64>,
}

impl Rings {
    /// The rings of the views' loading (Settings ▸ Graphics ▸ Load) around
    /// `at`.
    pub fn around(at: (f64, f64)) -> Self {
        let load = crate::graphics::loading();
        Self { at, full: (!load.whole).then_some(load.distance as f64) }
    }

    /// The level wanted `d` blocks away: 0 within the view distance, then
    /// one more each time the distance doubles.
    pub fn level_at(&self, d: f64) -> u8 {
        level_at(d, self.full)
    }

    /// The level wanted for the square from `(x0, z0)`, `side` blocks a
    /// side: that of its point nearest the middle of the rings, so that a
    /// square is never coarser anywhere than its nearest part asks.
    pub fn level_of_square(&self, x0: f64, z0: f64, side: f64) -> u8 {
        let dx = (self.at.0 - x0.max(self.at.0.min(x0 + side))).abs();
        let dz = (self.at.1 - z0.max(self.at.1.min(z0 + side))).abs();
        self.level_at(dx.hypot(dz))
    }
}

/// The level wanted `d` blocks away with every block within `full`.
pub fn level_at(d: f64, full: Option<f64>) -> u8 {
    match full {
        Some(full) if d > full && full > 0.0 => ((d / full).log2().ceil() as i64).clamp(0, MAX_LEVEL as i64) as u8,
        _ => 0,
    }
}

/// The coarsest level a grid of `stride` blocks a column can take: a
/// column every 64 blocks at most.
pub fn max_level(stride: i32) -> u8 {
    let mut level = 0;
    while level < MAX_LEVEL && (stride << (level + 1)) <= 64 {
        level += 1;
    }
    level
}

/// Whether a tile built at level `have` serves one wanted at `want`: a
/// finer one always does.
pub fn serves(have: u8, want: u8) -> bool {
    have <= want
}

/// The level to build a tile at that is wanted at `want` and holds `have`
/// already (if anything): the wanted one, or finer when the tile holds
/// finer (built again after a change, it stays as fine as it was).
pub fn to_build(have: Option<u8>, want: u8) -> u8 {
    have.map_or(want, |h| h.min(want))
}

/// The columns of a tile far off, `size` × `size` of them (see
/// [`crate::view3d::far_columns`]): each one's top (NaN: nothing) and its
/// colour (sRGB).
pub struct FarTile {
    pub size: usize,
    pub heights: Vec<f32>,
    pub colours: Vec<[u8; 3]>,
}

impl FarTile {
    /// The tile as a small image seen from above (sRGB, `size` × `size`),
    /// lit by its relief as the Diorama lights its own: transparent where
    /// the map has nothing.
    pub fn image(&self) -> Vec<u8> {
        let n = self.size;
        let step = (128 / n.max(1)) as f32;
        let h = |i: usize, j: usize| self.heights[j.min(n - 1) * n + i.min(n - 1)];
        let mut out = vec![0u8; n * n * 4];
        for j in 0..n {
            for i in 0..n {
                let here = h(i, j);
                if here.is_nan() {
                    continue;
                }
                let at = |v: f32| if v.is_nan() { here } else { v };
                // Light from the north-west, as on the 2D map's relief.
                let dx = at(h(i + 1, j)) - at(h(i.saturating_sub(1), j));
                let dz = at(h(i, j + 1)) - at(h(i, j.saturating_sub(1)));
                let light = (1.0 - (dx + dz) / (4.0 * step)).clamp(0.55, 1.35);
                let c = self.colours[j * n + i];
                let k = (j * n + i) * 4;
                for (o, v) in out[k..k + 3].iter_mut().zip(c) {
                    *o = (v as f32 * light).round().clamp(0.0, 255.0) as u8;
                }
                out[k + 3] = 255;
            }
        }
        out
    }
}

/// Tiles built far off, away from the frames, from a copy of the map: what
/// the Diorama and the Render show beyond the land they build every block
/// of. Dropped, it stops.
pub struct FarJob {
    results: std::sync::mpsc::Receiver<(massif_core::TilePos, FarTile)>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Drop for FarJob {
    fn drop(&mut self) {
        self.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

impl FarJob {
    /// Build `tiles` (nearest first) of the document's dimension, `size` ×
    /// `size` columns each; the frames are woken as they come.
    pub fn start(doc: &crate::doc::Document, tiles: Vec<massif_core::TilePos>, size: usize, ctx: &egui::Context) -> Option<Self> {
        let copy = doc.world.dims[doc.dim].copy_unfrozen();
        let reg = doc.world.registry.clone();
        let (sea, seed, lava) = (doc.world.meta.sea_level as f32, doc.world.meta.seed, doc.world.meta.lava);
        let (tx, rx) = std::sync::mpsc::channel();
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop = cancel.clone();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("massif far tiles".into())
            .spawn(move || {
                use rayon::prelude::*;
                let mut copy = copy;
                let dim = copy.snapshot();
                for part in tiles.chunks(64) {
                    if stop.load(std::sync::atomic::Ordering::Relaxed) {
                        return;
                    }
                    let built: Vec<(massif_core::TilePos, FarTile)> = part
                        .par_iter()
                        .filter_map(|&t| {
                            let (heights, colours) = crate::view3d::far_columns(&dim, &reg, sea, seed, lava, t, size)?;
                            Some((t, FarTile { size, heights, colours }))
                        })
                        .collect();
                    for b in built {
                        if tx.send(b).is_err() {
                            return;
                        }
                    }
                    ctx.request_repaint();
                }
            })
            .ok()?;
        Some(Self { results: rx, cancel })
    }

    /// What it brought since, for `budget` at most; and whether it is done.
    pub fn take(&mut self, budget: std::time::Duration, mut each: impl FnMut(massif_core::TilePos, FarTile)) -> bool {
        let started = std::time::Instant::now();
        while started.elapsed() < budget {
            match self.results.try_recv() {
                Ok((t, f)) => each(t, f),
                Err(std::sync::mpsc::TryRecvError::Empty) => return false,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return true,
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_double_out_to_the_coarsest() {
        let full = Some(1024.0);
        assert_eq!(level_at(0.0, full), 0);
        assert_eq!(level_at(1024.0, full), 0);
        assert_eq!(level_at(1025.0, full), 1);
        assert_eq!(level_at(2048.0, full), 1);
        assert_eq!(level_at(2049.0, full), 2);
        assert_eq!(level_at(8000.0, full), 3);
        assert_eq!(level_at(1e9, full), MAX_LEVEL);
        // The whole map loaded: every block everywhere.
        assert_eq!(level_at(1e9, None), 0);
    }

    #[test]
    fn a_square_takes_the_level_of_its_nearest_point() {
        let rings = Rings { at: (0.0, 0.0), full: Some(512.0) };
        // The camera inside it.
        assert_eq!(rings.level_of_square(-64.0, -64.0, 128.0), 0);
        // Its near side at 1,000 blocks, its far side at 1,128.
        assert_eq!(rings.level_of_square(1000.0, -10.0, 128.0), 1);
        assert_eq!(rings.level_of_square(-1128.0, -10.0, 128.0), 1);
        // Corner nearest at (3000, 3000): 4,243 blocks.
        assert_eq!(rings.level_of_square(3000.0, 3000.0, 128.0), 4);
    }

    #[test]
    fn levels_only_get_finer() {
        assert!(serves(0, 3) && serves(3, 3) && !serves(4, 3));
        assert_eq!(to_build(None, 3), 3);
        assert_eq!(to_build(Some(1), 3), 1);
        assert_eq!(to_build(Some(5), 3), 3);
        assert_eq!(max_level(1), 6);
        assert_eq!(max_level(4), 4);
        assert_eq!(max_level(16), 2);
        assert_eq!(max_level(64), 0);
    }
}
