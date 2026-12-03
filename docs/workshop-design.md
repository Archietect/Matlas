# Workshop v1.4: design

The Workshop of 1.4, free: where the community's content is discovered and
installed from Massif, the packages it installs, the community repository
that publishes them (`M-U-C-K-A/Massif-extensions`). The package format is in
[packages.md](packages.md); this page is how Massif implements it. The
direction note (sections 24 *Workshop* and 25 *Asset Library*) is the
authority.

What it is not: payment, accounts, ratings, comments, uploads from the app.
Those come with the paid phase and are left out on purpose.

## Fixed points (from the direction note)

- Three workspaces, no fourth. The Workshop is a window over them, opened
  by the **Workshop** button at the top right, beside Versions, and by
  *File ▸ Workshop…*.
- Its categories: Village Packs, Architecture Packs, Structures, Brushes,
  Trees, Materials, Presets, Node graphs, Shaders, Extensions, Maps. In 1.4
  the ones whose format is stable are published (Brushes, Trees, Materials,
  Node graphs, Structures, Maps); Village and Architecture Packs are listed as
  coming with 1.5, whose villages define them; Presets, Shaders and Extensions
  later.
- The **Workshop discovers and installs**; the **Asset Library** consults and
  uses what is installed. Its *Installed* tab only lists packages to update
  or remove them.
- Packs declare their dependencies; installing one installs them.
- Publishing is never a button in the app: a pull request, with metadata,
  description, previews, an automatic check and a maintainer's review.
- A package update never changes a map silently.

## The window (built)

A dialog of the app's kind (`app::modal`), sized to the window (600 to 1040
points wide). Two columns, as the help has them: the sections on the left
(*Browse*, *Installed*, *Updates* when there are any, then the categories),
the content on the right.

```
┌ Workshop ───────────────────────────────────── [ Search the Workshop ] ✕ ┐
│  Browse            │  ╭──────────────────╮ ╭──────────────────╮           │
│  Installed     2   │  │ BRUSHES       ✳  │ │ NODE GRAPH   ▭─▭ │           │
│  Categories        │  │ Winter Brushes ✳ │ │ Winter Colours ▭ │           │
│  Village Packs     │  │ by Massif     ✳  │ │ by Massif    ▭─▭ │           │
│  Structures        │  │ (6 brushes)(CC0) │ │ (3 composites)   │           │
│  Brushes           │  │ BRUSHES (ghost)  │ │ GRAPH (ghost)    │           │
│  Trees · Materials │  ╰──────────────────╯ ╰──────────────────╯           │
│                    │  Official  [Install]  Official  ✓ Installed           │
│  Node graphs · …   │                                                       │
│  Updated 2 min ago ⟳                                                       │
└──────────────────────────────────────────────────────────────────────────┘
```

- **Cards**: a cover Massif draws from the package's metadata
  (`workshop_cover`, the design "Workshop cover v2" of the Figma file
  *Massif · Workshop covers*), then under it the pills (*Official*,
  *Certified*, *Needs mods*, *Local*) and one action: *Install*, a progress
  bar, *Installed*, *Update*, *Coming later* or *Needs Massif X*; the
  summary is the card's tooltip. The cover is 16:9, radius
  `theme::CARD_RADIUS`, dark in both themes like a poster: the kind in small
  capitals in its colour (map `#58B39A`, brushes `#F08A3C`, trees `#5FB878`,
  materials `#B07A55`, node graph `#8B7CF6`, structures `#8FA3B8`, village
  pack `#D9A441`, architecture `#C9B48A`, preset `#4FB3B0`, shader
  `#E07AB8`, extension `#5B9BE8`), the title in large bold (two lines at
  most), "by" the creator, up to three chips, a ghost word along the bottom
  edge cut by it, and on the right a drawing of the kind that bleeds off the
  edge (see `docs/packages.md`, *The card*). Sizes are the design's
  (1200 × 675) scaled to the card, never under 8.5 points for the kind, 15
  for the title, 9.5 for the chips (`workshop_cover::Layout`). High contrast
  keeps the colour of the kind only for the kind and the drawing, black and
  white elsewhere. The package's own pictures stay on its page.
- **Cover data**: what a drawing needs (a brush's image, a map's heights, a
  texture, a graph's node count, an extension's first lines, what the
  package holds counted) is read on a thread, from the installed folder or
  from `cover.art` in the index (a brush pack falls back on its icon, read
  against its background), and kept in memory per `id@version` and as a PNG
  in `<packages>/covers/` for the next start. Structures are drawn in
  elevation for now: a path-traced studio render of the schematic from the
  Render side is to come.
- **A package's page**: back arrow, name, facts (authors, category, licence,
  version, size), the previews one at a time, the README rendered by the
  help's Markdown, a well of details (works with, Minecraft, needs, mods,
  installed version, tags, source), *Remove…* once installed.
- **Installed**: the same cards, as Browse. **Updates**: rows (icon, name,
  versions, category, action).
