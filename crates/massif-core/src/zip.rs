//! The zip format, just what Massif's own archives need: `.massifpack` files
//! and the packages of the Workshop. Writing: entries deflated, with their
//! CRC, dated 1980 so that an archive written twice is the same file.
//! Reading: entries stored or deflated, nothing else, every size checked
//! against limits the caller gives, every name a plain relative path.
//!
//! An archive comes from someone else, so nothing is trusted: the directory
//! must lie inside the file, each entry must inflate to the size it says
//! (and never past it, however much it would give) and match its CRC, and
//! the entries together may not inflate past the limit.

use std::io::{Read, Write};

/// How much an archive may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_entries: usize,
    /// The most one entry may inflate to.
    pub max_entry_bytes: u64,
    /// The most all the entries read may inflate to.
    pub max_total_bytes: u64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ZipError {
    #[error("not a zip archive")]
    NotZip,
    #[error("{0}")]
    Damaged(String),
    #[error("an entry with an unsafe name: {0:?}")]
    UnsafeName(String),
    #[error("{0}")]
    Unsupported(String),
    #[error("{0}")]
    Invalid(String),
}

fn damaged(what: impl Into<String>) -> ZipError {
    ZipError::Damaged(what.into())
}

/// An archive being written.
#[derive(Default)]
pub struct Writer {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

impl Writer {
    /// Add entry `name` (a relative path with `/`) holding `data`.
    pub fn add(&mut self, name: &str, data: &[u8]) {
        let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(data).expect("deflating in memory");
        let body = enc.finish().expect("deflating in memory");
        let mut crc = flate2::Crc::new();
        crc.update(data);
        let crc = crc.sum();
        let header = self.out.len() as u32;
        // Version 2.0, UTF-8 names, deflated, 1980-01-01 00:00.
        let common = |v: &mut Vec<u8>| {
            v.extend_from_slice(&0x0800u16.to_le_bytes());
            v.extend_from_slice(&8u16.to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes());
            v.extend_from_slice(&0x0021u16.to_le_bytes());
            v.extend_from_slice(&crc.to_le_bytes());
            v.extend_from_slice(&(body.len() as u32).to_le_bytes());
            v.extend_from_slice(&(data.len() as u32).to_le_bytes());
            v.extend_from_slice(&(name.len() as u16).to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes());
        };
        self.out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.out.extend_from_slice(&20u16.to_le_bytes());
        common(&mut self.out);
        self.out.extend_from_slice(name.as_bytes());
        self.out.extend_from_slice(&body);
        self.central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        common(&mut self.central);
        self.central.extend_from_slice(&[0; 6]); // comment, disk, internal attributes
        self.central.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        self.central.extend_from_slice(&header.to_le_bytes());
        self.central.extend_from_slice(name.as_bytes());
        self.count += 1;
    }

