use crate::common;
use crate::helpers::docs_behaviors::*;
use common::assert_has;

#[test]
fn help_migrate_teaches_writing_and_done() {
    let text = help("migrate");
    assert_has(
        "oughta help migrate",
        &text,
        &[
            "A plan or design doc handed to you as the work needs no offer: it becomes oughts first, with these same steps.",
            "One concrete ought per checkable claim, with the same numbers and limits as the source.",
            "An ambiguous claim (\"exports are fast\") becomes a question for the human, or a measurable stand-in they confirm",
            "ask the human which is meant. Don't pick one silently.",
            "An area is migrated when its oughts are locked (drift `OK`).",
            "report each `FAIL` to the human",
            "Tell the human which areas are still WIP",
        ],
    );
}
