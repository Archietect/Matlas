//! `index.json`: every package of the community repository and its
//! versions, as the repository's publish workflow writes it.

use massif_core::package::{Author, Id, Kind, Mod, Permission, parse_version, satisfies};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The largest index read.
pub const MAX_INDEX_BYTES: u64 = 8 << 20;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Index {
    pub format: u32,
    #[serde(default)]
    pub generated: String,
    pub packages: Vec<IndexPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexPackage {
    pub id: Id,
    pub name: String,
    pub summary: String,
    pub kind: Kind,
    #[serde(default)]
    pub authors: Vec<Author>,
    #[serde(default)]
    pub licence: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub latest: String,
    #[serde(default)]
    pub official: bool,
    /// When its first version was published (RFC 3339).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub created: String,
    /// The share of 👍 among its votes on GitHub, 0 to 1 (none without
    /// votes), the votes, and the page to vote on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<f32>,
    #[serde(default)]
    pub votes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<String>,
    pub versions: Vec<IndexVersion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexVersion {
    pub version: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub summary: String,
    pub massif: String,
    #[serde(default)]
    pub minecraft: Option<String>,
    #[serde(default)]
    pub dependencies: BTreeMap<Id, String>,
    #[serde(default)]
    pub mods: Vec<Mod>,
    #[serde(default)]
    pub permissions: Vec<Permission>,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub published: String,
    #[serde(default)]
    pub certified: bool,
    #[serde(default)]
    pub yanked: bool,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub previews: Vec<String>,
    #[serde(default)]
    pub readme: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// What the card's cover shows, as the publish workflow copies it from
    /// the manifest (absent from indexes written before covers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<IndexCover>,
}

/// A version's `cover` in the index: the manifest's facts, and the file its
/// `show` names, copied beside the icon so that a card can be drawn before
/// the package is installed.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct IndexCover {
    /// The file the cover draws (a URL or a path from the index).
    #[serde(default)]
    pub art: Option<String>,
    /// The tree shown, for a tree pack (its name).
    #[serde(default)]
    pub show: Option<String>,
    #[serde(default)]
    pub facts: Vec<String>,
}

impl IndexVersion {
    pub fn semver(&self) -> Option<semver::Version> {
        parse_version(&self.version)
    }

    /// Whether Massif `running` can use it.
    pub fn works_with(&self, running: &semver::Version) -> bool {
        satisfies(running, &self.massif)
    }
}

impl Index {
    /// Read an index. A package this Massif cannot read (a category it does
    /// not know, from a later version or withdrawn) is left out, not the
    /// whole list.
    pub fn parse(bytes: &[u8]) -> Result<Index, String> {
        #[derive(Deserialize)]
        struct Raw {
            format: u32,
            #[serde(default)]
            generated: String,
            packages: Vec<serde_json::Value>,
        }
        let raw: Raw = serde_json::from_slice(bytes).map_err(|e| format!("the index cannot be read: {e}"))?;
        if raw.format != 1 {
            return Err(format!("the index is of format {}: update Massif to read it", raw.format));
        }
        let packages = raw.packages.into_iter().filter_map(|p| serde_json::from_value(p).ok()).collect();
        Ok(Index { format: raw.format, generated: raw.generated, packages })
    }

    pub fn find(&self, id: &Id) -> Option<&IndexPackage> {
        self.packages.iter().find(|p| &p.id == id)
    }

    /// The packages matching `query` (in their name, summary, tags, authors
    /// or id, case ignored) and of `kind` when given, official first, then
    /// by name; none whose every version is yanked.
    pub fn search(&self, query: &str, kind: Option<Kind>) -> Vec<&IndexPackage> {
        let words: Vec<String> = query.split_whitespace().map(fold).collect();
        let mut out: Vec<&IndexPackage> = self
            .packages
            .iter()
            .filter(|p| kind.is_none_or(|k| p.kind == k))
            // Withdrawn: every version yanked.
            .filter(|p| p.versions.iter().any(|v| !v.yanked))
            .filter(|p| {
                let hay = fold(&format!("{} {} {} {} {}", p.name, p.summary, p.tags.join(" "), p.authors.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(" "), p.id));
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .collect();
        out.sort_by(|a, b| b.official.cmp(&a.official).then_with(|| fold(&a.name).cmp(&fold(&b.name))));
        out
    }
}

fn newest<'a>(vs: &[&'a IndexVersion]) -> Option<&'a IndexVersion> {
    vs.iter().copied().max_by(|a, b| a.semver().cmp(&b.semver()))
}

