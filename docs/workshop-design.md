# Workshop v0: design (1.4)

The free marketplace of 1.4: the **Extensions** page in Massif, the
packages it installs, the community repository that publishes them. The
package format is in [packages.md](packages.md); this page is how Massif
implements it, for the sessions that build it after the 1.3 tag.

What it is not: payment, accounts, ratings, comments, uploads from the app.
Those come with the paid phase (an API on a server, storage, Stripe Connect)
and are left out on purpose; nothing below closes the door to them.

## Fixed points (from the direction note)

- Three workspaces, no fourth. The Workshop is a **window**, as Settings is:
  opened from the menu bar (*Window ▸ Extensions…*, also *Help ▸ Get more
  content…*), from the home screen (a link under the recent maps), and from
  each tool's library (*Get more…* at the end of the brushes panel, SatMap's
  palette list, the village brush's packs).
- The **Workshop** finds and installs; the **Asset Library** is what is
  installed, shown by each tool filtered to its kind. v0 needs no new Asset
  Library window: each tool's existing list gets the installed packages'
  items, under the package's name.
- Publishing is never a button in the app: it is a pull request, checked and
  looked at by a maintainer.
- A package update never changes a map silently: maps record the package
  versions they use.

## The window

A floating window of the app's kind (`app::modal` is for dialogs; this is a
panel window like the Object window), 880 × 600 by default, resizable, its
size and place remembered. Two columns: a narrow list of sections on the left,
the content on the right, as Settings has it.

```
┌ Extensions ────────────────────────────────────────────────────────────── ✕ ┐
│                     │  [ Search packages…            ]   (All kinds ▾)       │
│  Browse             │                                                        │
│  Installed      3   │  ╭──────────────────────╮ ╭──────────────────────╮     │
│  Updates        1   │  │ [ preview 16:9     ] │ │ [ preview 16:9     ] │     │
│                     │  │ Christmas Brushes    │ │ Winter Palettes      │     │
│  ─────────────      │  │ Massif · Brush pack  │ │ Massif · Palettes    │     │
│  Brush packs        │  │ A snowflake, a star… │ │ Three SatMap palet…  │     │
│  Palettes           │  │            [Install] │ │          ✓ Installed │     │
│  Layer packs        │  ╰──────────────────────╯ ╰──────────────────────╯     │
│  Village packs      │  ╭──────────────────────╮ ╭──────────────────────╮     │
│  Graph templates    │  │ …                    │ │ …                    │     │
│  Scripts            │                                                        │
│  Extensions         │                                                        │
│                     │                                                        │
│  ─────────────      │                                                        │
│  Updated 2 min ago ⟳│                                                        │
└─────────────────────┴────────────────────────────────────────────────────────┘
```

- **Left column**: `Browse`, `Installed` (count), `Updates` (count, hidden
  at 0), then the kinds as filters. Selected row: the accent's soft fill, as
  the Settings pages. At the bottom, when the index was read and a refresh
  button (frameless, an icon).
- **Search**: `widgets::search`, matches name, summary, tags and authors,
  case and accents ignored. The kind filter is a `widgets::combo`; the left
  column's kinds set it too.
- **Cards**: a grid of cards two to four wide as the window allows, each the
  package's first preview (or its icon on a neutral fill), name, author and
  kind on one muted line, the summary on two lines at most, and one action
  at the bottom right. Card radius `theme::CARD_RADIUS` (12); the preview inset
  4 points with `theme::TILE_RADIUS` (8), the nested-radius rule (outer −
  padding); a hairline border, no shadow. Marks as `theme::PILL` pills before the kind: **Official** (namespace
  `massif`), **Certified**, **Needs mods** (a mod listed). Neutral greys,
  the accent only for the primary action.
- **Action**: `Install`; while installing, `widgets::progress` in its place
  with the percentage; `Installed` (muted, with a check) or `Update` (accent)
  once installed; `Needs Massif 1.5` (disabled) when the `massif` range
  excludes this version.

### A package's page

Clicking a card opens its page in the right column (a back arrow returns to
the list, the list's scroll kept):

```
│  ←  Christmas Brushes                                     [ Install ]        │
│     Massif · Brush pack · CC0-1.0 · 1.0.0 · 42 KB        Official            │
│  ┌──────────────────────────────────────────────────────┐                    │
│  │                 preview (‹ 1 / 2 ›)                    │                    │
│  └──────────────────────────────────────────────────────┘                    │
│  README, rendered (headings, lists, links, code)                             │
│                                                                              │
│  ╭ Details ───────────────────────────────────────────╮                      │
│  │ Works with        Massif 1.4 and later              │  (widgets::well,    │
│  │ Minecraft         1.17 and later                    │   widgets::row)     │
│  │ Needs             Winter Palettes 1.x (installs it) │                      │
│  │ Mods              Conquest Reforged — open its page │                      │
│  │ May               Read the open map · Change it     │  ← code only        │
│  │ Versions          1.0.0 (installed) · 0.9.0         │                      │
│  │ Source            github.com/…                       │                      │
│  ╰─────────────────────────────────────────────────────╯                     │
```

- Install / Update / Remove at the top right; Remove is a frameless command
  that asks through `app::modal` (*Remove Christmas Brushes? Maps that use it
  keep what they hold.*).
- For code, the permissions in plain words in the well, and on Install a
  dialog that lists them again with *Install* and *Cancel*; an update that
  asks for more lists only the new ones.
- An uncertified code package says so in one muted line under the title
  (*Not reviewed by Massif: it was checked automatically only.*), not in a
  warning colour.
- The README is rendered by the help's small Markdown renderer (`help.rs`:
  headings, lists, tables, bold, code), extended with links that open in the
  browser; images in a README are not fetched (v0).

