//! Helpers of the unit tests of src/report.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use super::*;

pub(super) fn plain(lines: &[Line]) -> String {
    let mut out = Vec::new();
    print_lines(&mut out, lines).unwrap();
    anstream::adapter::strip_str(&String::from_utf8(out).unwrap()).to_string()
}
