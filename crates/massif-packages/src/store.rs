//! The packages installed: `<root>/<id>/<version>/`, the package unpacked,
//! and `<root>/installed.json`, what is installed and from where.
//!
//! A package being installed is unpacked into `<root>/.partial/` and moved
//! into place in one rename once all of it is checked; `installed.json` is
//! written whole or not at all. A folder that no entry names (a crash in
//! between, a version replaced) is removed the next time the store opens.
//! Packages put by hand under `<root>/<id>/dev/` are listed as local ones,
//! for creators testing theirs.

use crate::fetch;
use crate::index::{Index, IndexVersion};
use massif_core::package::{self, Id, Kind, Manifest, Permission, check_dir, satisfies};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const INSTALLED: &str = "installed.json";
const PARTIAL: &str = ".partial";
/// The folder of a package put there by hand.
pub const DEV: &str = "dev";

/// Where a package came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    /// From the index, its zip's location and SHA-256.
    Index { url: String, sha256: String },
    /// Put by hand in `<id>/dev/`.
    Local,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub version: String,
    pub origin: Origin,
    /// What the user agreed it may do.
    #[serde(default)]
    pub permissions: Vec<Permission>,
    /// When, in seconds since 1970.
    #[serde(default)]
    pub installed: u64,
    /// Each file's BLAKE3, to find a file changed since.
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Installed {
    format: u32,
    packages: BTreeMap<Id, Record>,
}

/// A package installed.
#[derive(Debug, Clone)]
pub struct Entry {
    pub manifest: Manifest,
    pub dir: PathBuf,
    pub record: Record,
}

impl Entry {
    pub fn is_local(&self) -> bool {
        self.record.origin == Origin::Local
    }
}

/// What to install, in order: dependencies first.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub steps: Vec<(Id, IndexVersion)>,
}

impl Plan {
    pub fn bytes(&self) -> u64 {
        self.steps.iter().map(|(_, v)| v.size).sum()
    }

    /// Every permission the plan's code asks.
    pub fn permissions(&self) -> Vec<Permission> {
        let mut p: Vec<Permission> = self.steps.iter().flat_map(|(_, v)| v.permissions.iter().copied()).collect();
        p.sort();
        p.dedup();
        p
    }
}

pub struct Store {
    root: PathBuf,
    entries: BTreeMap<Id, Entry>,
    /// What could not be read, for the user.
    pub problems: Vec<String>,
}

fn io(e: std::io::Error, path: &Path) -> String {
    massif_core::atomic::describe(&e, path)
}

