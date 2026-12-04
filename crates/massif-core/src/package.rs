//! Packages: what the Workshop installs (see `docs/packages.md`). A package
//! is a folder with a manifest, `massif-package.json`, naming its id,
//! version, kind, licence and what it needs; its content depends on its kind
//! (the Workshop's categories: structures, brushes, trees, materials,
//! presets, node graphs, maps; village and architecture packs, shaders and
//! extensions reserved for later versions).
//!
//! This module reads manifests and checks package folders, the same way the
//! community repository's check (`tools/massif_pkg.py`) does, so that a
//! creator gets one verdict everywhere. It reads only: nothing in a package
//! is ever run here.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// The manifest's file name.
pub const MANIFEST: &str = "massif-package.json";
/// The version of the manifest format.
pub const FORMAT: u32 = 1;

/// The most a package may hold, unpacked.
pub const MAX_PACKAGE_BYTES: u64 = 64 << 20;
/// The largest file of a package.
pub const MAX_FILE_BYTES: u64 = 32 << 20;
/// The most files in a package.
pub const MAX_FILES: usize = 2048;
/// The largest manifest.
pub const MAX_MANIFEST_BYTES: u64 = 64 << 10;
/// The longest path in a package.
pub const MAX_PATH: usize = 200;
/// The most brushes in a brush pack.
pub const MAX_BRUSHES: usize = 200;
/// The widest brush image.
pub const MAX_BRUSH_SIDE: u32 = 4096;
/// The widest preview picture.
pub const MAX_PREVIEW_SIDE: u32 = 2048;

/// The zip of a package may hold no more than the package itself.
pub const ZIP_LIMITS: crate::zip::Limits = crate::zip::Limits { max_entries: MAX_FILES, max_entry_bytes: MAX_FILE_BYTES, max_total_bytes: MAX_PACKAGE_BYTES };

/// Licences packages may have: those that let others share them again.
pub const LICENCES: &[&str] = &[
    "CC0-1.0", "CC-BY-4.0", "CC-BY-SA-4.0", "CC-BY-NC-4.0", "CC-BY-NC-SA-4.0", "CC-BY-3.0", "CC-BY-SA-3.0", "MIT", "MIT-0", "Apache-2.0", "MPL-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Unlicense", "0BSD",
    "GPL-3.0-only", "GPL-3.0-or-later", "LGPL-3.0-only", "LGPL-3.0-or-later", "AGPL-3.0-only", "AGPL-3.0-or-later", "Zlib",
];

/// A package's id, `namespace.name`: lowercase letters, digits and hyphens.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Id(String);

fn id_part(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && !s.starts_with('-') && !s.ends_with('-') && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Id {
    pub fn parse(s: &str) -> Option<Id> {
        let (ns, name) = s.split_once('.')?;
        (id_part(ns, 32) && id_part(name, 48)).then(|| Id(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn namespace(&self) -> &str {
        self.0.split_once('.').map_or("", |(n, _)| n)
    }

    pub fn name(&self) -> &str {
        self.0.split_once('.').map_or("", |(_, n)| n)
    }

    /// Massif's own packages.
    pub fn is_official(&self) -> bool {
        self.namespace() == "massif"
    }
}

impl TryFrom<String> for Id {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        Id::parse(&s).ok_or_else(|| format!("{s:?} is not a package id (namespace.name, lowercase letters, digits and hyphens)"))
    }
}

impl From<Id> for String {
    fn from(id: Id) -> String {
        id.0
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a package is: the Workshop's categories (the direction note's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// The composition and behaviour of villages: themes of schematics by type.
    VillagePack,
    /// Rules of procedural buildings, in Luau (with the Building tool, 1.5).
    ArchitecturePack,
    /// Schematics to place as they are.
    Structure,
    /// Greyscale images to paint and sculpt with.
    BrushPack,
    /// Object layers of trees (a `.massifpack`).
    TreePack,
    /// Terrains, mixes and ground covers (a `.massifpack`).
    MaterialPack,
    /// Settings of a tool, saved to start from: grounds of the Pattern tool.
    Preset,
    /// Terrain graphs to start from.
    GraphTemplate,
    /// Shaders of the Render side (later).
    Shader,
    /// Luau code adding nodes, tools or export steps (later).
    Extension,
    /// A complete `.massif` map.
    Map,
}

impl Kind {
    pub const ALL: [Kind; 11] = [Kind::VillagePack, Kind::ArchitecturePack, Kind::Structure, Kind::BrushPack, Kind::TreePack, Kind::MaterialPack, Kind::Preset, Kind::GraphTemplate, Kind::Shader, Kind::Extension, Kind::Map];

    /// Its name, one package.
    pub fn label(self) -> &'static str {
        match self {
            Kind::VillagePack => "Village pack",
            Kind::ArchitecturePack => "Architecture pack",
            Kind::Structure => "Structures",
            Kind::BrushPack => "Brushes",
            Kind::TreePack => "Trees",
            Kind::MaterialPack => "Materials",
            Kind::Preset => "Presets",
            Kind::GraphTemplate => "Node graph",
            Kind::Shader => "Shader",
            Kind::Extension => "Extension",
            Kind::Map => "Map",
        }
    }

    /// Its name, several packages: the Workshop's categories.
    pub fn plural(self) -> &'static str {
        match self {
            Kind::VillagePack => "Village Packs",
            Kind::ArchitecturePack => "Architecture Packs",
            Kind::Structure => "Structures",
            Kind::BrushPack => "Brushes",
            Kind::TreePack => "Trees",
            Kind::MaterialPack => "Materials",
            Kind::Preset => "Presets",
            Kind::GraphTemplate => "Node graphs",
            Kind::Shader => "Shaders",
            Kind::Extension => "Extensions",
            Kind::Map => "Maps",
        }
    }

    /// Whether it holds code Massif runs.
    pub fn has_code(self) -> bool {
        matches!(self, Kind::Extension | Kind::ArchitecturePack)
    }

    /// Whether this Massif knows its content: it can be checked, published
    /// and installed. The others are reserved for the versions that bring
    /// them.
    pub fn supported(self) -> bool {
        matches!(self, Kind::Structure | Kind::BrushPack | Kind::TreePack | Kind::MaterialPack | Kind::Preset | Kind::GraphTemplate | Kind::Map | Kind::Extension)
    }

    /// Whether the Workshop lists it as a category: village and
    /// architecture packs stay out of sight until 1.5 brings them.
    pub fn listed(self) -> bool {
        !matches!(self, Kind::VillagePack | Kind::ArchitecturePack)
    }

    /// The version of Massif that brings it, for those not supported yet.
    pub fn comes_with(self) -> Option<&'static str> {
        match self {
            Kind::VillagePack | Kind::ArchitecturePack => Some("1.5"),
            Kind::Shader => Some("a later version"),
            _ => None,
        }
    }

    /// Whether this Massif can use it once installed.
    pub fn usable(self) -> bool {
        self.supported()
    }
}

/// What an extension may ask for in this version of the Extension API:
/// reading the map and running export hooks.
pub const EXTENSION_PERMISSIONS: [Permission; 2] = [Permission::MapRead, Permission::ExportHooks];

/// What package code may do beyond reading its own folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Permission {
    #[serde(rename = "map.read")]
    MapRead,
    #[serde(rename = "map.write")]
    MapWrite,
    #[serde(rename = "terrain.nodes")]
    TerrainNodes,
    #[serde(rename = "world.tools")]
    WorldTools,
    #[serde(rename = "export.hooks")]
    ExportHooks,
    #[serde(rename = "files.pick")]
    FilesPick,
    #[serde(rename = "files.saves")]
    FilesSaves,
}

