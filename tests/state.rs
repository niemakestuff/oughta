//! State and history: what's kept per ought, parallel runs and timing.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/state.rs"]
mod helpers;

use helpers::*;

use common::{PASSING_RIG, human, write};

#[test]
fn history_stats_shows_any_rig_hash() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    // A hand-edited rig_hash longer than 12 characters, not hex, with a multi-byte character at
    // the cut: it's shortened to its first 12 characters.
    write(
        p,
        ".oughta/rigs/x/state/history.jsonl",
        "{\"verdict\":\"PASS\",\"reason\":\"\",\"cue_ms\":null,\"probe_ms\":5,\"read_at\":\"2026-01-01T00:00:00Z\",\"intent_hash\":\"sha256:i\",\"when_hash\":\"sha256:w\",\"rig_hash\":\"sha256:aéééééééééééézz\"}\n",
    );
    let (code, out) = human(p, &["history", "--stats"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("rig aééééééééééé · 1 readings"), "{out}");
}
