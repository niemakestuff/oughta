//! `.oughta/oughta.lock`: hashes linking each concrete ought to its rig.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::hash::is_hash;

/// Lock format + rig contract version (G14).
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockEntry {
    pub intent_hash: String,
    pub when_hash: String,
    pub rig_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lock {
    pub version: u32,
    /// Sorted by name (G15).
    pub oughts: BTreeMap<String, LockEntry>,
}

impl Default for Lock {
    fn default() -> Self {
        Lock {
            version: VERSION,
            oughts: BTreeMap::new(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLock {
    version: u32,
    #[serde(default)]
    oughts: Option<BTreeMap<String, RawEntry>>,
}

/// Only the version: a newer lock may have fields this version doesn't know.
#[derive(Deserialize)]
struct RawVersion {
    version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
    intent_hash: String,
    when_hash: String,
    rig_hash: String,
}

impl Lock {
    /// Reads the lock; a missing file is an empty lock, but a link to nothing is an error.
    pub fn read(path: &Path) -> Result<Lock> {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound && path.symlink_metadata().is_err() =>
            {
                return Ok(Lock::default());
            }
            Err(e) => return Err(Error::io(path, e)),
        };
        let text = crate::fsutil::utf8(bytes)
            .map_err(|line| Error::LockDamaged(format!("line {line}: not UTF-8 text")))?;
        Lock::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Lock> {
        if text.lines().any(|l| {
            l.starts_with("<<<<<<<") || l.starts_with("=======") || l.starts_with(">>>>>>>")
        }) {
            return Err(Error::LockConflict);
        }
        let options = serde_saphyr::options! {
            strict_booleans: true,
            duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        };
        if let Ok(raw) = serde_saphyr::from_str_with_options::<RawVersion>(text, options.clone())
            && raw.version > u64::from(VERSION)
        {
            return Err(Error::LockNewer {
                found: raw.version,
                supported: VERSION,
            });
        }
        let raw: RawLock = serde_saphyr::from_str_with_options(text, options).map_err(|e| {
            let message = crate::fsutil::yaml_message(&e);
            Error::LockDamaged(match e.location() {
                Some(at) => format!("line {}: {message}", at.line()),
                None => message,
            })
        })?;
        if raw.version == 0 {
            return Err(Error::LockDamaged("version 0 doesn't exist".into()));
        }
        let mut oughts = BTreeMap::new();
        for (name, e) in raw.oughts.unwrap_or_default() {
            // A name is a rig folder: anything else could point outside .oughta/rigs/.
            if !crate::spec::is_name(&name) {
                return Err(Error::LockDamaged(format!(
                    "`{name}` is not a valid ought name"
                )));
            }
            for (field, value) in [
                ("intent_hash", &e.intent_hash),
                ("when_hash", &e.when_hash),
                ("rig_hash", &e.rig_hash),
            ] {
                if !is_hash(value) {
                    return Err(Error::LockDamaged(format!(
                        "`{field}` of `{name}` is not a sha256 hash"
                    )));
                }
            }
            oughts.insert(
                name,
                LockEntry {
                    intent_hash: e.intent_hash,
                    when_hash: e.when_hash,
                    rig_hash: e.rig_hash,
                },
            );
        }
        Ok(Lock {
            version: raw.version,
            oughts,
        })
    }

    /// Whether this lock was written by an older version: every ought is then MODIFIED (G14).
    pub fn is_old(&self) -> bool {
        self.version < VERSION
    }

    /// The text of the lock, always in the current format (G15).
    pub fn render(&self) -> String {
        let mut s = format!("version: {VERSION}\n");
        if self.oughts.is_empty() {
            s.push_str("oughts: {}\n");
            return s;
        }
        s.push_str("oughts:\n");
        for (name, e) in &self.oughts {
            s.push_str(&format!(
                "  {name}:\n    intent_hash: \"{}\"\n    when_hash: \"{}\"\n    rig_hash: \"{}\"\n",
                e.intent_hash, e.when_hash, e.rig_hash
            ));
        }
        s
    }

    /// Writes atomically: a temporary file, then a rename.
    pub fn write(&self, path: &Path) -> Result<()> {
        crate::fsutil::write_atomic(path, self.render().as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(c: char) -> String {
        format!("sha256:{}", c.to_string().repeat(64))
    }

    #[test]
    fn round_trip_is_sorted_and_stable() {
        let mut lock = Lock::default();
        for name in ["zeta", "alpha"] {
            lock.oughts.insert(
                name.into(),
                LockEntry {
                    intent_hash: h('a'),
                    when_hash: h('b'),
                    rig_hash: h('c'),
                },
            );
        }
        let text = lock.render();
        assert!(text.find("alpha").unwrap() < text.find("zeta").unwrap());
        assert_eq!(Lock::parse(&text).unwrap(), lock);
        assert_eq!(Lock::parse(&text).unwrap().render(), text);
        assert_eq!(
            Lock::parse("version: 1\noughts: {}\n").unwrap(),
            Lock::default()
        );
    }

    #[test]
    fn lock_version_whole_number() {
        match Lock::parse("version: 0\noughts: {}\n") {
            Err(e @ Error::LockDamaged(_)) => assert_eq!(
                e.to_string(),
                "E0502: .oughta/oughta.lock is damaged: version 0 doesn't exist. It's written only by oughta: restore it from version control, then run `oughta lock`"
            ),
            other => panic!("{other:?}"),
        }
        for version in ["\"1\"", "'1'", "1.0", "-1", "one"] {
            let text = format!("version: {version}\noughts: {{}}\n");
            assert!(
                matches!(Lock::parse(&text), Err(Error::LockDamaged(_))),
                "{version}"
            );
        }
        assert_eq!(
            Lock::parse("version: 1\noughts: {}\n").unwrap(),
            Lock::default()
        );
    }

    #[test]
    fn damaged_locks_are_refused() {
        let conflict = "version: 1\n<<<<<<< HEAD\noughts: {}\n=======\n>>>>>>> b\n";
        assert!(matches!(Lock::parse(conflict), Err(Error::LockConflict)));
        assert!(matches!(
            Lock::parse("version: 1\nextra: 1\n"),
            Err(Error::LockDamaged(_))
        ));
        let bad_hash =
            "version: 1\noughts:\n  a:\n    intent_hash: x\n    when_hash: x\n    rig_hash: x\n";
        assert!(matches!(Lock::parse(bad_hash), Err(Error::LockDamaged(_))));
        assert!(matches!(
            Lock::parse("version: 99\noughts: {}\n"),
            Err(Error::LockNewer { found: 99, .. })
        ));
    }
}