impl Permission {
    /// In plain words, as the user is asked.
    pub fn describe(self) -> &'static str {
        match self {
            Permission::MapRead => "Read the open map",
            Permission::MapWrite => "Change the open map",
            Permission::TerrainNodes => "Add nodes to the Terrain Generator",
            Permission::WorldTools => "Add tools to the World side",
            Permission::ExportHooks => "Write into exported worlds",
            Permission::FilesPick => "Read and write files you pick",
            Permission::FilesSaves => "Read and write Minecraft's saves",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Author {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// A Minecraft mod whose blocks a package uses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mod {
    /// Its namespace in block ids.
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default = "yes")]
    pub required: bool,
}

fn yes() -> bool {
    true
}

/// `massif-package.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub format: u32,
    pub id: Id,
    pub name: String,
    pub version: String,
    pub kind: Kind,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub authors: Vec<Author>,
    pub licence: String,
    pub massif: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minecraft: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub previews: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dependencies: BTreeMap<Id, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<Mod>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<Permission>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<serde_json::Value>,
    /// What the Workshop's card shows: the creator's pick and key facts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Cover>,
}

/// The most facts a cover shows.
pub const MAX_COVER_FACTS: usize = 3;
/// The longest fact of a cover, in characters.
pub const MAX_COVER_FACT: usize = 24;

/// The manifest's `cover`: what the card Massif draws for the package shows.
/// The card itself is always generated (title, creator, facts, a drawing of
/// the kind); the creator picks only what the drawing shows and the facts.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cover {
    /// The file drawn: the brush (an image of `brushes/`), a material's
    /// texture, a map's heights (a greyscale image), a structure's
    /// schematic; for trees, the name of the tree shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
    /// Up to three short facts in the chips (`6 brushes`, `Java 1.21`);
    /// Massif finds its own when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<String>,
}

impl Cover {
    /// Whether `show` names a file of the package (not a tree's name).
    pub fn shows_file(kind: Kind) -> bool {
        !matches!(kind, Kind::TreePack)
    }
}

impl Manifest {
    pub fn parse(bytes: &[u8]) -> Result<Manifest, String> {
        if bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(format!("{MANIFEST} is larger than {} KiB", MAX_MANIFEST_BYTES >> 10));
        }
        serde_json::from_slice(bytes).map_err(|e| format!("{MANIFEST}: {e}"))
    }

    pub fn version(&self) -> Option<semver::Version> {
        parse_version(&self.version)
    }

    /// Whether Massif `running` (its own version) can use it.
    pub fn works_with(&self, running: &semver::Version) -> bool {
        satisfies(running, &self.massif)
    }

    pub fn permissions(&self) -> &[Permission] {
        self.permissions.as_deref().unwrap_or(&[])
    }

    /// The authors' names, joined.
    pub fn author_names(&self) -> String {
        self.authors.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")
    }
}

// ---------------------------------------------------------------- versions

/// A semantic version, `1.2.3` or `1.2.3-beta.1`.
pub fn parse_version(s: &str) -> Option<semver::Version> {
    let v = semver::Version::parse(s).ok()?;
    v.build.is_empty().then_some(v)
}

