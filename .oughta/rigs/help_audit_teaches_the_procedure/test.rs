use crate::helpers::agents::*;

#[test]
fn help_audit_teaches_the_procedure() {
    let text = help("audit");
    assert_teaches(
        "audit",
        &text,
        &[
            "Audit only rigs you didn't build",
            "Skip WIP oughts",
            "**The probe matches the intent.**",
            "**The probe can fail.**",
            "**The drill probe matches the probe.**",
            "**`UNKNOWN` is used honestly.**",
            "**The cue matches `checked`.**",
            "**The check is inside the boundary.**",
            "**The check works at a level that can prove the intent.**",
            "**The rig follows the contract:**",
            "**The intent is checkable.**",
            "**Abstract oughts have enough concrete oughts.**",
            "**Decisions are recorded.**",
            "**Children belong to their parent.**",
            "| `OK` |",
            "| `WEAKER THAN INTENT` |",
            "| `STRICTER THAN INTENT` |",
            "| `CAN'T FAIL` |",
            "| `CUE MISSES CASES` |",
            "| `CONTRACT VIOLATION` |",
            "| `INTENT UNCLEAR` |",
            "| `INSUFFICIENT CHILDREN` |",
            "| `UNRELATED CHILD` |",
            "| `UNRECORDED DECISION` |",
            "**Change nothing** except writing the audit log",
            "**Append-only:**",
            "`.oughta/audits/`",
        ],
    );
}
