//! Helpers of the native tests from tests/workflow.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, lock, oughta, read, write};
use serde_json::{Value, json};
use std::path::Path;

pub(crate) const SPEC: &str = "intent: top\none:\n  intent: First thing.\n  checked: always\ntwo:\n  intent: Second thing.\n  checked: always\n";

/// A project with two concrete oughts under `top`, both with rigs, locked.
pub(crate) fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

/// `oughta status ARGS --format json`, parsed whole.
pub(crate) fn status(p: &Path, args: &[&str]) -> Value {
    let out = oughta(p)
        .arg("status")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

pub(crate) fn entry(doc: &Value, name: &str) -> Value {
    doc["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == name)
        .unwrap_or_else(|| panic!("no {name} in {doc}"))
        .clone()
}

pub(crate) fn keys(e: &Value) -> Vec<String> {
    e.as_object().unwrap().keys().cloned().collect()
}
