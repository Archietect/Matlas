//! The versions of a map on a PostgreSQL server, one schema a map, the same
//! records as [`crate::SqliteStore`] with the tiles in a table of their own.

use crate::sqlite::{err, id, kind_name, kind_of, print};
use crate::{Branch, Commit, CommitTile, Result, VcsError, VcsStore};
use massif_core::TilePos;
use massif_core::fingerprint::Print;
use massif_core::level::{Blob, LevelId};
use massif_core::versions::Id;
use postgres::Client;
use std::cell::RefCell;

/// The schema's steps, in order.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/postgres/0001_init.sql")];

pub struct PgStore {
    db: RefCell<Client>,
}

impl PgStore {
    /// The store of map `map` on the server at `url`
    /// (`postgres://user:password@host/database`, `sslmode=require` to
    /// refuse a connection in the clear), made if need be.
    pub fn connect(url: &str, map: Id) -> Result<PgStore> {
        let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        let tls = rustls::ClientConfig::builder_with_provider(rustls::crypto::ring::default_provider().into())
            .with_safe_default_protocol_versions()
            .map_err(err)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        // The error is not shown whole: it may hold the address with its password.
        let mut db = Client::connect(url, tokio_postgres_rustls::MakeRustlsConnect::new(tls)).map_err(|e| VcsError::Store(format!("cannot reach the server: {}", e.code().map_or_else(|| "no connection".into(), |c| c.code().to_owned()))))?;
        let schema = format!("massif_{}", map.hex());
        let mut tx = db.transaction().map_err(err)?;
        // Two connecting at once: one lays the tables, the other waits.
        tx.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&schema]).map_err(err)?;
        tx.batch_execute(&format!("CREATE SCHEMA IF NOT EXISTS {schema}; SET search_path TO {schema}; CREATE TABLE IF NOT EXISTS migrations (n INTEGER PRIMARY KEY);")).map_err(err)?;
        let done: i64 = tx.query_one("SELECT count(*) FROM migrations", &[]).map_err(err)?.get(0);
        for (i, step) in MIGRATIONS.iter().enumerate().skip(done as usize) {
            tx.batch_execute(step).map_err(err)?;
            tx.execute("INSERT INTO migrations (n) VALUES ($1)", &[&(i as i32 + 1)]).map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(PgStore { db: RefCell::new(db) })
    }
}

impl VcsStore for PgStore {
    fn put_blob(&self, p: Print, bytes: &[u8]) -> Result<()> {
        self.db.borrow_mut().execute("INSERT INTO blobs (hash, data) VALUES ($1, $2) ON CONFLICT DO NOTHING", &[&&p.0[..], &bytes]).map_err(err)?;
        Ok(())
    }

    fn blob(&self, p: Print) -> Result<Option<Blob>> {
        let row = self.db.borrow_mut().query_opt("SELECT data FROM blobs WHERE hash = $1", &[&&p.0[..]]).map_err(err)?;
        match row.map(|r| r.get::<_, Vec<u8>>(0)) {
            Some(bytes) if Print::of(&bytes) == p => Ok(Some(Blob::from(bytes))),
            Some(_) => Err(VcsError::Damaged(p)),
            None => Ok(None),
        }
    }

    fn has_blob(&self, p: Print) -> Result<bool> {
        Ok(self.db.borrow_mut().query_opt("SELECT 1 FROM blobs WHERE hash = $1", &[&&p.0[..]]).map_err(err)?.is_some())
    }

    fn put_commit(&self, c: &Commit) -> Result<()> {
        let mut db = self.db.borrow_mut();
        let mut tx = db.transaction().map_err(err)?;
        if tx.execute("INSERT INTO commits (id, author, message, branch, created, registry) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT DO NOTHING", &[&&c.id.0[..], &c.author, &c.message, &c.branch, &(c.created as i64), &&c.registry.0[..]]).map_err(err)? == 0 {
            return Ok(());
        }
        for (ord, p) in c.parents.iter().enumerate() {
            tx.execute("INSERT INTO commit_parents (commit_id, ord, parent_id) VALUES ($1, $2, $3)", &[&&c.id.0[..], &(ord as i32), &&p.0[..]]).map_err(err)?;
        }
        let insert = tx.prepare("INSERT INTO commit_tiles (commit_id, dim, level, kind, x, z, before_hash, after_hash) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)").map_err(err)?;
        for t in &c.tiles {
            tx.execute(&insert, &[&&c.id.0[..], &i32::from(t.dim), &i64::from(t.level.0), &kind_name(t.kind), &t.pos.x, &t.pos.z, &t.before.map(|p| p.0.to_vec()), &t.after.map(|p| p.0.to_vec())]).map_err(err)?;
        }
        tx.commit().map_err(err)
    }