/// A range as the manifests write them (npm's way: `>=1.4.0 <2.0.0`,
/// `^1.2.0`, `~1.2.0`, an exact `1.2.3`), as semver's requirement.
pub fn parse_range(s: &str) -> Option<semver::VersionReq> {
    if s.trim().is_empty() || s.contains(',') || s.contains("  ") {
        return None;
    }
    let parts: Vec<&str> = s.split(' ').collect();
    let mut out = Vec::new();
    for part in &parts {
        let op = ["<=", ">=", "<", ">", "=", "^", "~"].into_iter().find(|op| part.starts_with(op));
        let rest = &part[op.map_or(0, str::len)..];
        parse_version(rest)?;
        if matches!(op, Some("^" | "~")) && parts.len() > 1 {
            return None;
        }
        // A bare version is exact here, as in npm (semver would read ^).
        out.push(format!("{}{rest}", op.unwrap_or("=")));
    }
    semver::VersionReq::parse(&out.join(", ")).ok()
}

/// Whether `v` is in range `range` (false when the range cannot be read).
pub fn satisfies(v: &semver::Version, range: &str) -> bool {
    parse_range(range).is_some_and(|r| r.matches(v))
}

// ------------------------------------------------------------------- check

/// What a check found.
#[derive(Debug, Default)]
pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub manifest: Option<Manifest>,
}

impl Report {
    fn error(&mut self, msg: impl Into<String>) {
        self.errors.push(msg.into());
    }

    fn error_in(&mut self, file: &str, msg: impl std::fmt::Display) {
        self.errors.push(format!("{file}: {msg}"));
    }

    fn warn(&mut self, msg: impl Into<String>) {
        self.warnings.push(msg.into());
    }

    pub fn passes(&self) -> bool {
        self.errors.is_empty() && self.manifest.is_some()
    }
}

/// Whether `rel` is a path Massif accepts in a package: parts of letters,
/// digits, spaces and `_ . ( ) -`, none starting with `.`, `-` or a space.
pub fn safe_path(rel: &str) -> bool {
    !rel.is_empty()
        && rel.len() <= MAX_PATH
        && rel.split('/').all(|part| {
            let first = part.bytes().next();
            first.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_') && part.bytes().all(|b| b.is_ascii_alphanumeric() || b" _.()-".contains(&b))
        })
}

fn https(s: &str) -> bool {
    s.starts_with("https://") && s.len() <= 300 && !s.contains(char::is_whitespace)
}

fn text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= max
}

/// The manifest's own rules, beyond its shape.
pub fn check_manifest(rep: &mut Report, m: &Manifest) {
    let f = MANIFEST;
    if m.format != FORMAT {
        rep.error_in(f, format!("\"format\" must be {FORMAT}"));
    }
    if !text(&m.name, 64) {
        rep.error_in(f, "\"name\" must be text of 1 to 64 characters");
    }
    if !text(&m.summary, 140) {
        rep.error_in(f, "\"summary\" must be text of 1 to 140 characters");
    }
    if m.description.as_ref().is_some_and(|d| !text(d, 8000)) {
        rep.error_in(f, "\"description\" must be text of 1 to 8000 characters");
    }
    if m.version().is_none() {
        rep.error_in(f, "\"version\" must be a semantic version, such as 1.0.0");
    }
    if parse_range(&m.massif).is_none() {
        rep.error_in(f, "\"massif\" must be a version range, such as >=1.4.0");
    }
    if m.minecraft.as_ref().is_some_and(|r| parse_range(r).is_none()) {
        rep.error_in(f, "\"minecraft\" must be a version range, such as >=1.20.0");
    }
    if m.authors.is_empty() || m.authors.len() > 16 || m.authors.iter().any(|a| !text(&a.name, 64)) {
        rep.error_in(f, "\"authors\" must list 1 to 16 authors with a name");
    }
    for a in &m.authors {
        if a.url.as_ref().is_some_and(|u| !https(u)) {
            rep.error_in(f, format!("author {}: \"url\" must be an https:// link", a.name));
        }
    }
    let bad: Vec<&str> = m.licence.split(" OR ").flat_map(|p| p.split(" AND ")).flat_map(|p| p.split(" WITH ")).filter(|l| !LICENCES.contains(l)).collect();
    if !bad.is_empty() {
        rep.error_in(f, format!("licence {} is not one packages may have: it must let others share the package again", bad.join(", ")));
    }
    let mut tags = m.tags.clone();
    tags.sort();
    tags.dedup();
    if m.tags.len() > 8 || tags.len() != m.tags.len() || m.tags.iter().any(|t| !id_part(t, 24)) {
        rep.error_in(f, "\"tags\" are up to 8 different lowercase words");
    }
    for (k, v) in [("homepage", &m.homepage), ("source", &m.source)] {
        if v.as_ref().is_some_and(|u| !https(u)) {
            rep.error_in(f, format!("\"{k}\" must be an https:// link"));
        }
    }
    if m.dependencies.len() > 32 || m.dependencies.values().any(|r| parse_range(r).is_none()) {
        rep.error_in(f, "\"dependencies\" maps package ids to version ranges");
    }
    if m.dependencies.contains_key(&m.id) {
        rep.error_in(f, "a package cannot depend on itself");
    }
    if m.mods.len() > 32 || m.mods.iter().any(|x| x.id.is_empty() || x.id.len() > 64 || !x.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b)) || !text(&x.name, 64)) {
        rep.error_in(f, "each mod is { \"id\" (its namespace), \"name\", \"url\"?, \"required\"? }");
    }
    if m.kind.has_code() {
        if !m.entry.as_deref().is_some_and(|e| safe_path(e) && (e.ends_with(".luau") || e.ends_with(".lua"))) {
            rep.error_in(f, "code needs an \"entry\": the .luau or .lua script Massif runs");
        }
        match &m.permissions {
            None => rep.error_in(f, "code needs \"permissions\": a list, empty if it needs none"),
            Some(p) => {
                let mut q = p.clone();
                q.sort();
                q.dedup();
                if q.len() != p.len() {
                    rep.error_in(f, "a permission is named twice");
                }
            }
        }
    } else if m.entry.is_some() || m.permissions.is_some() {
        rep.error_in(f, "\"entry\" and \"permissions\" are only for code (script, extension, architecture-pack)");
    }
    if m.icon.as_deref().is_some_and(|p| !safe_path(p)) || m.previews.len() > 8 || m.previews.iter().any(|p| !safe_path(p)) {
        rep.error_in(f, "\"icon\" and up to 8 \"previews\" are paths inside the package");
    }
    if let Some(c) = &m.cover {
        if c.facts.len() > MAX_COVER_FACTS || c.facts.iter().any(|t| t.trim().is_empty() || t.chars().count() > MAX_COVER_FACT) {
            rep.error_in(f, format!("\"cover\" has at most {MAX_COVER_FACTS} \"facts\" of 1 to {MAX_COVER_FACT} characters"));
        }
        if let Some(show) = &c.show
            && (show.trim().is_empty() || Cover::shows_file(m.kind) && !safe_path(show))
        {
            rep.error_in(f, "\"cover\"'s \"show\" is a path inside the package (a tree's name for trees)");
        }
    }
}

