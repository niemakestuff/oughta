//! Helpers of the native tests from tests/lock_format.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, drift_of, lock, oughta, read, write};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(crate) fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256:{hex}")
}

/// The value of `field` in the lock entry of `name`.
pub(crate) fn locked(p: &Path, name: &str, field: &str) -> String {
    let text = read(p, ".oughta/oughta.lock");
    let start = text
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("{name} not locked:\n{text}"));
    let line = text[start + 1..]
        .lines()
        .skip(1)
        .take(3)
        .find(|l| l.trim_start().starts_with(&format!("{field}:")))
        .unwrap();
    line.split('"').nth(1).unwrap().to_string()
}

/// The hash of these `.oughta/`-relative files, as the lock's `rig_hash` defines it.
pub(crate) fn expected_rig_hash(p: &Path, groups: &[&str]) -> String {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().to_string_lossy();
                out.push(rel.replace('\\', "/"));
            }
        }
    }
    let base = p.join(".oughta");
    let mut hasher = Sha256::new();
    for group in groups {
        let mut files = Vec::new();
        walk(&base.join(group), &base, &mut files);
        files.sort();
        for rel in files {
            let content = std::fs::read(base.join(&rel)).unwrap();
            hasher.update(rel.as_bytes());
            hasher.update(b"\n");
            hasher.update(content.len().to_string().as_bytes());
            hasher.update(b"\n");
            hasher.update(&content);
        }
    }
    let hex: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}