    fn commit(&self, cid: Id) -> Result<Option<Commit>> {
        let mut db = self.db.borrow_mut();
        let Some(row) = db.query_opt("SELECT author, message, branch, created, registry FROM commits WHERE id = $1", &[&&cid.0[..]]).map_err(err)? else { return Ok(None) };
        let parents = db.query("SELECT parent_id FROM commit_parents WHERE commit_id = $1 ORDER BY ord", &[&&cid.0[..]]).map_err(err)?.iter().map(|r| id(r.get(0))).collect::<Result<Vec<_>>>()?;
        let mut tiles = Vec::new();
        for r in db.query("SELECT dim, level, kind, x, z, before_hash, after_hash FROM commit_tiles WHERE commit_id = $1 ORDER BY dim, level, z, x", &[&&cid.0[..]]).map_err(err)? {
            let (dim, level): (i32, i64) = (r.get(0), r.get(1));
            tiles.push(CommitTile { dim: dim as u8, level: LevelId(level as u32), kind: kind_of(r.get(2))?, pos: TilePos::new(r.get(3), r.get(4)), before: print(r.get(5))?, after: print(r.get(6))? });
        }
        let created: i64 = row.get(3);
        Ok(Some(Commit { id: cid, parents, author: row.get(0), message: row.get(1), branch: row.get(2), created: created as u64, registry: Print(id(row.get(4))?.0), tiles }))
    }

    fn branches(&self) -> Result<Vec<Branch>> {
        let rows = self.db.borrow_mut().query("SELECT name, head FROM branches ORDER BY name", &[]).map_err(err)?;
        rows.iter().map(|r| Ok(Branch { name: r.get(0), head: id(r.get(1))? })).collect()
    }

    fn move_branch(&self, name: &str, from: Option<Id>, to: Id) -> Result<bool> {
        let mut db = self.db.borrow_mut();
        let moved = match from {
            Some(from) => db.execute("UPDATE branches SET head = $1 WHERE name = $2 AND head = $3", &[&&to.0[..], &name, &&from.0[..]]),
            None => db.execute("INSERT INTO branches (name, head) VALUES ($1, $2) ON CONFLICT DO NOTHING", &[&name, &&to.0[..]]),
        };
        Ok(moved.map_err(err)? == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SqliteStore, commit_map, persist, pull, push};
    use massif_core::tile::Tile;
    use massif_core::world::{World, WorldMeta};

    /// Against the server named by `MASSIF_PG_URL`; without one, nothing
    /// to check.
    #[test]
    fn push_and_pull_through_postgres() {
        let Ok(url) = std::env::var("MASSIF_PG_URL") else { return };
        let map_id = Id::random();
        let server = PgStore::connect(&url, map_id).unwrap();
        let dir = std::env::temp_dir().join(format!("massif-vcs-pg-{}", std::process::id()));
        let (a, b) = (SqliteStore::open(&dir.join("a")).unwrap(), SqliteStore::open(&dir.join("b")).unwrap());
        let mut map = World::new(WorldMeta::default());
        map.dims[0].ground_mut().insert(TilePos::new(-1, 0), Tile::ground(64.0, 1, massif_core::tile::NO_FLUID));
        let map = map.snapshot();
        persist(&a, &commit_map(&a, "main", &map, "ana", "first", 1).unwrap().unwrap()).unwrap();
        assert_eq!(push(&a, &server, "main").unwrap(), 1);
        // Another connection, the schema there already.
        let again = PgStore::connect(&url, map_id).unwrap();
        let pulled = pull(&b, &again, "main", "bo", 2).unwrap().unwrap();
        assert_eq!(b.commit(pulled.head).unwrap(), a.commit(pulled.head).unwrap());
        assert_eq!(again.commit(pulled.head).unwrap(), a.commit(pulled.head).unwrap());
        assert!(!again.move_branch("main", Some(Id::random()), pulled.head).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
