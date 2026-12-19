use super::unit_helpers::*;
use super::*;

#[test]
fn notes_stay_outside_the_columns() {
    let long = "x".repeat(200);
    let text = plain(&[
        Line::verdict(VerdictKind::Pass, "ab", 0, "0.1s"),
        Line::note(""),
        Line::note(&long),
    ]);
    assert_eq!(text, format!("✓ PASS     ab  0.1s\n\n{long}\n"));
}
