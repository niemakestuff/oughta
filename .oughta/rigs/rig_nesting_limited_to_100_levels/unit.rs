use super::*;

#[test]
fn nesting_counts_brackets_and_indentation_outside_strings() {
    let open = |n: usize| format!("x = {}{}\n", "(".repeat(n), ")".repeat(n));
    assert_eq!(too_deep(&open(100)), None);
    assert_eq!(
        too_deep(&format!("a = 1\n{}", open(101))),
        Some((2, Deep::Nesting))
    );
    // Indentation levels add to brackets; blank and comment lines don't change them.
    let indented = "def f() -> int:\n\n  # c\n  if True:\n    return 1\n";
    assert_eq!(too_deep(indented), None);
    let blocks: String = (0..102)
        .map(|l| format!("{}if True:\n", " ".repeat(l)))
        .collect();
    assert_eq!(too_deep(&blocks), Some((102, Deep::Nesting)));
    assert_eq!(too_deep(&format!("  y = {}", open(99))), None);
    assert_eq!(
        too_deep(&format!("  y = {}", open(100))),
        Some((1, Deep::Nesting))
    );
    // Strings, escapes and comments.
    let deep = "[".repeat(200);
    assert_eq!(
        too_deep(&format!("x = \"{deep}\\\"{deep}\"  # {deep}\n")),
        None
    );
    assert_eq!(too_deep(&format!("x = '''\n{deep}\n'''\ny = 1\n")), None);
    assert_eq!(
        too_deep(&format!("x = '''\n\n'''\n{}", open(101))),
        Some((4, Deep::Nesting))
    );
}
