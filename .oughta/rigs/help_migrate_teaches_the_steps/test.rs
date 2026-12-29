use crate::helpers::agents::*;

#[test]
fn help_migrate_teaches_the_steps() {
    let text = help("migrate");
    assert_in_order(
        "migrate",
        &text,
        &[
            "1. **Inventory.**",
            "2. **Propose the tree.**",
            "3. **Record**",
            "`wip: true`",
            "4. **Activate one area at a time.**",
            "5. **Leave native tests where they are.**",
            "6. **Don't change the sources.**",
            "only if the human asks",
        ],
    );
    assert_teaches(
        "migrate",
        &text,
        &["Migration is not a command", "only when the human agrees"],
    );
}
