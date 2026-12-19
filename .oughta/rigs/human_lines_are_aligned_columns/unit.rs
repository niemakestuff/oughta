use super::unit_helpers::*;
use super::*;

#[test]
fn human_lines_are_aligned_columns() {
    let mut top = Line::verdict(VerdictKind::Pass, "app", 0, "");
    top.extra.push("one\ntwo".into());
    let mut deep = Line::drift("MISSING", "refund_window", 2, "not locked yet");
    deep.extra.push("under".into());
    let lines = [
        top,
        Line::verdict(VerdictKind::Fail, "x", 1, "1.2s"),
        deep,
        Line::note(""),
        Line::note("summary"),
    ];
    let mut out = Vec::new();
    print_lines(&mut out, &lines).unwrap();
    // Colors aside (anstream strips them when they're off).
    let text = anstream::adapter::strip_str(&String::from_utf8(out).unwrap()).to_string();
    // The widest name with its indent is "    refund_window" (17 characters).
    let expected = [
        "✓ PASS     app",
        "           one",
        "             two",
        "✗ FAIL       x                1.2s",
        "! MISSING      refund_window  not locked yet",
        "               under",
        "",
        "summary",
    ];
    assert_eq!(text, expected.join("\n") + "\n");
}

#[test]
fn longer_labels_widen_the_label_column() {
    let mut pass = Line::verdict(VerdictKind::Pass, "alpha", 0, "");
    pass.label = "DRILL PASS".into();
    let mut fail = Line::verdict(VerdictKind::Fail, "b", 0, "");
    fail.label = "DRILL FAIL".into();
    fail.extra.push("case 1\nmore".into());
    let text = plain(&[pass, fail, Line::drift("MISSING", "c", 0, "not locked yet")]);
    let expected = [
        "✓ DRILL PASS alpha",
        "✗ DRILL FAIL b",
        "             case 1",
        "               more",
        "! MISSING    c      not locked yet",
    ];
    assert_eq!(text, expected.join("\n") + "\n");
}
