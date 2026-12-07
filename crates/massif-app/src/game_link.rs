
//! The live link with Minecraft: Massif's mod for Fabric opens Massif on
//! the land around the player, and every change made to the map then shows
//! in the game as it is made, written into the world being played or shown
//! there as a preview.
//!
//! The game and Massif talk through a folder of the game's
//! (`massif-link`). G in the game saves the world, writes
//! `request.massiflink` there and opens Massif on it, or a Massif linked
//! already sees the file change. Massif imports the area as File ▸ Import
//! Minecraft World does, keeping what stands on the ground and lies under
//! it block for block, and exports it at once, untouched, to `base-<seq>`:
//! the land as Massif writes it before any change. Each change of the map
//! is then exported to `sent-<seq>-<n>`, and `sent.json` names it. The game
//! takes only the blocks and biomes that differ from what it was sent
//! before: the changes made in Massif, whatever tool made them, and never
//! what an import and an export round off on their way.
//!
//! Massif also tells the game where it looks (`view.json`, see [`Pov`]):
//! the game shows it as an eye over its land. The game's Undo and Redo step
//! Massif's history (`history.json`, see [`History`]), whose change then
//! goes to the game as any other.

use massif_anvil::{ExportOptions, Target};
use massif_core::world::{DimensionKind, World};
use massif_legacy::minecraft::{Above, McWorld, Options};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// The extension of the file the game writes.
pub const EXTENSION: &str = "massiflink";

/// What the game asks for, each time G is pressed.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Request {
    /// Counted up by the game at each G.
    pub seq: u64,
    /// The world's save folder.
    pub world: PathBuf,
    /// The dimension the player is in: `overworld`, `the_nether` or `the_end`.
    pub dimension: String,
    /// The chunks around the player, `[x0, z0, x1, z1]` inclusive.
    pub area: [i32; 4],
    /// The game's version, as Massif names releases (`26.3`).
    pub version: String,
}

/// What Massif tells the game once a send is written.
#[derive(Serialize)]
struct Sent<'a> {
    seq: u64,
    n: u64,
    base: &'a Path,
    sent: &'a Path,
}

/// Where Massif looks, shown in the game as an eye over its land: above the
/// middle of the 2D map, looking at the block under the pointer, or a 3D
/// view's camera. In blocks, the game's coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pov {
    pub eye: [f64; 3],
    /// The point looked at: the block under the pointer, or what the view
    /// is turned to.
    pub target: [f64; 3],
    /// The blocks the 2D map shows, `[x0, z0, x1, z1]`.
    pub area: Option<[f64; 4]>,
}

/// How often at most where Massif looks goes to the game, and how often it
/// goes all the same: older, the game takes Massif for gone.
const VIEW_EVERY: Duration = Duration::from_millis(100);
const VIEW_ALIVE: Duration = Duration::from_secs(2);