/// The size of a PNG or JPEG image, without decoding it.
pub fn image_size(path: &Path) -> Option<(u32, u32)> {
    let reader = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    if !matches!(reader.format(), Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)) {
        return None;
    }
    reader.into_dimensions().ok()
}

/// Every file of `dir`, relative with `/`, and what is wrong with them.
fn walk(rep: &mut Report, dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut total = 0u64;
    let mut seen = std::collections::HashMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(read) = std::fs::read_dir(&d) else {
            rep.error(format!("{} cannot be read", d.display()));
            continue;
        };
        let mut entries: Vec<_> = read.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            let rel = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                rep.error_in(&rel, "is a link: packages hold plain files only");
            } else if meta.is_dir() {
                if safe_path(&rel) {
                    stack.push(p);
                } else {
                    rep.error_in(&rel, "is hidden or has a name Massif refuses");
                }
            } else if !safe_path(&rel) {
                rep.error_in(&rel, "has a name Massif refuses: letters, digits, spaces, _ . ( ) -, not starting with . or -");
            } else {
                if let Some(other) = seen.insert(rel.to_lowercase(), rel.clone()) {
                    rep.error_in(&rel, format!("differs from {other} only by case: they would clash on Windows and macOS"));
                }
                if meta.len() > MAX_FILE_BYTES {
                    rep.error_in(&rel, format!("is larger than {} MB", MAX_FILE_BYTES >> 20));
                }
                total += meta.len();
                files.push(rel);
            }
        }
    }
    files.sort();
    if files.len() > MAX_FILES {
        rep.error(format!("the package holds {} files: at most {MAX_FILES}", files.len()));
    }
    if total > MAX_PACKAGE_BYTES {
        rep.error(format!("the package holds {} MB: at most {} MB", total >> 20, MAX_PACKAGE_BYTES >> 20));
    }
    files
}

fn ext(rel: &str) -> String {
    Path::new(rel).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default()
}

const SCHEMATICS: [&str; 5] = ["schem", "schematic", "nbt", "litematic", "bp"];

fn allowed(kind: Kind, rel: &str) -> bool {
    let e = ext(rel);
    let stem = Path::new(rel).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_ascii_uppercase();
    if ["md", "txt", "png", "jpg", "jpeg", "json"].contains(&e.as_str()) || (["LICENSE", "LICENCE", "NOTICE", "CHANGELOG"].contains(&stem.as_str()) && e.is_empty()) {
        return true;
    }
    match kind {
        Kind::TreePack | Kind::MaterialPack => e == "massifpack",
        Kind::VillagePack | Kind::Structure => SCHEMATICS.contains(&e.as_str()),
        Kind::ArchitecturePack => ["luau", "lua", "schem", "nbt"].contains(&e.as_str()),
        Kind::Extension => ["luau", "lua"].contains(&e.as_str()),
        Kind::Map => e == "massif",
        Kind::BrushPack | Kind::GraphTemplate | Kind::Preset | Kind::Shader => false,
    }
}

/// What Massif's sandbox refuses, found in a line of Lua with its comments
/// left out. A lint, not the barrier: the sandbox is.
fn forbidden(line: &str) -> Option<&'static str> {
    let word_at = |i: usize| i == 0 || !line.as_bytes()[i - 1].is_ascii_alphanumeric() && line.as_bytes()[i - 1] != b'_' && line.as_bytes()[i - 1] != b'.' && line.as_bytes()[i - 1] != b':';
    let find = |pat: &str| line.match_indices(pat).any(|(i, _)| word_at(i));
    for f in ["getfenv(", "setfenv(", "loadstring(", "newproxy(", "collectgarbage(", "load("] {
        if find(f) {
            return Some("is not available in Massif's sandbox");
        }
    }
    if find("debug.") {
        return Some("the debug library is not available");
    }
    if find("io.") {
        return Some("the io library is not available: read files through Massif");
    }
    for (i, _) in line.match_indices("os.") {
        if word_at(i) && !["clock", "time", "date"].iter().any(|ok| line[i + 3..].starts_with(ok)) {
            return Some("only os.clock, os.time and os.date are available");
        }
    }
    if find("string.dump") {
        return Some("string.dump is not available");
    }
    for (i, _) in line.match_indices("require") {
        let rest = line[i + 7..].trim_start().trim_start_matches('(').trim_start();
        if word_at(i) && (rest.starts_with('"') || rest.starts_with('\'')) && !rest[1..].starts_with("./") {
            return Some("require only reaches the package's own files, written \"./name\"");
        }
    }
    for f in ["socket", "http", "ffi"] {
        let whole = |i: usize| line.as_bytes().get(i + f.len()).is_none_or(|b| !b.is_ascii_alphanumeric() && *b != b'_');
        if line.match_indices(f).any(|(i, _)| word_at(i) && whole(i)) {
            return Some("the network and native libraries are not available");
        }
    }
    None
}

