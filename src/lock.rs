//! `.oughta/oughta.lock`: hashes linking each concrete ought to its rig.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::hash::is_hash;

/// Lock format + rig contract version (G14). 2: the spec field `when` became `checked`.
pub const VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LockEntry {
    pub intent_hash: String,
    pub checked_hash: String,
    pub rig_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lock {
    pub format_version: u32,
    /// Sorted by name (G15).
    pub oughts: BTreeMap<String, LockEntry>,
}

impl Default for Lock {
    fn default() -> Self {
        Lock {
            format_version: VERSION,
            oughts: BTreeMap::new(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLock {
    format_version: u32,
    #[serde(default)]
    oughts: Option<BTreeMap<String, LockEntry>>,
}

/// Only the format version: a newer lock may have fields this version doesn't know. A lock from
/// before `format_version` names it `version`.
#[derive(Deserialize)]
struct RawVersion {
    format_version: Option<u64>,
    version: Option<u64>,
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
        if crate::fsutil::conflict_marker_line(text).is_some() {
            return Err(Error::LockConflict);
        }
        // Before 1.0, a lock from another version is never read (G14): its fields may differ.
        if let Ok(raw) = crate::fsutil::from_yaml::<RawVersion>(text)
            && let Some(found) = raw.format_version.or(raw.version)
        {
            if found > u64::from(VERSION) {
                return Err(Error::LockNewer {
                    found,
                    supported: VERSION,
                });
            }
            if found != 0 && found < u64::from(VERSION) {
                return Err(Error::LockOlder {
                    found,
                    supported: VERSION,
                });
            }
        }
        let raw: RawLock = crate::fsutil::from_yaml(text).map_err(|e| {
            let message = e.message("the lock");
            Error::LockDamaged(match e.line() {
                0 => message,
                line => format!("line {line}: {message}"),
            })
        })?;
        if raw.format_version == 0 {
            return Err(Error::LockDamaged("format_version 0 doesn't exist".into()));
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
                ("checked_hash", &e.checked_hash),
                ("rig_hash", &e.rig_hash),
            ] {
                if !is_hash(value) {
                    return Err(Error::LockDamaged(format!(
                        "`{field}` of `{name}` is not a sha256 hash"
                    )));
                }
            }
            oughts.insert(name, e);
        }
        Ok(Lock {
            format_version: raw.format_version,
            oughts,
        })
    }

    /// The text of the lock, always in the current format (G15).
    pub fn render(&self) -> String {
        let mut s = format!("format_version: {VERSION}\n");
        if self.oughts.is_empty() {
            s.push_str("oughts: {}\n");
            return s;
        }
        s.push_str("oughts:\n");
        for (name, e) in &self.oughts {
            let name = yaml_key(name);
            s.push_str(&format!(
                "  {name}:\n    intent_hash: \"{}\"\n    checked_hash: \"{}\"\n    rig_hash: \"{}\"\n",
                e.intent_hash, e.checked_hash, e.rig_hash
            ));
        }
        s
    }

    /// Writes atomically: a temporary file, then a rename.
    pub fn write(&self, path: &Path) -> Result<()> {
        crate::fsutil::write_atomic(path, self.render().as_bytes())
    }
}

/// An ought name as a lock key: quoted when YAML would read it as a number, a boolean or null,
/// because names YAML reads as the same number (`1`, `01`, `0x1`) are duplicate keys.
fn yaml_key(name: &str) -> std::borrow::Cow<'_, str> {
    if name.starts_with(|c: char| c.is_ascii_digit()) || matches!(name, "true" | "false" | "null") {
        format!("\"{name}\"").into()
    } else {
        name.into()
    }
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/lock_version_whole_number/unit.rs"]
mod lock_version_whole_number;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_lock_e0501_conflict/unit.rs"]
mod spec_lock_e0501_conflict;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_lock_e0502_damaged/unit.rs"]
mod spec_lock_e0502_damaged;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_lock_e0503_newer/unit.rs"]
mod spec_lock_e0503_newer;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_lock_text_layout/unit.rs"]
mod spec_lock_text_layout;
