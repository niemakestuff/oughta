use crate::common;
use common::{human, json, setup, sleep_cmd, status_json};

/// A project whose one ought `x` runs a command that takes `secs` seconds, then passes.
fn sleeping(secs: u32) -> tempfile::TempDir {
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    \
         ran = ctx.run_command({})\n    \
         if not ran.is_ok:\n        \
         return Verdict.Unknown(ran.error.message)\n    \
         print(\"read\")\n    \
         return Verdict.Pass\n\n\
         def main() -> Rig:\n    \
         return Rig().probe(probe)\n",
        sleep_cmd(secs)
    );
    setup("always", &rig)
}

/// Whether `word` is a time such as `2.1s`.
fn is_time(word: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    word.strip_suffix('s')
        .and_then(|n| n.split_once('.'))
        .is_some_and(|(whole, tenths)| digits(whole) && digits(tenths))
}

/// `text` with every time such as `2.1s` replaced by `<time>`.
fn without_times(text: &str) -> String {
    let line = |l: &str| {
        let words = l.split(' ').map(|w| if is_time(w) { "<time>" } else { w });
        words.collect::<Vec<_>>().join(" ")
    };
    text.lines().map(line).collect::<Vec<_>>().join("\n")
}

/// What `oughta run` and `oughta status` say about a project, timings aside, and how long the
/// probe took.
fn answers(dir: &std::path::Path) -> (Vec<String>, u64) {
    let (code, text) = human(dir, &["run"]);
    let (json_code, mut doc) = json(dir, &["run"]);
    let row = doc["oughts"][0].as_object_mut().unwrap();
    let took = row["probe_ms"].as_u64().unwrap();
    row.remove("probe_ms");
    row.remove("cue_ms");
    let summary = without_times(doc["summary"].as_str().unwrap());
    doc["summary"] = summary.into();
    let status = status_json(dir);
    (
        vec![
            code.to_string(),
            without_times(&text),
            json_code.to_string(),
            doc.to_string(),
            format!("{status:?}"),
        ],
        took,
    )
}

/// How long a probe takes changes nothing: a slow ought and an otherwise identical fast one get
/// the same verdict, exit code and output, timings aside.
#[test]
fn probe_time_changes_nothing() {
    let (fast, fast_ms) = answers(sleeping(0).path());
    let (slow, slow_ms) = answers(sleeping(2).path());
    assert!(
        slow_ms >= 1500 && slow_ms > fast_ms,
        "the slow probe took {slow_ms} ms, the fast one {fast_ms} ms"
    );
    assert!(fast[3].contains("\"verdict\":\"PASS\""), "{}", fast[3]);
    assert_eq!(fast, slow);
}
