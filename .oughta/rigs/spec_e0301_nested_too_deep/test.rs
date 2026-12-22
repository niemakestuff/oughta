use crate::common;
use crate::helpers::spec_behaviors::*;
use common::write;

#[test]
fn spec_e0301_nested_too_deep() {
    const WANT: &str = "nested more than 64 levels deep; flatten it, or move child oughts into a directory of their own";
    // Brackets: the file's map, b's map and `lists` lists make lists + 2 levels.
    let brackets = |lists: usize| {
        file_error(&format!(
            "intent: x\nb:\n  intent: y\n  checked: always\n  notes: {}{}\n",
            "[".repeat(lists),
            "]".repeat(lists)
        ))
    };
    for lists in [63, 70] {
        assert_eq!(brackets(lists), format!("E0301: oughts/a.yaml:5: {WANT}"));
    }
    // 64 levels pass the depth check: the error is about notes not being a field.
    let err = brackets(62);
    assert!(err.starts_with("E0303: oughts/a.yaml:5: `notes`"), "{err}");
    // An ought tree, one map per level: the file's map and `maps` maps under it.
    let tree = |maps: usize| {
        let mut tree = String::new();
        for level in 0..maps {
            let pad = "  ".repeat(level);
            tree.push_str(&format!("{pad}intent: x\n{pad}o{level}:\n"));
        }
        let pad = "  ".repeat(maps);
        tree.push_str(&format!("{pad}intent: y\n{pad}checked: always\n"));
        tree
    };
    // 65 levels: refused at the line of the 65th map.
    for maps in [64, 70] {
        assert_eq!(
            file_error(&tree(maps)),
            format!("E0301: oughts/a.yaml:129: {WANT}")
        );
    }
    // 64 levels load.
    let dir = common::project();
    write(dir.path(), "oughts/a.yaml", &tree(63));
    assert!(status_ok(dir.path()).contains(" o62"));
}