- **States**: offline (the list read last, "Offline: the list is from…"),
  first read (a message), errors on install as the app's notices.
- **Updates outside the window**: the index is read at start when older than
  a day; a dot on the Workshop button when an installed package has an update.

## The Asset Library (to do, 1.4 or 1.5)

One shared component that shows what is available locally — installed
packages, Massif's own content, the user's own creations and favourites —
filtered by the context that opens it, instead of a library per tool:

- in 1.5, the Village tool on Village Packs and the Building tool on
  Architecture Packs, Structures and building models;
- the Structures tool on Structures;
- the brushes panel on Brushes; the Packs panel on Trees and Materials;
- the Terrain Generator's *New from template* on Node graphs (whose
  composites the Node Library already offers);
- *File ▸ Open* or the home screen on Maps.

It reuses the Workshop's card and row widgets (`workshop::card_ui`,
`list_row`, moved to a shared module), reads `massif_packages::Store` and
Massif's built-in content through one trait (`AssetSource`: name, category,
picture, folder), and returns the item picked to the tool. Until it comes,
the tools read installed packages directly (brushes, trees, materials,
composites); structures, node graphs and maps are installed and kept for it.
Estimate: 6 h for the component and the four first contexts.

## The Rust side

### Crates

| Where | What |
|---|---|
| `massif-core::package` (new module) | The manifest (`Manifest`, serde, the same rules as `massif_pkg.py`), versions and ranges (the `semver` crate, already in `Cargo.lock`), `Kind`, `Permission`, the check of a package folder (`check(dir) -> Report`). No network, no UI. |
| `massif-core::zip` (moved out of `pack_file.rs`) | The hand-written, checked zip reader and writer of `.massifpack`, made public for packages: entry count, sizes, inflate ratio, names. `pack_file` uses it from there. |
| `massif-packages` (new crate) | The store on disk and the registry: `Store` (install, update, remove, list, verify), `Index` (parse, search, resolve dependencies), the download with `ureq` (already a dependency of the app), SHA-256 with `ring` (already in the tree through rustls). No egui. Tested without a network with a local index and zips. |
| `massif-cli` | `check-package <folder>` (prints what `massif_pkg.py check` prints; the CI may switch to it once a release ships it), `package pack <folder>`, `package install <id> [--version V]`, `package list`. |
| `massif-app::workshop` | The Workshop window, the top bar's button, the background refresh, and the list of what is installed that the tools read. |
| `massif-app` tools | The brushes panel (brush packs), the Packs panel (trees, materials), the Node Library (node graphs' composites) read what is installed through `workshop::installed(kind)`, until the Asset Library serves them. |
| `massif-script` | Permissions applied to package code (below). |

### The store

```rust
pub struct Store { root: PathBuf /* <data>/packages */, state: Installed }
pub struct Installed { pub packages: BTreeMap<Id, InstalledPackage> }   // installed.json
pub struct InstalledPackage { pub version: Version, pub sha256: [u8; 32], pub source: Source, pub permissions: Vec<Permission>, pub installed: u64 }
pub enum Source { Index { url: String }, Local }

impl Store {
    pub fn open(root: PathBuf) -> io::Result<Self>;
    pub fn list(&self) -> impl Iterator<Item = (&Id, &InstalledPackage, &Manifest)>;
    pub fn dir(&self, id: &Id) -> Option<PathBuf>;                 // the active version's folder
    pub fn items(&self, kind: Kind) -> Vec<Item>;                   // what tools show
    pub fn plan(&self, index: &Index, id: &Id, version: Option<&Version>) -> Result<Plan, ResolveError>;
    pub fn install(&mut self, plan: &Plan, progress: &dyn Fn(f32)) -> Result<(), InstallError>;
    pub fn remove(&mut self, id: &Id) -> Result<(), RemoveError>;  // refused while a dependant is installed
    pub fn verify(&self, id: &Id) -> Result<(), VerifyError>;       // files against the manifest and the zip's sha256
}
```

**Install**, for each package of the plan, dependencies first:

1. Download the zip from the index's `url` to `<data>/packages/.partial/<id>-<version>.zip`
   with `ureq`, refusing more bytes than the index's `size` (and than 64 MB),
   reporting progress.
2. Hash while downloading (`ring::digest::SHA256`); a different hash is an
   error and the file is deleted. Nothing else of the package has been
   written.
3. Unpack with `massif_core::zip` into `.partial/<id>-<version>/`: at most
   2048 entries, 32 MB each, 64 MB in all, each name checked as the manifest's
   paths are (no `..`, no absolute path, no `\`, no hidden name, no link, no
   case clash), each entry inflating to what it says.
4. Check the folder with `package::check`; its manifest's id and version must
   be the index's.
5. `rename` the folder to `packages/<id>/<version>/` (one atomic step), then
   write `installed.json` through `massif_core::atomic`. A crash between leaves
   an unused folder that the next start removes.

**Update** installs the new version beside the old and switches
`installed.json`; the old folder goes at the next start if no open map uses
it. **Remove** deletes `packages/<id>/` and the entry; `package-data/<id>/`
only on request.

**Verify** runs on demand (the Installed list's *Check files*) and when a
package fails to load: the files against the manifest, and the zip's hash
recomputed by packing the folder the same way the repository does (the zip is
deterministic), so that a changed file is found without keeping the zip.

### The index

```rust
pub struct Index { pub packages: Vec<IndexPackage>, pub generated: String }
pub fn fetch(url: &str, cache: &Path) -> Result<Index, FetchError>;   // ETag/If-Modified-Since, cached
```

Read from `https://m-u-c-k-a.github.io/Massif-extensions/index.json` (a
constant, overridable by `MASSIF_PACKAGE_INDEX` for tests and mirrors), at
most 8 MB, cached in the data folder with the time read. The integrity of the
packages rests on the index (HTTPS from GitHub Pages) and the SHA-256 it
gives. A signature of the index (minisign, a key in the app) is the next step
when there is money or code worth stealing: it is planned for the paid phase.

A version may carry `cover`: `{ "art": <the file the manifest's cover.show
names, published beside the icon>, "show": <a tree's name>, "facts": [...] }`;
indexes without it are read as before.

Dependencies are resolved by taking, for each id, the newest non-yanked
version that every range accepts and whose `massif` range accepts the running
version; when none does, the plan fails naming the packages that disagree.

### Maps and packages (to do)

`World` gets `packages: BTreeMap<Id, Version>` (saved in the `.massif`, empty
for old maps, ignored by old versions of Massif): what the map's content came
from (a village theme, a structure, an object layer from a tree pack). On
opening, a missing package shows a bar *This map uses Alpine Hamlet 1.0.0.
Install it?*; the map opens and works without it, with what it already holds.

### Code: sandbox and permissions

Package code (`script`, later `extension`) runs in the existing Luau runtime
of `massif-script` (mlua with `luau`), which already gives: no `io`, no
`os.execute`, no `require` of files, a read-only global environment, files
through `Access` only. Packages add:

- **Access** built from the manifest: the package's folder read only, its
  `package-data/<id>/` read-write, the user's pick only with `files.pick`,
  saves only with `files.saves`; nothing else, whatever a parameter says.
- **API by permission**: the `massif.map` table exists only with `map.read`
  (its writing functions only with `map.write`); registering nodes, tools and
  export steps only with their permission. Missing ones are absent, not
  erroring, so the API is discoverable.
- **Limits**: Luau's interrupt callback checks a time budget per call (a
  second for a UI callback, the user's patience for a script run, with a
  *Stop* button) and mlua's memory limit (256 MB per package), so a stuck or
  greedy script stops alone without taking the app with it.