fn check_code(rep: &mut Report, dir: &Path, files: &[String]) {
    for rel in files.iter().filter(|f| f.ends_with(".lua") || f.ends_with(".luau")) {
        let Ok(text) = std::fs::read_to_string(dir.join(rel)) else {
            rep.error_in(rel, "is not UTF-8 text");
            continue;
        };
        let mut block = false;
        for (n, line) in text.lines().enumerate() {
            let mut line = line;
            if block {
                match line.split_once("]]") {
                    Some((_, after)) => {
                        block = false;
                        line = after;
                    }
                    None => continue,
                }
            }
            if let Some((head, tail)) = line.split_once("--[[") {
                block = !tail.contains("]]");
                line = head;
            }
            let code = line.split_once("--").map_or(line, |(c, _)| c);
            if let Some(why) = forbidden(code) {
                rep.error_in(rel, format!("line {}: {why}", n + 1));
            }
        }
    }
}

fn check_kind(rep: &mut Report, dir: &Path, m: &Manifest, files: &[String]) {
    let under = |d: &str| files.iter().filter(move |f| f.starts_with(&format!("{d}/"))).cloned().collect::<Vec<_>>();
    match m.kind {
        Kind::BrushPack => {
            let imgs: Vec<_> = under("brushes").into_iter().filter(|f| ["png", "jpg", "jpeg"].contains(&ext(f).as_str())).collect();
            if imgs.is_empty() {
                rep.error("a brush pack holds its images under brushes/");
            }
            if imgs.len() > MAX_BRUSHES {
                rep.error(format!("{} brushes: at most {MAX_BRUSHES}", imgs.len()));
            }
            for f in &imgs {
                if let Some((w, h)) = image_size(&dir.join(f))
                    && w.max(h) > MAX_BRUSH_SIDE
                {
                    rep.error_in(f, format!("is {w} × {h}: at most {MAX_BRUSH_SIDE} pixels on a side"));
                }
            }
        }
        Kind::TreePack | Kind::MaterialPack => match std::fs::read(dir.join("pack.massifpack")) {
            Ok(bytes) => match crate::pack_file::Pack::from_bytes(&bytes) {
                Ok(pack) => {
                    let (trees, materials) = (!pack.content.object_layers.is_empty(), !pack.content.covers.is_empty() || !pack.content.terrains.is_empty());
                    if m.kind == Kind::TreePack && !trees {
                        rep.error_in("pack.massifpack", "holds no object layer of trees");
                    }
                    if m.kind == Kind::MaterialPack && !materials {
                        rep.error_in("pack.massifpack", "holds no terrain or ground cover");
                    }
                }
                Err(e) => rep.error_in("pack.massifpack", e),
            },
            Err(_) => rep.error("trees and materials are one file, pack.massifpack, as Packs ▸ Share makes it"),
        },
        Kind::Structure => {
            let schems: Vec<_> = under("structures").into_iter().filter(|f| SCHEMATICS.contains(&ext(f).as_str())).collect();
            if schems.is_empty() {
                rep.error("structures are schematics under structures/");
            }
            for f in files.iter().filter(|f| SCHEMATICS.contains(&ext(f).as_str()) && !f.starts_with("structures/")) {
                rep.error_in(f, "schematics belong under structures/");
            }
        }
        Kind::Map => {
            let maps: Vec<_> = files.iter().filter(|f| ext(f) == "massif").collect();
            if maps.len() != 1 || maps[0] != "map.massif" {
                rep.error("a map package holds one map, map.massif");
            }
        }
        Kind::Preset => {
            let presets: Vec<_> = under("presets").into_iter().filter(|f| f.ends_with(".json")).collect();
            if presets.is_empty() {
                rep.error("presets are JSON files under presets/<tool>/: presets/pattern/*.json for the Pattern tool's grounds");
            }
            for f in &presets {
                if !f.starts_with("presets/pattern/") {
                    rep.error_in(f, "Massif reads the Pattern tool's presets only, under presets/pattern/");
                    continue;
                }
                let ok = std::fs::read(dir.join(f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| {
                    v.get("name").and_then(|n| n.as_str()).is_some_and(|n| !n.trim().is_empty() && n.chars().count() <= 64)
                        && v.get("pattern").is_some_and(|p| p.is_object())
                        && v.get("terrains").and_then(|t| t.as_array()).is_some_and(|t| !t.is_empty() && t.iter().all(|x| x.as_array().is_some_and(|a| a.len() == 2 && a[0].is_string() && a[1].is_number())))
                });
                if !ok {
                    rep.error_in(f, "is not a ground of the Pattern tool: a name, a pattern and its terrains with their weights");
                }
            }
        }
        Kind::Shader => rep.error(format!("{} come with a later version of Massif: they cannot be published yet", m.kind.plural().to_lowercase())),
        Kind::VillagePack => {
            rep.error("village packs come with Massif 1.5, whose villages define their format: they cannot be published yet");
            let schems: Vec<_> = under("village").into_iter().filter(|f| SCHEMATICS.contains(&ext(f).as_str())).collect();
            if schems.is_empty() {
                rep.error("a village pack holds its themes under village/: type folders of schematics");
            }
            for f in &schems {
                let head = std::fs::read(dir.join(f)).ok().map(|b| b.get(..2).map(<[u8]>::to_vec).unwrap_or_default()).unwrap_or_default();
                let e = ext(f);
                if ["schem", "schematic", "litematic"].contains(&e.as_str()) && head != [0x1f, 0x8b] || e == "nbt" && head != [0x1f, 0x8b] && head != [0x0a, 0x00] {
                    rep.error_in(f, "is not a schematic Massif reads");
                }
            }
            for f in files.iter().filter(|f| SCHEMATICS.contains(&ext(f).as_str()) && !f.starts_with("village/")) {
                rep.error_in(f, "schematics belong under village/");
            }
            for f in under("village").into_iter().filter(|f| f.ends_with("village.json")) {
                if std::fs::read(dir.join(&f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_none_or(|v| !v.is_object()) {
                    rep.error_in(&f, "is not a JSON object");
                }
            }
        }
        Kind::GraphTemplate => {
            let graphs: Vec<_> = under("graphs").into_iter().filter(|f| f.ends_with(".terrain.json")).collect();
            let composites: Vec<_> = under("composites").into_iter().filter(|f| f.ends_with(".json")).collect();
            let palettes: Vec<_> = under("palettes").into_iter().filter(|f| f.ends_with(".json")).collect();
            let presets: Vec<_> = under("presets").into_iter().filter(|f| f.ends_with(".json")).collect();
            if graphs.is_empty() && composites.is_empty() && palettes.is_empty() && presets.is_empty() {
                rep.error("node graphs are graphs under graphs/ (*.terrain.json), composites under composites/, SatMap palettes under palettes/ or node presets under presets/ (*.json)");
            }
            for f in &presets {
                let ok = std::fs::read(dir.join(f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| v.get("node").is_some_and(|n| n.is_string()) && v.get("label").is_some_and(|l| l.is_string()) && v.get("params").is_some_and(|p| p.is_object()));
                if !ok {
                    rep.error_in(f, "is not a node preset: a node, a label and its params");
                }
            }
            for f in &palettes {
                let ok = std::fs::read(dir.join(f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| v.get("label").is_some_and(|l| l.is_string()) && v.get("ground").is_some_and(|g| g.is_array()) && v.get("rock").is_some_and(|r| r.is_array()));
                if !ok {
                    rep.error_in(f, "is not a SatMap palette: a label, its ground and rock gradients");
                }
            }
            for f in &composites {
                let ok = std::fs::read(dir.join(f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| v.get("label").is_some_and(|l| l.is_string()) && v.get("nodes").is_some_and(|n| n.is_object()));
                if !ok {
                    rep.error_in(f, "is not a composite: a label and nodes, as Massif's own composites are written");
                }
            }
            for f in &graphs {
                let ok = std::fs::read(dir.join(f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|v| v.get("nodes").is_some_and(|n| n.is_object()) && v.get("format").is_some());
                if !ok {
                    rep.error_in(f, "is not a terrain graph saved by the Terrain Generator");
                }
            }
        }
        Kind::ArchitecturePack | Kind::Extension => {
            if let Some(entry) = &m.entry
                && !files.contains(entry)
            {
                rep.error(format!("the entry {entry} is missing"));
            }
            if m.kind == Kind::ArchitecturePack {
                rep.error(format!("{} come with a later version of Massif (the Building tool): they cannot be published yet", m.kind.plural().to_lowercase()));
            } else if let Some(p) = m.permissions.iter().flatten().find(|p| !EXTENSION_PERMISSIONS.contains(p)) {
                rep.error(format!("the permission {} comes with a later version of the Extension API: this one runs export hooks ({})", serde_json::to_string(p).unwrap_or_default(), EXTENSION_PERMISSIONS.iter().map(|p| serde_json::to_string(p).unwrap_or_default()).collect::<Vec<_>>().join(", ")));
            }
        }
    }
    if m.kind.has_code() {
        check_code(rep, dir, files);
    }
}

/// Check the package in folder `dir`: its manifest, its files, its content.
pub fn check_dir(dir: &Path) -> Report {
    let mut rep = Report::default();
    let bytes = match std::fs::read(dir.join(MANIFEST)) {
        Ok(b) => b,
        Err(_) => {
            rep.error(format!("no {MANIFEST} in {}", dir.display()));
            return rep;
        }
    };
    let m = match Manifest::parse(&bytes) {
        Ok(m) => m,
        Err(e) => {
            rep.error(e);
            return rep;
        }
    };
    check_manifest(&mut rep, &m);
    let files = walk(&mut rep, dir);
    for rel in &files {
        if !allowed(m.kind, rel) {
            rep.error_in(rel, format!("a {} may not hold .{} files", m.kind.label().to_lowercase(), ext(rel)));
        }
    }
    for (pic, max, square) in m.icon.iter().map(|i| (i, 512, true)).chain(m.previews.iter().map(|p| (p, MAX_PREVIEW_SIDE, false))) {
        if !safe_path(pic) {
            continue;
        }
        match image_size(&dir.join(pic)) {
            None => rep.error_in(pic, "is missing or not a PNG or JPEG image"),
            Some((w, h)) if w == 0 || h == 0 || w.max(h) > max || square && (w != h || w < 64) => rep.error_in(pic, format!("is {w} × {h}: {}", if square { "an icon is square, 64 to 512 pixels" } else { "at most 2048 pixels on a side" })),
            _ => {}
        }
    }
    if let Some(show) = m.cover.as_ref().and_then(|c| c.show.as_ref()).filter(|s| Cover::shows_file(m.kind) && safe_path(s))
        && !files.iter().any(|f| f == show)
    {
        rep.error_in(MANIFEST, format!("\"cover\" shows {show}, which the package does not hold"));
    }
    if m.description.is_none() && !files.iter().any(|f| f == "README.md") {
        rep.warn("no \"description\" and no README.md: the package's page will only show its summary");
    }
    check_kind(&mut rep, dir, &m, &files);
    rep.manifest = Some(m);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> semver::Version {
        parse_version(s).unwrap()
    }

    #[test]
    fn ranges_read_as_npm_writes_them() {
        assert!(satisfies(&v("1.4.0"), ">=1.4.0"));
        assert!(!satisfies(&v("1.3.9"), ">=1.4.0"));
        assert!(satisfies(&v("1.9.0"), ">=1.4.0 <2.0.0"));
        assert!(!satisfies(&v("2.0.0"), ">=1.4.0 <2.0.0"));
        assert!(satisfies(&v("1.2.9"), "^1.2.0") && !satisfies(&v("2.0.0"), "^1.2.0"));
        assert!(satisfies(&v("1.2.9"), "~1.2.0") && !satisfies(&v("1.3.0"), "~1.2.0"));
        assert!(satisfies(&v("1.2.3"), "1.2.3") && !satisfies(&v("1.2.4"), "1.2.3"));
        assert!(!satisfies(&v("1.4.0-beta.1"), ">=1.3.0"));
        assert!(satisfies(&v("1.4.0-beta.2"), ">=1.4.0-beta.1"));
        for bad in ["", "1.4", ">= 1.4.0", ">=1.4.0, <2", "^1.0.0 <2.0.0", "latest"] {
            assert!(parse_range(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn ids_and_paths() {
        assert!(Id::parse("massif.winter-brushes").is_some_and(|i| i.is_official() && i.name() == "winter-brushes"));
        for bad in ["Massif.x", "massif", "massif.", ".x", "a.b.c", "a.-b", "a b.c"] {
            assert!(Id::parse(bad).is_none(), "{bad}");
        }
        assert!(safe_path("brushes/Snow/drift_1.png") && safe_path("village/Alpine Hamlet/market/stall (1).nbt"));
        for bad in ["../x", "/x", ".hidden", "a/.b", "a//b", "-x", "a\\b", " x", "a/b:c"] {
            assert!(!safe_path(bad), "{bad}");
        }
    }

    #[test]
    fn the_sandbox_lint() {
        for bad in ["local f = io.open('x')", "os.execute('rm')", "debug.traceback()", "loadstring(s)", "local x = load(s)", "require('socket')", "string.dump(f)", "getfenv(1)"] {
            assert!(forbidden(bad).is_some(), "{bad}");
        }
        for ok in ["local t = os.clock()", "require('./util')", "massif.io_count = 1", "local ratio = 3", "x:load(s)", "map.load(1)", "local radio = 1", "local url = 'https://x'"] {
            assert!(forbidden(ok).is_none(), "{ok}");
        }
    }

    fn write(dir: &Path, rel: &str, bytes: &[u8]) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("massif-package-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const GRAPH: &str = r#"{"format":"massif-terrain","version":1,"nodes":{},"ui":{}}"#;

    fn manifest(kind: &str, extra: &str) -> String {
        format!(r#"{{"format":1,"id":"massif.test-pack","name":"Test","version":"1.0.0","kind":"{kind}","summary":"A test.","authors":[{{"name":"M"}}],"licence":"CC0-1.0","massif":">=1.4.0"{extra}}}"#)
    }

    #[test]
    fn a_good_package_passes_and_a_bad_one_says_why() {
        let d = temp("graphs");
        write(&d, MANIFEST, manifest("graph-template", "").as_bytes());
        write(&d, "README.md", b"# Test");
        write(&d, "graphs/winter.terrain.json", GRAPH.as_bytes());
        let rep = check_dir(&d);
        assert!(rep.passes(), "{:?}", rep.errors);
        write(&d, "graphs/broken.terrain.json", b"{\"nodes\": 3}");
        write(&d, "notes.exe", b"x");
        write(&d, ".hidden", b"x");
        let rep = check_dir(&d);
        assert_eq!(rep.errors.len(), 3, "{:?}", rep.errors);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn kinds_to_come_are_refused_and_code_keeps_to_the_sandbox() {
        let d = temp("extension");
        write(&d, MANIFEST, manifest("extension", r#","entry":"main.lua","permissions":["map.read","map.write"]"#).as_bytes());
        write(&d, "main.lua", b"-- io.write in a comment is fine\nlocal f = io.open('x')\n--[[ os.exit()\n]] os.remove('y')\n");
        let rep = check_dir(&d);
        assert_eq!(rep.errors.len(), 3, "{:?}", rep.errors);
        assert!(rep.errors.iter().any(|e| e.contains("later version of the Extension API")));
        assert!(!Kind::Shader.supported() && Kind::Extension.supported() && Kind::BrushPack.supported());
        write(&d, MANIFEST, manifest("extension", r#","entry":"main.lua","permissions":["map.read","export.hooks"]"#).as_bytes());
        write(&d, "main.lua", b"massif.on_export_chunk(function(chunk) end)\n");
        assert!(check_dir(&d).passes(), "{:?}", check_dir(&d).errors);
        write(&d, MANIFEST, manifest("architecture-pack", r#","entry":"main.lua","permissions":[]"#).as_bytes());
        assert!(check_dir(&d).errors.iter().any(|e| e.contains("later version")));
        write(&d, MANIFEST, manifest("extension", "").as_bytes());
        assert!(!check_dir(&d).passes());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn presets_are_grounds_of_the_pattern_tool_and_villages_stay_unlisted() {
        let d = temp("preset");
        write(&d, MANIFEST, manifest("preset", "").as_bytes());
        write(&d, "README.md", b"# Grounds");
        assert!(!check_dir(&d).passes(), "a preset package holds presets");
        write(&d, "presets/pattern/tundra.json", br#"{"name":"Tundra","pattern":{"scale":12.0},"terrains":[["Snow",0.7],["Gravel",0.3]]}"#);
        let rep = check_dir(&d);
        assert!(rep.passes(), "{:?}", rep.errors);
        write(&d, "presets/pattern/bad.json", br#"{"name":"Bad","terrains":[]}"#);
        write(&d, "presets/river/r.json", br#"{"name":"R"}"#);
        assert_eq!(check_dir(&d).errors.len(), 2, "{:?}", check_dir(&d).errors);
        std::fs::remove_dir_all(d).unwrap();
        assert!(Kind::Preset.supported() && Kind::Preset.comes_with().is_none());
        assert_eq!(Kind::ALL.iter().filter(|k| !k.listed()).count(), 2);
        assert!(!Kind::VillagePack.listed() && !Kind::ArchitecturePack.listed() && Kind::Shader.listed());
    }

    #[test]
    fn manifests_refuse_unknown_fields_and_closed_licences() {
        assert!(Manifest::parse(manifest("brush-pack", r#","license":"MIT""#).as_bytes()).is_err());
        assert!(Manifest::parse(manifest("palette-pack", "").as_bytes()).is_err());
        let m = Manifest::parse(manifest("brush-pack", "").as_bytes()).unwrap();
        let mut rep = Report::default();
        check_manifest(&mut rep, &Manifest { licence: "CC-BY-ND-4.0".into(), ..m.clone() });
        assert!(rep.errors.iter().any(|e| e.contains("share")));
        let mut rep = Report::default();
        check_manifest(&mut rep, &Manifest { entry: Some("main.lua".into()), ..m });
        assert_eq!(rep.errors.len(), 1);
    }

    #[test]
    fn a_cover_is_read_checked_and_optional() {
        // A manifest written before covers is read as it was.
        let old = Manifest::parse(manifest("brush-pack", "").as_bytes()).unwrap();
        assert!(old.cover.is_none());
        let m = Manifest::parse(manifest("brush-pack", r#","cover":{"show":"brushes/snowflake.png","facts":["6 brushes","Sculpt + paint"]}"#).as_bytes()).unwrap();
        let c = m.cover.clone().unwrap();
        assert_eq!((c.show.as_deref(), c.facts.len()), (Some("brushes/snowflake.png"), 2));
        // Written back the same; an unknown key of the cover refused.
        assert_eq!(Manifest::parse(&serde_json::to_vec(&m).unwrap()).unwrap(), m);
        assert!(Manifest::parse(manifest("brush-pack", r#","cover":{"picture":"a.png"}"#).as_bytes()).is_err());
        let mut rep = Report::default();
        check_manifest(&mut rep, &m);
        assert!(rep.errors.is_empty(), "{:?}", rep.errors);
        for bad in [r#"{"facts":["a","b","c","d"]}"#, r#"{"facts":["a fact far too long for a chip"]}"#, r#"{"facts":[" "]}"#, r#"{"show":"../brush.png"}"#] {
            let m = Manifest::parse(manifest("brush-pack", &format!(r#","cover":{bad}"#)).as_bytes()).unwrap();
            let mut rep = Report::default();
            check_manifest(&mut rep, &m);
            assert_eq!(rep.errors.len(), 1, "{bad}: {:?}", rep.errors);
        }
        // Trees name the tree; other kinds a file the package holds.
        let m = Manifest::parse(manifest("tree-pack", r#","cover":{"show":"Alpine fir (tall)"}"#).as_bytes()).unwrap();
        let mut rep = Report::default();
        check_manifest(&mut rep, &m);
        assert!(rep.errors.is_empty(), "{:?}", rep.errors);
        let d = temp("cover");
        write(&d, MANIFEST, manifest("graph-template", r#","cover":{"show":"graphs/missing.terrain.json"}"#).as_bytes());
        write(&d, "README.md", b"# Test");
        write(&d, "graphs/winter.terrain.json", GRAPH.as_bytes());
        let rep = check_dir(&d);
        assert!(rep.errors.iter().any(|e| e.contains("does not hold")), "{:?}", rep.errors);
        write(&d, MANIFEST, manifest("graph-template", r#","cover":{"show":"graphs/winter.terrain.json"}"#).as_bytes());
        assert!(check_dir(&d).passes());
        std::fs::remove_dir_all(d).unwrap();
    }
}