/// Lowercase, accents left out: what search compares.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            c => c,
        })
        .collect()
}

impl IndexPackage {
    /// The version to install on Massif `running`: the newest one that is
    /// not yanked and works with it, a stable one over a pre-release.
    pub fn best_for(&self, running: &semver::Version) -> Option<&IndexVersion> {
        self.matching(running, None)
    }

    /// The newest version in `range` (any when `None`) for Massif `running`.
    pub fn matching(&self, running: &semver::Version, range: Option<&str>) -> Option<&IndexVersion> {
        let ok: Vec<&IndexVersion> = self.versions.iter().filter(|v| !v.yanked && v.works_with(running) && v.semver().is_some() && range.is_none_or(|r| v.semver().is_some_and(|s| satisfies(&s, r)))).collect();
        let stable: Vec<&IndexVersion> = ok.iter().copied().filter(|v| v.semver().is_some_and(|s| s.pre.is_empty())).collect();
        newest(&stable).or_else(|| newest(&ok))
    }

    /// The newest version, whatever Massif it needs (for "Needs Massif 1.5").
    pub fn newest(&self) -> Option<&IndexVersion> {
        self.versions.iter().filter(|v| !v.yanked).max_by(|a, b| a.semver().cmp(&b.semver()))
    }

    pub fn version(&self, v: &str) -> Option<&IndexVersion> {
        self.versions.iter().find(|x| x.version == v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_of_an_unknown_kind_is_left_out_not_the_index() {
        let v = r#"{"version":"1.0.0","massif":">=1.4.0","url":"a.zip","sha256":"00","size":1}"#;
        let text = format!(r#"{{"format":1,"packages":[{{"id":"a.old","name":"Old","summary":"x","kind":"palette-pack","versions":[{v}]}},{{"id":"a.new","name":"New","summary":"x","kind":"brush-pack","versions":[{v}]}}]}}"#);
        let index = Index::parse(text.as_bytes()).unwrap();
        assert_eq!(index.packages.len(), 1);
        assert_eq!(index.packages[0].id.as_str(), "a.new");
        let yanked = text.replace(r#""size":1}]}]"#, r#""size":1,"yanked":true}]}]"#);
        assert!(Index::parse(yanked.as_bytes()).unwrap().search("", None).is_empty(), "a package withdrawn is not offered");
    }

    #[test]
    fn a_versions_cover_is_read_when_there_is_one() {
        let one = |cover: &str| format!(r#"{{"format":1,"packages":[{{"id":"massif.a","name":"A","summary":"S","kind":"brush-pack","versions":[{{"version":"1.0.0","massif":">=1.4.0","url":"a.zip","sha256":"00","size":1{cover}}}]}}]}}"#);
        let old = Index::parse(one("").as_bytes()).unwrap();
        assert!(old.packages[0].versions[0].cover.is_none());
        let new = Index::parse(one(r#","cover":{"art":"covers/a.png","facts":["6 brushes"]}"#).as_bytes()).unwrap();
        let c = new.packages[0].versions[0].cover.clone().unwrap();
        assert_eq!((c.art.as_deref(), c.facts, c.show), (Some("covers/a.png"), vec!["6 brushes".to_owned()], None));
    }
}