    /// The archive's bytes.
    pub fn finish(mut self) -> Vec<u8> {
        let offset = self.out.len() as u32;
        self.out.extend_from_slice(&self.central);
        self.out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.out.extend_from_slice(&[0; 4]);
        self.out.extend_from_slice(&self.count.to_le_bytes());
        self.out.extend_from_slice(&self.count.to_le_bytes());
        self.out.extend_from_slice(&(self.central.len() as u32).to_le_bytes());
        self.out.extend_from_slice(&offset.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out
    }
}

struct Entry {
    name: String,
    flags: u16,
    method: u16,
    crc: u32,
    compressed: u64,
    size: u64,
    header: u64,
}

/// An archive being read.
pub struct Reader<'a> {
    bytes: &'a [u8],
    entries: Vec<Entry>,
    limits: Limits,
    /// What the entries read so far inflated to.
    total: std::cell::Cell<u64>,
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, ZipError> {
    b.get(at..at.checked_add(2).ok_or_else(|| damaged("an offset"))?).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or_else(|| damaged("it is cut short"))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, ZipError> {
    b.get(at..at.checked_add(4).ok_or_else(|| damaged("an offset"))?).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| damaged("it is cut short"))
}

/// Whether an entry's name is a plain relative path: no folder above, no
/// root, no drive, no backslash, no control character.
pub fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.contains(':')
        && !name.chars().any(|c| c.is_control())
        && name.split('/').all(|part| part != ".." && part != ".")
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], limits: Limits) -> Result<Self, ZipError> {
        // The end of central directory record, in the last 64 KiB.
        let min = bytes.len().saturating_sub(22 + 0xffff);
        let eocd = (min..=bytes.len().saturating_sub(22)).rev().find(|&i| bytes.len() >= 22 && u32_at(bytes, i).ok() == Some(0x0605_4b50)).ok_or(ZipError::NotZip)?;
        let disk = u16_at(bytes, eocd + 4)?;
        let count = u16_at(bytes, eocd + 10)? as usize;
        let dir_size = u32_at(bytes, eocd + 12)? as usize;
        let offset = u32_at(bytes, eocd + 16)? as usize;
        if disk != 0 || u16_at(bytes, eocd + 8)? as usize != count {
            return Err(ZipError::Unsupported("a zip in several parts".into()));
        }
        if count == 0xffff || offset == 0xffff_ffff {
            return Err(ZipError::Unsupported("a zip64 archive".into()));
        }
        if count > limits.max_entries {
            return Err(ZipError::Invalid(format!("{count} entries, more than {}", limits.max_entries)));
        }
        if offset.checked_add(dir_size).is_none_or(|end| end > eocd) {
            return Err(damaged("its directory lies outside it"));
        }
        let mut entries: Vec<Entry> = Vec::with_capacity(count);
        let mut at = offset;
        for _ in 0..count {
            if at >= offset + dir_size || u32_at(bytes, at)? != 0x0201_4b50 {
                return Err(damaged("its directory"));
            }
            let flags = u16_at(bytes, at + 8)?;
            let method = u16_at(bytes, at + 10)?;
            let crc = u32_at(bytes, at + 16)?;
            let compressed = u32_at(bytes, at + 20)? as u64;
            let size = u32_at(bytes, at + 24)? as u64;
            let name_len = u16_at(bytes, at + 28)? as usize;
            let extra_len = u16_at(bytes, at + 30)? as usize;
            let comment_len = u16_at(bytes, at + 32)? as usize;
            let header = u32_at(bytes, at + 42)? as u64;
            let raw = bytes.get(at + 46..at + 46 + name_len).ok_or_else(|| damaged("an entry's name"))?;
            let name = std::str::from_utf8(raw).map_err(|_| ZipError::UnsafeName(String::from_utf8_lossy(raw).into_owned()))?.to_owned();
            if !safe_name(&name) {
                return Err(ZipError::UnsafeName(name));
            }
            if entries.iter().any(|e| e.name == name) {
                return Err(damaged(format!("{name:?} is in it twice")));
            }
            if compressed == 0xffff_ffff || size == 0xffff_ffff || header == 0xffff_ffff {
                return Err(ZipError::Unsupported("a zip64 archive".into()));
            }
            entries.push(Entry { name, flags, method, crc, compressed, size, header });
            at += 46 + name_len + extra_len + comment_len;
        }
        Ok(Self { bytes, entries, limits, total: std::cell::Cell::new(0) })
    }

    /// The names of the entries, in the archive's order; folders end with `/`.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|e| e.name.as_str())
    }

    /// What entry `name` says it inflates to.
    pub fn size_of(&self, name: &str) -> Option<u64> {
        self.entries.iter().find(|e| e.name == name).map(|e| e.size)
    }

    /// The bytes of entry `name`, inflated; `None` when there is none.
    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>, ZipError> {
        let Some(e) = self.entries.iter().find(|e| e.name == name) else { return Ok(None) };
        if e.flags & 1 != 0 {
            return Err(ZipError::Unsupported(format!("{name} is encrypted")));
        }
        if e.size > self.limits.max_entry_bytes {
            return Err(ZipError::Invalid(format!("{name} is larger than {} MB", self.limits.max_entry_bytes >> 20)));
        }
        if self.total.get() + e.size > self.limits.max_total_bytes {
            return Err(ZipError::Invalid(format!("it inflates to more than {} MB", self.limits.max_total_bytes >> 20)));
        }
        let h = e.header as usize;
        if u32_at(self.bytes, h)? != 0x0403_4b50 {
            return Err(damaged(format!("the header of {name}")));
        }
        let name_len = u16_at(self.bytes, h + 26)? as usize;
        let extra_len = u16_at(self.bytes, h + 28)? as usize;
        if self.bytes.get(h + 30..h + 30 + name_len) != Some(name.as_bytes()) {
            return Err(damaged(format!("the header of {name} names another entry")));
        }
        let start = h + 30 + name_len + extra_len;
        let raw = start.checked_add(e.compressed as usize).and_then(|end| self.bytes.get(start..end)).ok_or_else(|| damaged(format!("{name} is cut short")))?;
        let data = match e.method {
            0 => raw.to_vec(),
            8 => {
                // Never more than it says, however much it would give.
                let mut out = Vec::with_capacity(e.size as usize);
                flate2::read::DeflateDecoder::new(raw).take(e.size + 1).read_to_end(&mut out).map_err(|_| damaged(format!("{name} cannot be inflated")))?;
                out
            }
            m => return Err(ZipError::Unsupported(format!("{name} is compressed with method {m}"))),
        };
        if data.len() as u64 != e.size {
            return Err(damaged(format!("{name} is not the size it says")));
        }
        let mut crc = flate2::Crc::new();
        crc.update(&data);
        if crc.sum() != e.crc {
            return Err(damaged(format!("{name} fails its check (CRC)")));
        }
        self.total.set(self.total.get() + e.size);
        Ok(Some(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits { max_entries: 4, max_entry_bytes: 1 << 20, max_total_bytes: 2 << 20 };

    fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = Writer::default();
        for (name, data) in entries {
            z.add(name, data);
        }
        z.finish()
    }

    #[test]
    fn what_is_written_is_read_back_the_same_and_twice_the_same_bytes() {
        let a = zip(&[("a.txt", b"hello"), ("dir/b.bin", &[7u8; 5000])]);
        assert_eq!(a, zip(&[("a.txt", b"hello"), ("dir/b.bin", &[7u8; 5000])]));
        let r = Reader::new(&a, LIMITS).unwrap();
        assert_eq!(r.names().collect::<Vec<_>>(), ["a.txt", "dir/b.bin"]);
        assert_eq!(r.read("a.txt").unwrap().unwrap(), b"hello");
        assert_eq!(r.read("dir/b.bin").unwrap().unwrap(), vec![7u8; 5000]);
        assert_eq!(r.read("missing").unwrap(), None);
        assert_eq!(r.size_of("dir/b.bin"), Some(5000));
    }

    #[test]
    fn limits_and_unsafe_names_are_refused() {
        let five = zip(&[("1", b""), ("2", b""), ("3", b""), ("4", b""), ("5", b"")]);
        assert!(matches!(Reader::new(&five, LIMITS), Err(ZipError::Invalid(_))));
        let big = zip(&[("big", &vec![0u8; (1 << 20) + 1])]);
        assert!(matches!(Reader::new(&big, LIMITS).unwrap().read("big"), Err(ZipError::Invalid(_))));
        for bad in ["../x", "/etc/x", "a\\b", "c:x", "a/./b"] {
            assert_eq!(Reader::new(&zip(&[(bad, b"x")]), LIMITS).err(), Some(ZipError::UnsafeName(bad.into())), "{bad}");
        }
        assert_eq!(Reader::new(b"not a zip", LIMITS).err(), Some(ZipError::NotZip));
    }

    #[test]
    fn a_changed_byte_fails_the_crc() {
        let mut a = zip(&[("a.txt", b"hello hello hello")]);
        // The data starts after the 30-byte header and the 5-byte name.
        a[36] ^= 0x40;
        assert!(Reader::new(&a, LIMITS).unwrap().read("a.txt").is_err());
    }
}
