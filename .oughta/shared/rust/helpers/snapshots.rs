//! Helpers of the native tests from tests/snapshots.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{lock, oughta, write};

/// Replaces durations, ages and hashes, which vary from run to run.
pub(crate) fn stable(text: &str) -> String {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut words = Vec::new();
        for word in line.split(' ') {
            let w = word.trim_end_matches([',', '"']);
            let tail = &word[w.len()..];
            let digits =
                |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.');
            let replaced = if w.ends_with("ms") && digits(&w[..w.len() - 2]) {
                "[ms]".to_string()
            } else if w.ends_with('s') && digits(&w[..w.len() - 1]) {
                "[s]".to_string()
            } else if w.trim_start_matches('"').starts_with("sha256:") {
                "[hash]".to_string()
            } else if w.trim_start_matches('"').len() >= 20 && w.contains("T") && w.ends_with('Z') {
                "[time]".to_string()
            } else {
                w.to_string()
            };
            words.push(format!("{replaced}{tail}"));
        }
        out.push(words.join(" "));
    }
    let text = out.join("\n");
    // `0ms ago` style ages: "Ns ago" → "[s] ago" already covered.
    text.replace("\"probe_ms\": 0", "\"probe_ms\": [ms]")
        .replace("\"probe_ms\": 1", "\"probe_ms\": [ms]")
}

pub(crate) fn sample() -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/shop/billing.yaml",
        "intent: Customers are charged and refunded correctly.\n\nrefund_window:\n  intent: Orders can be refunded within 30 days of delivery, and not after.\n  checked: always\n\ntotals_positive:\n  intent: Order totals are never negative.\n  checked: always\n\nexport_csv:\n  intent: The CSV export has one row per order item.\n  checked: whenever the export code changes\n  wip: true\n",
    );
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    print(\"checked 3 orders\")\n    return Verdict.Fail(\"order 7 was refunded 31 days after delivery\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/totals_positive/rig.star",
        common::PASSING_RIG,
    );
    dir
}

pub(crate) fn stdout(p: &std::path::Path, args: &[&str]) -> String {
    let out = oughta(p).args(args).output().unwrap();
    stable(
        &(String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr)),
    )
}
