//! Helpers of the native tests from tests/help.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::oughta;
use predicates::str::contains;

/// The flags in clap's `Options:` block of a command's help, without -h/--help and -V/--version.
pub(crate) fn flags_of(help: &str) -> Vec<String> {
    let mut flags = Vec::new();
    let mut inside = false;
    for line in help.lines() {
        if line.trim() == "Options:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line.trim().is_empty() || !line.starts_with(' ') {
            inside = false;
            continue;
        }
        for word in line.split_whitespace() {
            if word.starts_with('<') {
                continue;
            }
            if !word.starts_with('-') {
                break;
            }
            let flag = word.trim_end_matches(',');
            if !["-h", "--help", "-V", "--version"].contains(&flag) {
                flags.push(flag.to_string());
            }
        }
    }
    flags.sort();
    flags
}
