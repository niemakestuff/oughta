//! Helpers of the native tests from tests/wording.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{file, markdown_files, oughta, root, write};
use std::path::Path;

pub(crate) fn stdout(dir: &Path, args: &[&str]) -> String {
    let out = oughta(dir).args(args).output().unwrap();
    String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
}

pub(crate) const SHORT_DESCRIPTION: &str = "A tool for AI agents: one source of truth for your project, from high-level requirements to concrete rules, each with a check that runs.";
