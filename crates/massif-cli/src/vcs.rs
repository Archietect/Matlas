//! `vcs`: a map's versions, committed from the file, sent to a server and
//! got from it (see `massif-vcs`).

use crate::{Args, Res};
use massif_core::versions::{Id, now};
use massif_core::world::World;
use massif_vcs::{PgStore, SqliteStore, VcsStore, checkout, commit_map, log, persist, pull, push};
use std::path::Path;

/// The store named by `--server`: a PostgreSQL address, or a shared folder.
fn server(at: &str, map: Id) -> Res<Box<dyn VcsStore>> {
    if at.starts_with("postgres://") || at.starts_with("postgresql://") {
        return Ok(Box::new(PgStore::connect(at, map).map_err(|e| e.to_string())?));
    }
    Ok(Box::new(SqliteStore::open(&Path::new(at).join(map.hex())).map_err(|e| e.to_string())?))
}

pub fn cmd(mut args: Args) -> Res<()> {
    let what = if args.0.is_empty() { String::new() } else { args.0.remove(0) };
    let branch = args.option("--branch")?.unwrap_or_else(|| "main".into());
    let author = args.option("--author")?.or_else(|| std::env::var("USERNAME").or_else(|_| std::env::var("USER")).ok()).unwrap_or_default();
    let message = args.option("--message")?;
    // The variable keeps a password out of the shell's history.
    let at = args.option("--server")?.or_else(|| std::env::var("MASSIF_VCS_SERVER").ok());
    let overwrite = args.flag("--overwrite");
    let [path] = args.positional(["<world.massif>"])?;
    let text = |e: massif_vcs::VcsError| e.to_string();
    let load = || massif_format::load(&path).map_err(|e| e.to_string());
    let save = |world: &World| massif_format::save(world, &path).map(|_| ()).map_err(|e| e.to_string());
    let mut world = load()?;
    let store = SqliteStore::open(&path.with_extension("vcs")).map_err(text)?;
    let head = |store: &dyn VcsStore| -> Res<Option<Id>> { Ok(store.branches().map_err(text)?.into_iter().find(|b| b.name == branch).map(|b| b.head)) };
    // The map's identifier names it on the server: kept in the file.
    let new = world.meta.map_id.is_none();
    let map = world.map_id();
    let world = world.snapshot();
    if new {
        save(&world)?;
    }
    match what.as_str() {
        "commit" => match commit_map(&store, &branch, &world, &author, message.as_deref().unwrap_or(""), now()).map_err(text)? {
            Some(p) => {
                persist(&store, &p).map_err(text)?;
                println!("{} {} tiles", p.commit.id.short(), p.commit.tiles.len());
            }
            None => println!("nothing changed"),
        },
        "log" => {
            if let Some(id) = head(&store)? {
                for c in log(&store, id).map_err(text)? {
                    println!("{} {} tiles  {}  {}", c.id.short(), c.tiles.len(), c.author, c.message);
                }
            }
        }
        "push" | "pull" => {
            let remote = server(at.as_deref().ok_or("--server <postgres://…|folder> or MASSIF_VCS_SERVER")?, map)?;
            if what == "push" {
                println!("{} versions sent", push(&store, remote.as_ref(), &branch).map_err(text)?);
                return Ok(());
            }
            // Pulling writes into the map: nothing of it not committed may be lost.
            let dirty = commit_map(&store, &branch, &world, &author, "", now()).map_err(text)?.is_some();
            if dirty && !overwrite {
                return Err(if head(&store)?.is_some() { "the map has changes not committed: commit them first" } else { "the map was never committed here: commit it first, or --overwrite to take the server's" }.into());
            }
            let Some(pulled) = pull(&store, remote.as_ref(), &branch, &author, now()).map_err(text)? else {
                println!("nothing new");
                return Ok(());
            };
            let mut out = world;
            checkout(&store, pulled.head, &mut out).map_err(text)?;
            save(&out.snapshot())?;
            println!("now at {}", pulled.head.short());
            for o in pulled.overlaps {
                let [x, z] = [o.pos.x * massif_core::TILE_SIZE, o.pos.z * massif_core::TILE_SIZE];
                println!("both changed the land at x {x}, z {z}: the server's kept there");
            }
        }
        _ => return Err("vcs commit|log|push|pull <world.massif>".into()),
    }
    Ok(())
}