impl Store {
    /// The store in folder `root`, made if it is not there.
    pub fn open(root: PathBuf) -> Result<Store, String> {
        std::fs::create_dir_all(&root).map_err(|e| io(e, &root))?;
        let _ = std::fs::remove_dir_all(root.join(PARTIAL));
        let mut store = Store { root, entries: BTreeMap::new(), problems: Vec::new() };
        let installed: Installed = std::fs::read(store.root.join(INSTALLED)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        for (id, record) in installed.packages {
            let dir = store.root.join(id.as_str()).join(&record.version);
            match std::fs::read(dir.join(package::MANIFEST)).map_err(|e| e.to_string()).and_then(|b| Manifest::parse(&b)) {
                Ok(manifest) if manifest.id == id => {
                    store.entries.insert(id, Entry { manifest, dir, record });
                }
                Ok(_) => store.problems.push(format!("{id}: its folder holds another package")),
                Err(e) => store.problems.push(format!("{id} {}: {e}", record.version)),
            }
        }
        store.sweep();
        store.load_local();
        Ok(store)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Remove the version folders no entry names.
    fn sweep(&self) {
        let Ok(read) = std::fs::read_dir(&self.root) else { return };
        for d in read.flatten() {
            let name = d.file_name().to_string_lossy().into_owned();
            let Some(id) = Id::parse(&name) else { continue };
            let Ok(versions) = std::fs::read_dir(d.path()) else { continue };
            for v in versions.flatten() {
                let vname = v.file_name().to_string_lossy().into_owned();
                let keep = vname == DEV || self.entries.get(&id).is_some_and(|e| e.record.version == vname && e.record.origin != Origin::Local);
                if !keep {
                    let _ = std::fs::remove_dir_all(v.path());
                }
            }
            let _ = std::fs::remove_dir(d.path()); // only when empty
        }
    }

    /// The packages put by hand in `<id>/dev/`; they take the place of an
    /// installed version of the same id.
    fn load_local(&mut self) {
        let Ok(read) = std::fs::read_dir(&self.root) else { return };
        let mut dirs: Vec<_> = read.flatten().map(|d| d.path().join(DEV)).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for dir in dirs {
            let rep = check_dir(&dir);
            match rep.manifest {
                Some(m) if rep.errors.is_empty() && dir.parent().and_then(Path::file_name).is_some_and(|n| n == m.id.as_str()) => {
                    let record = Record { version: m.version.clone(), origin: Origin::Local, permissions: m.permissions().to_vec(), installed: 0, files: BTreeMap::new() };
                    self.entries.insert(m.id.clone(), Entry { manifest: m, dir, record });
                }
                Some(m) if !rep.errors.is_empty() => self.problems.push(format!("{} (local): {}", m.id, rep.errors.join("; "))),
                _ => self.problems.push(format!("{}: {}", dir.display(), if rep.errors.is_empty() { "its folder is not named after its id".to_owned() } else { rep.errors.join("; ") })),
            }
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    pub fn get(&self, id: &Id) -> Option<&Entry> {
        self.entries.get(id)
    }

    /// The installed packages of `kind`, by name.
    pub fn of_kind(&self, kind: Kind) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.values().filter(|e| e.manifest.kind == kind).collect();
        v.sort_by_key(|e| e.manifest.name.to_lowercase());
        v
    }

    fn save(&self) -> Result<(), String> {
        let installed = Installed { format: 1, packages: self.entries.iter().filter(|(_, e)| !e.is_local()).map(|(id, e)| (id.clone(), e.record.clone())).collect() };
        let path = self.root.join(INSTALLED);
        massif_core::atomic::write(&path, &serde_json::to_vec_pretty(&installed).expect("JSON"), true).map_err(|e| io(e, &path))
    }

    /// What installing `id` (at `version`, else the best for `running`)
    /// takes: it and the dependencies not installed already in a version
    /// their ranges accept.
    pub fn plan(&self, index: &Index, id: &Id, version: Option<&str>, running: &semver::Version) -> Result<Plan, String> {
        let pkg = index.find(id).ok_or_else(|| format!("{id} is not in the index"))?;
        if !pkg.kind.supported() {
            return Err(format!("{}: {} come with {} of Massif", pkg.name, pkg.kind.plural().to_lowercase(), pkg.kind.comes_with().map_or("a later version".to_owned(), |v| if v == "1.5" { "version 1.5".to_owned() } else { v.to_owned() })));
        }
        let v = match version {
            Some(v) => pkg.version(v).ok_or_else(|| format!("{id} has no version {v}"))?,
            None => pkg.best_for(running).ok_or_else(|| format!("{} has no version for Massif {running}", pkg.name))?,
        };
        let mut plan = Plan::default();
        let mut ranges: BTreeMap<Id, Vec<(String, Id)>> = BTreeMap::new();
        self.add(index, id.clone(), v.clone(), running, &mut plan, &mut ranges, 0)?;
        Ok(plan)
    }

    #[allow(clippy::too_many_arguments)]
    fn add(&self, index: &Index, id: Id, v: IndexVersion, running: &semver::Version, plan: &mut Plan, ranges: &mut BTreeMap<Id, Vec<(String, Id)>>, depth: usize) -> Result<(), String> {
        if depth > 16 {
            return Err("its dependencies go round in a circle".to_owned());
        }
        for (dep, range) in &v.dependencies {
            ranges.entry(dep.clone()).or_default().push((range.clone(), id.clone()));
            let wanted = &ranges[dep];
            let accepts = |ver: &str| package::parse_version(ver).is_some_and(|s| wanted.iter().all(|(r, _)| satisfies(&s, r)));
            if let Some((_, planned)) = plan.steps.iter().find(|(i, _)| i == dep) {
                if !accepts(&planned.version) {
                    return Err(disagree(dep, wanted));
                }
                continue;
            }
            if self.get(dep).is_some_and(|e| accepts(&e.record.version)) {
                continue;
            }
            let pkg = index.find(dep).ok_or_else(|| format!("{id} needs {dep}, which is not in the index"))?;
            let pick = pkg.versions.iter().filter(|x| !x.yanked && x.works_with(running) && accepts(&x.version)).max_by(|a, b| a.semver().cmp(&b.semver())).ok_or_else(|| disagree(dep, wanted))?;
            self.add(index, dep.clone(), pick.clone(), running, plan, ranges, depth + 1)?;
        }
        if !plan.steps.iter().any(|(i, _)| i == &id) {
            plan.steps.push((id, v));
        }
        Ok(())
    }

    /// Install the steps of `plan`, the index read from `index_location`;
    /// `progress` gets the fraction done. A step that fails leaves the
    /// packages installed before it and nothing of itself.
    pub fn install(&mut self, plan: &Plan, index_location: &str, progress: &mut dyn FnMut(f32)) -> Result<(), String> {
        let total = plan.bytes().max(1) as f32;
        let mut done = 0u64;
        for (id, v) in &plan.steps {
            let base = done;
            let bytes = fetch::fetch(&fetch::resolve(&v.url, index_location), v.size.min(package::MAX_PACKAGE_BYTES), &mut |n| progress((base + n) as f32 / total))?;
            done += v.size;
            self.install_bytes(id, v, &bytes)?;
        }
        progress(1.0);
        Ok(())
    }

    /// Install `id` at version `v` from its zip, `bytes`.
    pub fn install_bytes(&mut self, id: &Id, v: &IndexVersion, bytes: &[u8]) -> Result<(), String> {
        let name = format!("{id} {}", v.version);
        if bytes.len() as u64 != v.size {
            return Err(format!("{name}: the file is not the size the index says"));
        }
        let sha = crate::sha256_hex(bytes);
        if !sha.eq_ignore_ascii_case(&v.sha256) {
            return Err(format!("{name}: the file is not what the index says (SHA-256 differs). Nothing was changed."));
        }
        let partial = self.root.join(PARTIAL).join(format!("{id}-{}-{}", v.version, std::process::id()));
        let _ = std::fs::remove_dir_all(&partial);
        let result = self.unpack_and_check(id, v, bytes, &partial).and_then(|files| {
            let dest = self.root.join(id.as_str()).join(&v.version);
            if dest.exists() {
                std::fs::remove_dir_all(&dest).map_err(|e| io(e, &dest))?;
            }
            std::fs::create_dir_all(dest.parent().expect("a version's folder has a parent")).map_err(|e| io(e, &dest))?;
            std::fs::rename(&partial, &dest).map_err(|e| io(e, &dest))?;
            let manifest = Manifest::parse(&std::fs::read(dest.join(package::MANIFEST)).map_err(|e| io(e, &dest))?)?;
            let record = Record { version: v.version.clone(), origin: Origin::Index { url: v.url.clone(), sha256: sha.clone() }, permissions: manifest.permissions().to_vec(), installed: crate::now_secs(), files };
            let old = self.entries.insert(id.clone(), Entry { manifest, dir: dest, record });
            self.save()?;
            if let Some(old) = old
                && !old.is_local()
                && old.record.version != v.version
            {
                let _ = std::fs::remove_dir_all(&old.dir);
            }
            Ok(())
        });
        let _ = std::fs::remove_dir_all(&partial);
        result
    }

    fn unpack_and_check(&self, id: &Id, v: &IndexVersion, bytes: &[u8], dir: &Path) -> Result<BTreeMap<String, String>, String> {
        let name = format!("{id} {}", v.version);
        let zip = massif_core::zip::Reader::new(bytes, package::ZIP_LIMITS).map_err(|e| format!("{name}: {e}"))?;
        let mut files = BTreeMap::new();
        let mut seen = std::collections::HashSet::new();
        let names: Vec<String> = zip.names().map(str::to_owned).collect();
        for entry in names {
            if entry.ends_with('/') {
                continue;
            }
            if !package::safe_path(&entry) {
                return Err(format!("{name}: it holds a file Massif refuses: {entry:?}"));
            }
            if !seen.insert(entry.to_lowercase()) {
                return Err(format!("{name}: two files differ only by case: {entry:?}"));
            }
            let data = zip.read(&entry).map_err(|e| format!("{name}: {e}"))?.expect("a listed entry");
            let path = dir.join(&entry);
            std::fs::create_dir_all(path.parent().expect("a file has a folder")).map_err(|e| io(e, &path))?;
            std::fs::write(&path, &data).map_err(|e| io(e, &path))?;
            files.insert(entry, blake3::hash(&data).to_hex().to_string());
        }
        let rep = check_dir(dir);
        if !rep.errors.is_empty() {
            return Err(format!("{name} fails its check: {}", rep.errors.join("; ")));
        }
        let m = rep.manifest.expect("a package that passes has a manifest");
        if m.id != *id || m.version != v.version {
            return Err(format!("{name}: the package inside is {} {}", m.id, m.version));
        }
        Ok(files)
    }

    /// The installed packages that depend on `id`.
    pub fn dependants(&self, id: &Id) -> Vec<&Entry> {
        self.entries.values().filter(|e| e.manifest.dependencies.contains_key(id)).collect()
    }

    /// Remove `id`; refused while another installed package needs it.
    /// Its private data folder (`data`) goes too when `with_data`.
    pub fn remove(&mut self, id: &Id, data: Option<&Path>) -> Result<(), String> {
        let needed: Vec<String> = self.dependants(id).iter().map(|e| e.manifest.name.clone()).collect();
        if !needed.is_empty() {
            return Err(format!("{} needs it: remove that first", needed.join(", ")));
        }
        let entry = self.entries.remove(id).ok_or_else(|| format!("{id} is not installed"))?;
        if entry.is_local() {
            self.entries.insert(id.clone(), entry);
            return Err("it was put there by hand: remove its dev folder".to_owned());
        }
        self.save()?;
        let _ = std::fs::remove_dir_all(self.root.join(id.as_str()));
        if let Some(data) = data {
            let _ = std::fs::remove_dir_all(data.join(id.as_str()));
        }
        Ok(())
    }

    /// The files of `id` that changed or went since it was installed.
    pub fn verify(&self, id: &Id) -> Result<Vec<String>, String> {
        let e = self.get(id).ok_or_else(|| format!("{id} is not installed"))?;
        let mut changed = Vec::new();
        for (rel, hash) in &e.record.files {
            match std::fs::read(e.dir.join(rel)) {
                Ok(data) if blake3::hash(&data).to_hex().as_str() == hash => {}
                _ => changed.push(rel.clone()),
            }
        }
        Ok(changed)
    }

    /// The installed packages the index has a newer version of, for
    /// Massif `running`, with that version.
    pub fn updates<'a>(&self, index: &'a Index, running: &semver::Version) -> Vec<(&Entry, &'a IndexVersion)> {
        self.entries
            .values()
            .filter(|e| !e.is_local())
            .filter_map(|e| {
                let best = index.find(&e.manifest.id)?.best_for(running)?;
                (best.semver() > e.manifest.version()).then_some((e, best))
            })
            .collect()
    }
}

fn disagree(dep: &Id, wanted: &[(String, Id)]) -> String {
    let who: Vec<String> = wanted.iter().map(|(r, by)| format!("{by} wants {r}")).collect();
    format!("no version of {dep} suits them all: {}", who.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::IndexPackage;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("massif-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const GRAPH: &str = r#"{"format":"massif-terrain","version":1,"nodes":{},"ui":{}}"#;

    fn manifest(id: &str, version: &str, deps: &str) -> String {
        format!(r#"{{"format":1,"id":"{id}","name":"{id}","version":"{version}","kind":"graph-template","summary":"A test.","authors":[{{"name":"M"}}],"licence":"CC0-1.0","massif":">=1.0.0","dependencies":{{{deps}}}}}"#)
    }

    /// A package's zip and its index version, the zip written beside `dir`'s index.
    fn publish(dir: &Path, id: &str, version: &str, deps: &str) -> IndexVersion {
        let mut z = massif_core::zip::Writer::default();
        z.add("massif-package.json", manifest(id, version, deps).as_bytes());
        z.add("README.md", b"# Test");
        z.add("graphs/winter.terrain.json", GRAPH.as_bytes());
        let bytes = z.finish();
        let file = format!("{id}-{version}.zip");
        std::fs::write(dir.join(&file), &bytes).unwrap();
        let dependencies = serde_json::from_str(&format!("{{{deps}}}")).unwrap();
        IndexVersion {
            version: version.into(),
            name: id.into(),
            summary: "A test.".into(),
            massif: ">=1.0.0".into(),
            minecraft: None,
            dependencies,
            mods: vec![],
            permissions: vec![],
            url: file,
            sha256: crate::sha256_hex(&bytes),
            size: bytes.len() as u64,
            published: String::new(),
            certified: false,
            yanked: false,
            icon: None,
            previews: vec![],
            readme: None,
            description: None,
            cover: None,
        }
    }

    fn index(dir: &Path, packages: Vec<(&str, Vec<IndexVersion>)>) -> (Index, String) {
        let index = Index {
            format: 1,
            generated: String::new(),
            packages: packages
                .into_iter()
                .map(|(id, versions)| IndexPackage { id: Id::parse(id).unwrap(), name: id.into(), summary: "A test.".into(), kind: Kind::GraphTemplate, authors: vec![], licence: "CC0-1.0".into(), tags: vec![], homepage: None, source: None, latest: versions[0].version.clone(), official: false, created: String::new(), rating: None, votes: 0, rate: None, versions })
                .collect(),
        };
        let path = dir.join("index.json");
        std::fs::write(&path, serde_json::to_vec(&index).unwrap()).unwrap();
        (Index::parse(&std::fs::read(&path).unwrap()).unwrap(), path.to_string_lossy().into_owned())
    }

    fn running() -> semver::Version {
        semver::Version::new(1, 4, 0)
    }

    #[test]
    fn install_update_verify_and_remove() {
        let site = temp("site");
        let root = temp("root");
        let (idx, loc) = index(&site, vec![("ann.base", vec![publish(&site, "ann.base", "1.0.0", "")]), ("ann.winter", vec![publish(&site, "ann.winter", "1.0.0", r#""ann.base":"^1.0.0""#)])]);
        let mut store = Store::open(root.clone()).unwrap();
        let winter = Id::parse("ann.winter").unwrap();
        let base = Id::parse("ann.base").unwrap();
        let plan = store.plan(&idx, &winter, None, &running()).unwrap();
        assert_eq!(plan.steps.iter().map(|(i, _)| i.as_str()).collect::<Vec<_>>(), ["ann.base", "ann.winter"]);
        let mut last = 0.0;
        store.install(&plan, &loc, &mut |f| last = f).unwrap();
        assert_eq!(last, 1.0);
        assert!(root.join("ann.winter/1.0.0/graphs/winter.terrain.json").is_file());
        assert_eq!(store.of_kind(Kind::GraphTemplate).len(), 2);
        // The base is needed.
        assert!(store.remove(&base, None).unwrap_err().contains("needs it"));
        // A changed file is found.
        assert!(store.verify(&winter).unwrap().is_empty());
        std::fs::write(root.join("ann.winter/1.0.0/README.md"), "changed").unwrap();
        assert_eq!(store.verify(&winter).unwrap(), ["README.md"]);
        // An update replaces the folder; the store reopens as it was left.
        let v2 = publish(&site, "ann.winter", "1.1.0", r#""ann.base":"^1.0.0""#);
        let (idx, loc) = index(&site, vec![("ann.base", vec![publish(&site, "ann.base", "1.0.0", "")]), ("ann.winter", vec![publish(&site, "ann.winter", "1.0.0", r#""ann.base":"^1.0.0""#), v2])]);
        let ups = store.updates(&idx, &running());
        assert_eq!(ups.len(), 1);
        assert_eq!(ups[0].1.version, "1.1.0");
        let plan = store.plan(&idx, &winter, None, &running()).unwrap();
        assert_eq!(plan.steps.len(), 1);
        store.install(&plan, &loc, &mut |_| {}).unwrap();
        assert!(!root.join("ann.winter/1.0.0").exists());
        let store2 = Store::open(root.clone()).unwrap();
        assert_eq!(store2.get(&winter).unwrap().record.version, "1.1.0");
        assert!(store2.problems.is_empty(), "{:?}", store2.problems);
        let mut store = store2;
        store.remove(&winter, None).unwrap();
        store.remove(&base, None).unwrap();
        assert!(!root.join("ann.winter").exists());
        assert_eq!(Store::open(root.clone()).unwrap().entries().count(), 0);
        let _ = std::fs::remove_dir_all(site);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_file_not_what_the_index_says_changes_nothing() {
        let site = temp("bad-site");
        let root = temp("bad-root");
        let mut v = publish(&site, "ann.base", "1.0.0", "");
        v.sha256 = "0".repeat(64);
        let (idx, loc) = index(&site, vec![("ann.base", vec![v])]);
        let mut store = Store::open(root.clone()).unwrap();
        let plan = store.plan(&idx, &Id::parse("ann.base").unwrap(), None, &running()).unwrap();
        assert!(store.install(&plan, &loc, &mut |_| {}).unwrap_err().contains("SHA-256"));
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(site);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn dependencies_that_cannot_agree_are_named() {
        let site = temp("dep-site");
        let root = temp("dep-root");
        let (idx, _) = index(
            &site,
            vec![
                ("ann.base", vec![publish(&site, "ann.base", "1.0.0", ""), publish(&site, "ann.base", "2.0.0", "")]),
                ("ann.a", vec![publish(&site, "ann.a", "1.0.0", r#""ann.base":"^1.0.0","ann.b":"^1.0.0""#)]),
                ("ann.b", vec![publish(&site, "ann.b", "1.0.0", r#""ann.base":"^2.0.0""#)]),
            ],
        );
        let store = Store::open(root.clone()).unwrap();
        let e = store.plan(&idx, &Id::parse("ann.a").unwrap(), None, &running()).unwrap_err();
        assert!(e.contains("ann.base") && e.contains("^2.0.0"), "{e}");
        let _ = std::fs::remove_dir_all(site);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn local_packages_are_listed_and_kept() {
        let root = temp("local");
        let dev = root.join("ann.mine/dev");
        std::fs::create_dir_all(dev.join("graphs")).unwrap();
        std::fs::write(dev.join("massif-package.json"), manifest("ann.mine", "0.1.0", "")).unwrap();
        std::fs::write(dev.join("README.md"), "# Mine").unwrap();
        std::fs::write(dev.join("graphs/winter.terrain.json"), GRAPH).unwrap();
        let store = Store::open(root.clone()).unwrap();
        let e = store.get(&Id::parse("ann.mine").unwrap()).unwrap();
        assert!(e.is_local());
        assert!(dev.is_dir());
        let _ = std::fs::remove_dir_all(root);
    }
}