pub fn is_request(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

impl Request {
    pub fn read(file: &Path) -> Result<Request, String> {
        let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }

    pub fn kind(&self) -> DimensionKind {
        match self.dimension.as_str() {
            "the_nether" => DimensionKind::Nether,
            "the_end" => DimensionKind::End,
            _ => DimensionKind::Overworld,
        }
    }

    /// What of the world to import: the area, with what stands on the
    /// ground and lies under it kept block for block, so that it comes back
    /// as it was.
    pub fn import_options(&self, world: &McWorld) -> Options {
        let mut opts = Options::new(world, self.kind());
        opts.area = Some(self.area);
        opts.above = Above::Keep;
        opts.caves = true;
        opts
    }

    /// The export of the imported dimension for the game's version, from the
    /// options of the export dialog (the blocks of the mods read, the
    /// extensions' hooks).
    pub fn export_options(&self, world: &World, base: ExportOptions) -> Result<ExportOptions, String> {
        let target = Target::release(&self.version).ok_or_else(|| tr!("Massif cannot write worlds for Minecraft {version}", version = self.version.clone()).to_owned())?;
        let kind = self.kind();
        let dimension = world.dims.iter().position(|d| d.kind == kind).unwrap_or(0);
        Ok(ExportOptions { dimension, target, overwrite: true, ..base })
    }
}

/// The game Massif is linked with: its request, and the sends made for it.
#[derive(Debug, Clone)]
pub struct Link {
    pub file: PathBuf,
    pub request: Request,
    modified: Option<SystemTime>,
    checked: Instant,
    /// Sends made for this request.
    pub sends: u64,
    /// The map's generation and revision as last sent (or imported): a new
    /// request replaces the map without asking to save it then.
    pub sent: Option<(u64, u64)>,
    /// Its land is being imported: the map that comes in is the game's.
    pub importing: bool,
    /// A send is being exported.
    pub sending: bool,
    /// The revision the map was last seen at, and since when: sent once it
    /// rests.
    pub seen: Option<(u64, Instant)>,
    /// Where Massif looked as last told to the game, and when.
    shown: Option<(Pov, Instant)>,
    /// The steps back the game asked for ([`History`]) as last read, and
    /// when its file was written then.
    back: (i64, Option<SystemTime>),
}

/// The game's Undo and Redo, in `history.json`: how many steps back they
/// asked of Massif's map in all, for the request `seq` (an undo counts one,
/// a redo takes one off).
#[derive(Deserialize)]
struct History {
    seq: u64,
    back: i64,
}

impl Link {
    pub fn new(file: PathBuf, request: Request) -> Link {
        let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        let mut link = Link { file, request, modified, checked: Instant::now(), sends: 0, sent: None, importing: false, sending: false, seen: None, shown: None, back: (0, None) };
        // Asked of a Massif before, opened again on the same request: done then.
        link.history_steps();
        link
    }

    /// The steps of the map's history the game asked for since last read:
    /// as many undos when more than zero, redos when less.
    pub fn history_steps(&mut self) -> i64 {
        let file = self.dir().join("history.json");
        let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        if modified == self.back.1 {
            return 0;
        }
        self.back.1 = modified;
        let Some(asked) = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<History>(&b).ok()).filter(|h| h.seq == self.request.seq) else { return 0 };
        let steps = asked.back - self.back.0;
        self.back.0 = asked.back;
        steps
    }

    fn dir(&self) -> &Path {
        self.file.parent().unwrap_or(Path::new("."))
    }

    /// Where the land is exported as imported, untouched.
    pub fn base(&self) -> PathBuf {
        self.dir().join(format!("base-{}", self.request.seq))
    }

    /// The folder the next send is exported to, and what tells the game
    /// once it is written: `sent.json`, moved into place whole.
    pub fn next_send(&mut self) -> (PathBuf, impl FnOnce() -> std::io::Result<()> + Send + 'static) {
        self.sends += 1;
        let (seq, n, dir, base) = (self.request.seq, self.sends, self.dir().to_owned(), self.base());
        let sent = dir.join(format!("sent-{seq}-{n}"));
        let to = sent.clone();
        let tell = move || {
            let json = serde_json::to_vec_pretty(&Sent { seq, n, base: &base, sent: &to }).map_err(std::io::Error::other)?;
            massif_core::atomic::write(&dir.join("sent.json"), &json, false)
        };
        (sent, tell)
    }

    /// How long until where Massif looks may go to the game again; `None`:
    /// now.
    pub fn view_wait(&self) -> Option<Duration> {
        let since = self.shown?.1.elapsed();
        (since < VIEW_EVERY).then(|| VIEW_EVERY - since)
    }

    /// Tells the game where Massif looks, in `view.json`, when it moved or
    /// to say Massif is still there; how long until it is to be told again.
    pub fn show(&mut self, pov: Pov) -> Duration {
        if let Some((p, at)) = self.shown
            && p == pov
            && at.elapsed() < VIEW_ALIVE
        {
            return VIEW_ALIVE - at.elapsed();
        }
        // shortcut: a write that fails (the game's folder gone) is tried again at the next move, unsaid.
        if let Ok(json) = serde_json::to_vec(&pov) {
            let _ = massif_core::atomic::write(&self.dir().join("view.json"), &json, false);
        }
        self.shown = Some((pov, Instant::now()));
        VIEW_ALIVE
    }

    /// A new request the game wrote since (G pressed again), looked for
    /// once a second.
    pub fn poll(&mut self) -> Option<(PathBuf, Request)> {
        if self.checked.elapsed() < Duration::from_secs(1) {
            return None;
        }
        self.checked = Instant::now();
        let modified = std::fs::metadata(&self.file).and_then(|m| m.modified()).ok();
        if modified == self.modified {
            return None;
        }
        self.modified = modified;
        let request = Request::read(&self.file).ok()?;
        (request.seq != self.request.seq).then(|| (self.file.clone(), request))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_reads_and_a_new_one_is_seen() {
        let dir = std::env::temp_dir().join(format!("massif-link-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("request.massiflink");
        let write = |seq: u64| std::fs::write(&file, format!(r#"{{"seq": {seq}, "world": "C:/saves/New World", "dimension": "the_nether", "area": [-16, -16, 15, 15], "version": "26.3"}}"#)).unwrap();
        write(1);
        assert!(is_request(&file));
        let request = Request::read(&file).unwrap();
        assert_eq!((request.seq, request.kind(), request.area), (1, DimensionKind::Nether, [-16, -16, 15, 15]));
        let mut link = Link::new(file.clone(), request);
        assert_eq!(link.base(), dir.join("base-1"));
        let (sent, tell) = link.next_send();
        assert_eq!(sent, dir.join("sent-1-1"));
        tell().unwrap();
        let told: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("sent.json")).unwrap()).unwrap();
        assert_eq!((told["seq"].as_u64(), told["n"].as_u64()), (Some(1), Some(1)));
        assert_eq!(told["base"].as_str().map(PathBuf::from), Some(dir.join("base-1")));
        // Written again by the game: seen once a second has gone by.
        write(2);
        link.checked -= Duration::from_secs(2);
        link.modified = None;
        assert_eq!(link.poll().map(|(_, r)| r.seq), Some(2));
        // Nothing new: nothing seen.
        link.checked -= Duration::from_secs(2);
        assert_eq!(link.poll(), None);
        // Where Massif looks: written, then not again until it moves and a
        // tenth of a second has gone by.
        let pov = Pov { eye: [-800.5, 300.0, -400.5], target: [-790.5, 70.0, -380.5], area: Some([-1000.0, -600.0, -600.0, -200.0]) };
        assert_eq!(link.view_wait(), None);
        assert_eq!(link.show(pov), VIEW_ALIVE);
        let seen: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("view.json")).unwrap()).unwrap();
        assert_eq!((seen["eye"][1].as_f64(), seen["area"][3].as_f64()), (Some(300.0), Some(-200.0)));
        assert!(link.view_wait().is_some());
        assert!(link.show(pov) < VIEW_ALIVE);
        // The game's Undo and Redo: the steps asked since last read, once.
        let history = |seq: u64, back: i64| std::fs::write(dir.join("history.json"), format!(r#"{{"seq": {seq}, "back": {back}}}"#)).unwrap();
        history(1, 2);
        assert_eq!(link.history_steps(), 2);
        assert_eq!(link.history_steps(), 0);
        history(1, 1);
        link.back.1 = None;
        assert_eq!(link.history_steps(), -1);
        // Another request's, or asked before Massif opened on it again:
        // nothing to do.
        history(7, 5);
        link.back.1 = None;
        assert_eq!(link.history_steps(), 0);
        history(1, 3);
        assert_eq!(Link::new(file.clone(), link.request.clone()).history_steps(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