- **No network and no processes**, ever, for any package.
- **Consent**: the permissions are shown before install and on any update
  that adds one; `installed.json` keeps what was agreed, and the runtime
  grants only that.

### Developer mode

With Settings ▸ Developer mode on, the Installed list gets *Open the packages
folder* and *Reload packages*: a folder dropped into `packages/<id>/dev/`
loads as a *Local* package, checked the same way, so creators test before
they open a pull request.

## Status (2026-12-02)

Built: `massif-core::zip`, `massif-core::package`, the `massif-packages`
crate (index, store, install, update, remove, verify), `massif-cli
check-package` and `package`, the Workshop window and button, the tools
reading brushes, trees and materials, and the Node Library
offering the composites of installed node graphs (copied into the graph when
picked). Tested end to end against
the published index.

Left, in order: the Asset Library (above), maps recording the packages they
use, *Get more…* links from the tools into the Workshop on their category,
architecture packs with the Building tool (1.5), extensions with the
Extension API, presets and shaders.

## Decisions taken (2026-12-02)

1. **Repository**: `M-U-C-K-A/Massif-extensions`. It is created and made
   public only on the user's go; until then the app reads a local or test
   index (`MASSIF_PACKAGE_INDEX`).
2. **Index**: on that repository's own Pages,
   `https://m-u-c-k-a.github.io/Massif-extensions/index.json`.
3. **Licences**: only licences that allow redistribution (no NoDerivatives,
   no "use only"); the repository's tooling is MIT.
4. **Moderation**: every pull request looked at by a maintainer before it is
   merged, at launch (CODEOWNERS).
5. **Namespaces**: first come, first served, except names reserved for known
   creators and mods (`reserved.json`).
6. **Certified**: reviews done by Claude sessions, approved by the user.
7. **Official content**: CC0 for brushes, CC-BY-4.0 for builds.
8. **Name and categories** (the direction note, sections 24 and 25): the
   *Workshop*, whose categories are Village Packs, Architecture Packs,
   Structures, Brushes, Trees, Materials, Presets, Node graphs, Shaders,
   Extensions and Maps. SatMap palettes are not Workshop content. The
   Workshop discovers and installs; the Asset Library consults and uses.
