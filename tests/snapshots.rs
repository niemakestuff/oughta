//! Snapshots of human and JSON output and of error messages (section 11).

mod common;

use common::{lock, oughta, write};

/// Replaces durations, ages and hashes, which vary from run to run.
fn stable(text: &str) -> String {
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

fn sample() -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/shop/billing.yaml",
        "intent: Customers are charged and refunded correctly.\n\nrefund_window:\n  intent: Orders can be refunded within 30 days of delivery, and not after.\n  when: always\n\ntotals_positive:\n  intent: Order totals are never negative.\n  when: always\n\nexport_csv:\n  intent: The CSV export has one row per order item.\n  when: whenever the export code changes\n  wip: true\n",
    );
    write(
        p,
        ".oughta/rigs/refund_window/rig.star",
        "def probe(ctx: Context) -> Verdict:\n    print(\"checked 3 orders\")\n    return Verdict.Fail(\"order 7 was refunded 31 days after delivery\")\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    write(
        p,
        ".oughta/rigs/totals_positive/rig.star",
        common::PASSING_RIG,
    );
    dir
}

fn stdout(p: &std::path::Path, args: &[&str]) -> String {
    let out = oughta(p).args(args).output().unwrap();
    stable(
        &(String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr)),
    )
}

#[test]
fn snapshots_of_a_session() {
    let dir = sample();
    let p = dir.path();
    insta::assert_snapshot!("status_missing", stdout(p, &["status", "-v"]));
    insta::assert_snapshot!(
        "status_json_missing",
        stdout(p, &["status", "--format", "json"])
    );
    insta::assert_snapshot!("lock_added", stdout(p, &["lock"]));
    insta::assert_snapshot!("run_human", stdout(p, &["run"]));
    insta::assert_snapshot!("run_json", stdout(p, &["run", "--format", "json"]));
    insta::assert_snapshot!("status_after_run", stdout(p, &["status"]));
    write(
        p,
        "oughts/shop/billing.yaml",
        &std::fs::read_to_string(p.join("oughts/shop/billing.yaml"))
            .unwrap()
            .replace("30 days", "45 days"),
    );
    insta::assert_snapshot!("run_stale", stdout(p, &["run"]));
    insta::assert_snapshot!("lock_changed", stdout(p, &["lock"]));
    let _ = lock(p, &[]);
}

#[test]
fn snapshots_of_errors() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  wehn: always\n",
    );
    insta::assert_snapshot!("error_not_a_field", stdout(p, &["status"]));
    write(
        p,
        "oughts/a.yaml",
        "intent: x\nb:\n  intent: y\n  when: always\n",
    );
    insta::assert_snapshot!("error_unknown_target", stdout(p, &["run", "nope"]));
    insta::assert_snapshot!(
        "error_unknown_target_json",
        stdout(p, &["status", "nope", "--format", "json"])
    );
}
