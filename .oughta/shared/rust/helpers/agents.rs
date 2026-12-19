//! Helpers of the native tests from tests/agents.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{oughta, read, write};

/// `oughta help TOPIC`'s output.
pub(crate) fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path()).args(["help", topic]).output().unwrap();
    assert!(out.status.success(), "oughta help {topic} failed");
    String::from_utf8(out.stdout).unwrap()
}

/// Fails with every phrase `text` doesn't contain.
pub(crate) fn assert_teaches(topic: &str, text: &str, phrases: &[&str]) {
    let missing: Vec<&&str> = phrases.iter().filter(|p| !text.contains(**p)).collect();
    assert!(
        missing.is_empty(),
        "`oughta help {topic}` doesn't teach: {missing:?}"
    );
}

/// Fails unless the phrases appear in `text` in this order.
pub(crate) fn assert_in_order(topic: &str, text: &str, phrases: &[&str]) {
    let mut from = 0;
    for phrase in phrases {
        match text[from..].find(phrase) {
            Some(at) => from += at + phrase.len(),
            None => panic!("`oughta help {topic}`: `{phrase}` missing or out of order"),
        }
    }
}

/// The section `oughta init` writes into `AGENTS.md`, between its markers.
pub(crate) fn agents_section(text: &str) -> &str {
    let start = text.find("<!-- oughta:start -->").expect("start marker");
    let end = text.find("<!-- oughta:end -->").expect("end marker");
    &text[start..end + "<!-- oughta:end -->".len()]
}
