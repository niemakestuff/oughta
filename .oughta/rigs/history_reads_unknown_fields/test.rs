use crate::common;
use crate::helpers::spec_lock_and_status::*;
use common::{read, write};

#[test]
fn history_reads_unknown_fields() {
    let dir = locked_project();
    let p = dir.path();
    let (code, out, err) = run(p, &["run", "one"]);
    assert_eq!(code, 0, "{out}{err}");
    for file in ["history.jsonl", "last.json"] {
        let rel = format!(".oughta/rigs/one/state/{file}");
        let text = read(p, &rel).replacen('{', "{\"added_later\": 1,", 1);
        write(p, &rel, &text);
    }
    // history still reads the line...
    let (code, text, err) = run(p, &["history", "one"]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("PASS") && text.contains("one"), "{text}");
    assert!(!err.contains("warning"), "{err}");
    // ...while last.json counts as damaged: no previous verdict.
    let (_, text, _) = run(p, &["status", "one"]);
    assert!(text.contains("not read yet"), "{text}");
}
