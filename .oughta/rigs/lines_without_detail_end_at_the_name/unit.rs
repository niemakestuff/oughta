use super::unit_helpers::*;
use super::*;

#[test]
fn lines_without_detail_end_at_the_name() {
    let text = plain(&[
        Line::verdict(VerdictKind::Pass, "a", 0, ""),
        Line::verdict(VerdictKind::Fail, "much_longer_name", 1, "0.1s"),
        Line::wip("b", 2, ""),
    ]);
    assert_eq!(
        text,
        "✓ PASS     a\n✗ FAIL       much_longer_name  0.1s\n- WIP          b\n"
    );
}
