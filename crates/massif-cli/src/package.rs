//! `massif-cli check-package` and `massif-cli package`: the Workshop's
//! packages from the command line (see docs/packages.md).

use crate::{Args, Res};
use massif_core::package::{Id, check_dir};
use massif_packages::{Index, Store, fetch, index_location, running};
use std::path::PathBuf;

/// `check-package <folder>…`: what the community repository's check says.
pub fn cmd_check(args: Args) -> Res<()> {
    if args.0.is_empty() {
        return Err("expected: check-package <folder>…".into());
    }
    let mut failed = 0;
    for dir in &args.0 {
        let rep = check_dir(&PathBuf::from(dir));
        let what = rep.manifest.as_ref().map_or_else(|| dir.clone(), |m| format!("{} {} ({})", m.id, m.version, m.kind.label().to_lowercase()));
        println!("{what}: {}", if rep.errors.is_empty() && rep.manifest.is_some() { "passes" } else { "FAILS" });
        for e in &rep.errors {
            println!("  error: {e}");
        }
        for w in &rep.warnings {
            println!("  warning: {w}");
        }
        failed += usize::from(!rep.passes());
    }
    if failed > 0 { Err(format!("{failed} package(s) fail their check")) } else { Ok(()) }
}

fn read_index(location: &str) -> Res<Index> {
    Index::parse(&fetch::fetch(location, massif_packages::index::MAX_INDEX_BYTES, &mut |_| {})?)
}

/// `package <list|search|install|remove|verify> … --store DIR [--index URL|FILE]`.
pub fn cmd(mut args: Args) -> Res<()> {
    let store = args.option("--store")?.ok_or("--store <folder> is needed: the packages folder to work in")?;
    let location = index_location(&args.option("--index")?.unwrap_or_default());
    let version = args.option("--version")?;
    if args.0.is_empty() {
        return Err("expected: package list|available|install|remove|verify|updates".into());
    }
    let sub = args.0.remove(0);
    let mut store = Store::open(PathBuf::from(store))?;
    for p in &store.problems {
        eprintln!("note: {p}");
    }
    let id = |args: &Args| -> Res<Id> { args.0.first().and_then(|s| Id::parse(s)).ok_or_else(|| "expected a package id, such as massif.christmas-brushes".to_owned()) };
    match sub.as_str() {
        "list" => {
            for e in store.entries() {
                println!("{} {} — {}{}", e.manifest.id, e.record.version, e.manifest.name, if e.is_local() { " (local)" } else { "" });
            }
        }
        "available" => {
            let index = read_index(&location)?;
            let query = args.0.join(" ");
            for p in index.search(&query, None) {
                let v = p.best_for(&running()).map_or("needs a newer Massif".to_owned(), |v| v.version.clone());
                println!("{} {v} — {} [{}]: {}", p.id, p.name, p.kind.label(), p.summary);
            }
        }
        "install" => {
            let index = read_index(&location)?;
            let id = id(&args)?;
            let plan = store.plan(&index, &id, version.as_deref(), &running())?;
            for (i, v) in &plan.steps {
                println!("installing {i} {} ({} KB)", v.version, v.size.div_ceil(1024));
            }
            store.install(&plan, &location, &mut |_| {})?;
            println!("done");
        }
        "updates" => {
            let index = read_index(&location)?;
            for (e, v) in store.updates(&index, &running()) {
                println!("{} {} → {}", e.manifest.id, e.record.version, v.version);
            }
        }
        "remove" => {
            let id = id(&args)?;
            store.remove(&id, None)?;
            println!("removed {id}");
        }
        "verify" => {
            let id = id(&args)?;
            let changed = store.verify(&id)?;
            if changed.is_empty() {
                println!("{id}: every file is as installed");
            } else {
                return Err(format!("{id}: changed since installed: {}", changed.join(", ")));
            }
        }
        other => return Err(format!("unknown package command \"{other}\"")),
    }
    Ok(())
}