### Installed and Updates

The same list as rows instead of cards (icon, name, version, kind, size,
action), with `Update all` at the top of Updates. A package installed by hand
(a folder dropped into `packages/`, see *Developer mode* below) shows with a
*Local* pill and no update.

### States

- **Offline or GitHub unreachable**: the last index read is shown (cached),
  with *Offline: the list is from <date>* above it; Installed works fully.
- **First open without a cache**: a spinner in the content, no skeletons;
  after 10 s, the error and a *Try again* button.
- **Errors** on install go to the app's toasts at the bottom right
  (*Christmas Brushes could not be installed: the file is not what the index
  says. Nothing was changed.*), never a modal.
- **Reduce motion**: no spinner animation (a static icon and the text), the
  progress bar shows the figures.

### Accessibility and size

High contrast from `theme::Palette::of(ui)`; every control reachable by Tab;
the text sizes of Settings ▸ Accessibility; cards keep their text legible at
the smallest width (two columns at 600 px, then one).

### Updates outside the window

At start, once a day (as the app's own update check, `update.rs`, in the same
background thread and cache style), the index is read; when an installed
package has an update, a dot on *Window ▸ Extensions…* and a count on the
Updates row. Never an automatic update.

## The Rust side

### Crates

| Where | What |
|---|---|
| `massif-core::package` (new module) | The manifest (`Manifest`, serde, the same rules as `massif_pkg.py`), versions and ranges (the `semver` crate, already in `Cargo.lock`), `Kind`, `Permission`, the check of a package folder (`check(dir) -> Report`). No network, no UI. |
| `massif-core::zip` (moved out of `pack_file.rs`) | The hand-written, checked zip reader and writer of `.massifpack`, made public for packages: entry count, sizes, inflate ratio, names. `pack_file` uses it from there. |
| `massif-packages` (new crate) | The store on disk and the registry: `Store` (install, update, remove, list, verify), `Index` (parse, search, resolve dependencies), the download with `ureq` (already a dependency of the app), SHA-256 with `ring` (already in the tree through rustls). No egui. Tested without a network with a local index and zips. |
| `massif-cli` | `check-package <folder>` (prints what `massif_pkg.py check` prints; the CI may switch to it once a release ships it), `package pack <folder>`, `package install <id> [--version V]`, `package list`. |
| `massif-app::workshop` (new module) | The window above; each tool's *Get more…* link; the background refresh. |
| `massif-app` tools | Brushes, SatMap palettes, Packs panel, village brush read installed packages of their kind through `Store::items(kind)`. |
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

Dependencies are resolved by taking, for each id, the newest non-yanked
version that every range accepts and whose `massif` range accepts the running
version; when none does, the plan fails naming the packages that disagree.

### Maps and packages

`World` gets `packages: BTreeMap<Id, Version>` (saved in the `.massif`, empty
for old maps, ignored by old versions of Massif): what the map's content came
from (a palette in a graph, a village theme, an object layer from a layer
pack). On opening, a missing package shows a bar *This map uses Winter
Palettes 1.0.0. Install it?*; the map opens and works without it, with what
it already holds. The terrain graph names palettes `<id>/<palette>` and
keeps the version beside it.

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

## The 1.4 work, after the 1.3 tag

Estimates are in focused sessions' hours, building included.

| # | Work | Estimate | Depends on |
|---|---|---|---|
| 1 | `massif-core::package`: manifest, kinds, permissions, ranges, `check`, tests against the example packages | 3 h | — |
| 2 | `massif-core::zip` out of `pack_file.rs`, made public, `pack_file` on it, tests unchanged | 1.5 h | — |
| 3 | `massif-packages`: store, index, resolve, install/update/remove/verify, with a local index in tests (no network) | 5 h | 1, 2 |
| 4 | `massif-cli check-package`, `package pack/install/list` | 1.5 h | 1, 3 |
| 5 | Tools read installed packages: brushes (a group per package), SatMap palettes (with ids saved in graphs), Packs panel (layer packs), village brush, graph templates | 4 h | 3 |
| 6 | The Extensions window: browse, search, cards, package page, Installed, Updates, states, offscreen renders at 1× and 2× | 6 h | 3 |
| 7 | Map ↔ packages: `World.packages`, the missing-package bar | 2 h | 3, 5 |
| 8 | Script packages through Run Script with the manifest's permissions and limits | 3 h | 1, 3 |
| 9 | Docs: `docs/packages.md` updated with what shipped, help.md, guide; release note | 1.5 h | all |
| 10 | Repository online: create `Massif-extensions`, push, enable Pages from `gh-pages`, first publish run, branch protection | 0.5 h (user's go) | user |
| 11 | Christmas content: the Christmas Market's houses, chapel and tavern (1.0.0), a winter graph template, a Christmas brush or two more | 3 h | 10 |
| 12 | End-to-end test on the real index: install, update, remove on macOS, Windows (CI) and Linux (CI) | 1.5 h | all |

About 32 hours of work. With three or four sessions in parallel (1–2, then
3–4 and 11, then 5, 6, 7, 8 side by side), it fits from the 1.3 tag to
Saturday 5 December if the tag lands on 3 December. If it slips, the cut
line is: 8 (script packages) and the Updates page wait for 1.4.1; browsing,
installing and the Christmas content ship.

Extensions with an API of their own (nodes, tools, export steps such as
Water Levels) are after 1.4: the format and the check already reserve them.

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
7. **Official content**: CC0 for brushes and palettes, CC-BY-4.0 for builds.
