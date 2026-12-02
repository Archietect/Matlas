//! The Workshop's packages on this computer: the index of the community
//! repository (what can be installed), and the store (what is installed).
//!
//! - [`Index`]: `index.json`, read from the community repository's site or,
//!   for tests and until it is published, from a local file
//!   (`MASSIF_PACKAGE_INDEX`).
//! - [`Store`]: the `packages` folder of Massif's data folder, one folder per
//!   package and version, and `installed.json`. Installing downloads the
//!   zip the index names, checks its size and SHA-256, unpacks it with
//!   `massif_core::zip`'s checks, checks the package (`massif_core::package`)
//!   and moves it into place in one rename: a package is either all there or
//!   not there.
//!
//! No egui here: the app's Extensions window and `massif-cli package` use it
//! alike.

pub mod fetch;
pub mod index;
pub mod store;

pub use index::{Index, IndexPackage, IndexVersion};
pub use store::{Entry, Origin, Plan, Store};

/// Where the index is read from once the community repository is published.
pub const DEFAULT_INDEX: &str = "https://m-u-c-k-a.github.io/Massif-extensions/index.json";

/// The index Massif reads: `MASSIF_PACKAGE_INDEX` (a URL or a file) when
/// set, `setting` when not empty, else [`DEFAULT_INDEX`].
pub fn index_location(setting: &str) -> String {
    match std::env::var("MASSIF_PACKAGE_INDEX") {
        Ok(v) if !v.trim().is_empty() => v,
        _ if !setting.trim().is_empty() => setting.trim().to_owned(),
        _ => DEFAULT_INDEX.to_owned(),
    }
}

/// This Massif's version.
pub fn running() -> semver::Version {
    semver::Version::parse(env!("CARGO_PKG_VERSION")).expect("the crate's version is semantic")
}

/// The SHA-256 of `bytes`, in lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA256, bytes).as_ref())
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Seconds since 1970.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
