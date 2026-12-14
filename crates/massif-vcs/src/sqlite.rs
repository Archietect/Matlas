//! The versions of a map on this computer: the records in SQLite
//! (`vcs.sqlite`), the tiles as files, `blobs/<first two digits>/<print>`,
//! each written under another name and moved into place.

use crate::{Branch, Commit, CommitTile, Result, VcsError, VcsStore};
use massif_core::TilePos;
use massif_core::fingerprint::Print;
use massif_core::level::{Blob, LevelId, LevelKind};
use massif_core::versions::Id;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::{Path, PathBuf};

/// The schema's steps, in order: `PRAGMA user_version` says how many ran.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/sqlite/0001_init.sql")];

pub struct SqliteStore {
    db: Connection,
    dir: PathBuf,
}

pub(crate) fn err(e: impl std::fmt::Display) -> VcsError {
    VcsError::Store(e.to_string())
}

pub(crate) fn id(bytes: Vec<u8>) -> Result<Id> {
    Ok(Id(bytes.try_into().map_err(|_| err("an identifier is not 16 bytes"))?))
}

pub(crate) fn print(bytes: Option<Vec<u8>>) -> Result<Option<Print>> {
    bytes.map(|b| id(b).map(|i| Print(i.0))).transpose()
}

pub(crate) fn kind_name(k: LevelKind) -> &'static str {
    match k {
        LevelKind::Ground => "ground",
        LevelKind::Solid => "solid",
        LevelKind::Carve => "carve",
    }
}

pub(crate) fn kind_of(s: &str) -> Result<LevelKind> {
    match s {
        "ground" => Ok(LevelKind::Ground),
        "solid" => Ok(LevelKind::Solid),
        "carve" => Ok(LevelKind::Carve),
        _ => Err(err(format!("unknown level kind {s:?}"))),
    }
}

impl SqliteStore {
    /// The store in folder `dir`, made if need be, its schema brought up
    /// to date. Several may be open on the same folder (one per thread).
    pub fn open(dir: &Path) -> Result<SqliteStore> {
        std::fs::create_dir_all(dir.join("blobs")).map_err(err)?;
        let db = Connection::open(dir.join("vcs.sqlite")).map_err(err)?;
        db.busy_timeout(std::time::Duration::from_secs(10)).map_err(err)?;
        db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;").map_err(err)?;
        let done = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).map_err(err)? as usize;
        for (i, step) in MIGRATIONS.iter().enumerate().skip(done) {
            db.execute_batch(&format!("BEGIN; {step} PRAGMA user_version = {}; COMMIT;", i + 1)).map_err(err)?;
        }
        Ok(SqliteStore { db, dir: dir.to_owned() })
    }

    fn blob_path(&self, print: Print) -> PathBuf {
        let hex = print.hex();
        self.dir.join("blobs").join(&hex[..2]).join(hex)
    }
}

impl VcsStore for SqliteStore {
    fn put_blob(&self, print: Print, bytes: &[u8]) -> Result<()> {
        let path = self.blob_path(print);
        std::fs::create_dir_all(path.parent().expect("in blobs/")).map_err(err)?;
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        std::fs::write(&tmp, bytes).map_err(err)?;
        std::fs::rename(&tmp, &path).map_err(err)
    }

    fn blob(&self, print: Print) -> Result<Option<Blob>> {
        match std::fs::read(self.blob_path(print)) {
            Ok(bytes) if Print::of(&bytes) == print => Ok(Some(Blob::from(bytes))),
            Ok(_) => Err(VcsError::Damaged(print)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(err(e)),
        }
    }

    fn has_blob(&self, print: Print) -> Result<bool> {
        Ok(self.blob_path(print).is_file())
    }

    fn put_commit(&self, c: &Commit) -> Result<()> {
        let tx = self.db.unchecked_transaction().map_err(err)?;
        // The same id is the same commit: kept once.
        if tx.execute("INSERT OR IGNORE INTO commits (id, author, message, branch, created, registry) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![&c.id.0[..], c.author, c.message, c.branch, c.created as i64, &c.registry.0[..]]).map_err(err)? == 0 {
            return Ok(());
        }
        for (ord, p) in c.parents.iter().enumerate() {
            tx.execute("INSERT INTO commit_parents (commit_id, ord, parent_id) VALUES (?1, ?2, ?3)", params![&c.id.0[..], ord as i64, &p.0[..]]).map_err(err)?;
        }
        let mut insert = tx.prepare("INSERT INTO commit_tiles (commit_id, dim, level, kind, x, z, before_hash, after_hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)").map_err(err)?;
        for t in &c.tiles {
            insert.execute(params![&c.id.0[..], t.dim, t.level.0, kind_name(t.kind), t.pos.x, t.pos.z, t.before.map(|p| p.0.to_vec()), t.after.map(|p| p.0.to_vec())]).map_err(err)?;
        }
        drop(insert);
        tx.commit().map_err(err)
    }

    fn commit(&self, cid: Id) -> Result<Option<Commit>> {
        let Some((author, message, branch, created, registry)) = self
            .db
            .query_row("SELECT author, message, branch, created, registry FROM commits WHERE id = ?1", [&cid.0[..]], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, Vec<u8>>(4)?)))
            .optional()
            .map_err(err)?
        else {
            return Ok(None);
        };
        let mut q = self.db.prepare_cached("SELECT parent_id FROM commit_parents WHERE commit_id = ?1 ORDER BY ord").map_err(err)?;
        let parents = q.query_map([&cid.0[..]], |r| r.get::<_, Vec<u8>>(0)).map_err(err)?.map(|r| id(r.map_err(err)?)).collect::<Result<Vec<_>>>()?;
        let mut q = self.db.prepare_cached("SELECT dim, level, kind, x, z, before_hash, after_hash FROM commit_tiles WHERE commit_id = ?1 ORDER BY dim, level, z, x").map_err(err)?;
        let rows = q.query_map([&cid.0[..]], |r| Ok((r.get::<_, u8>(0)?, r.get::<_, u32>(1)?, r.get::<_, String>(2)?, r.get::<_, i32>(3)?, r.get::<_, i32>(4)?, r.get::<_, Option<Vec<u8>>>(5)?, r.get::<_, Option<Vec<u8>>>(6)?))).map_err(err)?;
        let mut tiles = Vec::new();
        for row in rows {
            let (dim, level, kind, x, z, before, after) = row.map_err(err)?;
            tiles.push(CommitTile { dim, level: LevelId(level), kind: kind_of(&kind)?, pos: TilePos::new(x, z), before: print(before)?, after: print(after)? });
        }
        Ok(Some(Commit { id: cid, parents, author, message, branch, created: created as u64, registry: Print(id(registry)?.0), tiles }))
    }

    fn branches(&self) -> Result<Vec<Branch>> {
        let mut q = self.db.prepare("SELECT name, head FROM branches ORDER BY name").map_err(err)?;
        let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))).map_err(err)?;
        rows.map(|r| {
            let (name, head) = r.map_err(err)?;
            Ok(Branch { name, head: id(head)? })
        })
        .collect()
    }

    fn move_branch(&self, name: &str, from: Option<Id>, to: Id) -> Result<bool> {
        let moved = match from {
            Some(from) => self.db.execute("UPDATE branches SET head = ?1 WHERE name = ?2 AND head = ?3", params![&to.0[..], name, &from.0[..]]),
            None => self.db.execute("INSERT OR IGNORE INTO branches (name, head) VALUES (?1, ?2)", params![name, &to.0[..]]),
        };
        Ok(moved.map_err(err)? == 1)
    }
}
