//! Reading what the index names: over HTTPS, or from the disk for a local
//! index (a path, or `file://`). A relative location is read beside the
//! index.

use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

/// `location` read relative to `base` (the index's own location) when it
/// is relative.
pub fn resolve(location: &str, base: &str) -> String {
    if location.contains("://") || location.starts_with('/') || base.is_empty() {
        return location.to_owned();
    }
    if base.contains("://") && !base.starts_with("file://") {
        let dir = base.rsplit_once('/').map_or(base, |(d, _)| d);
        return format!("{dir}/{location}");
    }
    let base = base.strip_prefix("file://").unwrap_or(base);
    PathBuf::from(base).parent().map_or_else(|| PathBuf::from(location), |d| d.join(location)).to_string_lossy().into_owned()
}

fn is_http(location: &str) -> bool {
    location.starts_with("https://") || location.starts_with("http://")
}

/// The bytes at `location`, at most `max` of them; `progress` is told how
/// many have come so far.
pub fn fetch(location: &str, max: u64, progress: &mut dyn FnMut(u64)) -> Result<Vec<u8>, String> {
    let mut reader: Box<dyn Read> = if is_http(location) {
        if location.starts_with("http://") {
            return Err(format!("{location} is not HTTPS"));
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_body(Some(Duration::from_secs(120)))
            .user_agent(format!("Massif/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        let answer = agent.get(location).call().map_err(|e| e.to_string())?;
        Box::new(answer.into_body().into_reader())
    } else {
        let path = location.strip_prefix("file://").unwrap_or(location);
        Box::new(std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?)
    };
    let mut out = Vec::new();
    let mut buf = vec![0u8; 64 << 10];
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if out.len() as u64 + n as u64 > max {
            return Err(format!("{location} is larger than it should be ({} KB at most)", max >> 10));
        }
        out.extend_from_slice(&buf[..n]);
        progress(out.len() as u64);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_locations_are_read_beside_the_index() {
        assert_eq!(resolve("a.zip", "https://x.io/ext/index.json"), "https://x.io/ext/a.zip");
        assert_eq!(resolve("https://y.io/a.zip", "https://x.io/index.json"), "https://y.io/a.zip");
        assert_eq!(resolve("dist/a.zip", "/tmp/site/index.json"), "/tmp/site/dist/a.zip");
        assert_eq!(resolve("a.zip", "file:///tmp/site/index.json"), "/tmp/site/a.zip");
    }
}
