use crate::common;
use crate::helpers::agents::help;
use crate::helpers::drift_behaviors::drill_rig;
use common::{PASSING_RIG, lock, write};

const NOTE: &str = "  note: the intent names README.md, but the rig never reads it. An ought about what a file says reads that file (`oughta help agents`, \"The spec is the source of truth\").";

#[test]
fn unread_doc_line_when_locking() {
    let dir = common::project();
    let p = dir.path();
    write(p, "README.md", "# Demo\n\n    $ demo --total\n    42\n");
    let intent = "The total README.md shows is what demo prints.";
    write(
        p,
        "oughts/top.yaml",
        &format!(
            "intent: Top.\nreadme_total:\n  intent: {intent}\n  checked: always\nreadme_read:\n  intent: {intent}\n  checked: always\n"
        ),
    );
    write(p, ".oughta/rigs/readme_total/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/readme_read/rig.star",
        &format!("README = \"README.md\"\n{PASSING_RIG}"),
    );

    // The note under the ✓ locked line of the rig that never reads it, none under the other's;
    // both are locked and the exit code is 0.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "✓ locked: readme_total")
        .unwrap();
    assert_eq!(lines[at + 1], NOTE, "{out}");
    let at = lines
        .iter()
        .position(|l| *l == "✓ locked: readme_read")
        .unwrap();
    assert!(!lines[at + 1].contains("note:"), "{out}");
    assert_eq!(out.matches("note:").count(), 1, "{out}");
    assert_eq!(common::drift_of(p, "readme_total"), "OK");
    assert_eq!(common::drift_of(p, "readme_read"), "OK");
    let lock_file = common::read(p, ".oughta/oughta.lock");

    // Named again with nothing to lock: = already locked, with its note, after the other lines.
    let (code, out) = lock(p, &["readme_total", "readme_read"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.starts_with(&format!(
            "Nothing to lock: the lock already matches.\n= already locked: readme_total\n{NOTE}\n\n"
        )),
        "{out}"
    );
    assert!(!out.contains("already locked: readme_read"), "{out}");
    assert_eq!(common::read(p, ".oughta/oughta.lock"), lock_file);

    // With no targets, nothing for oughts locked as they are.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("note:"), "{out}");
    assert!(!out.contains("already locked"), "{out}");

    // A parent as the target selects its children: the same as naming them.
    let (code, out) = lock(p, &["top"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(&format!("= already locked: readme_total\n{NOTE}\n")),
        "{out}"
    );
    assert!(!out.contains("already locked: readme_read"), "{out}");
    assert_eq!(common::read(p, ".oughta/oughta.lock"), lock_file);

    // Refused by its drill cases: the note under the ✗ not locked line, and the exit code is 1
    // as without it.
    write(
        p,
        ".oughta/rigs/readme_total/rig.star",
        &drill_rig("[(3, Verdict.Pass), (4, Verdict.Fail)]"),
    );
    let (code, out) = lock(p, &["readme_total"]);
    assert_eq!(code, 1, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("✗ not locked: readme_total — drill case 2"))
        .unwrap_or_else(|| panic!("{out}"));
    assert_eq!(lines[at + 1], NOTE, "{out}");
    assert_eq!(common::read(p, ".oughta/oughta.lock"), lock_file);

    // A rig that reads it, through a file of .oughta/shared/ it loads: no note.
    write(p, ".oughta/shared/docs.star", "README = \"README.md\"\n");
    write(
        p,
        ".oughta/rigs/readme_total/rig.star",
        &format!("load(\"shared:docs.star\", \"README\")\n{PASSING_RIG}"),
    );
    let (code, out) = lock(p, &["readme_total"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ locked: readme_total\n"), "{out}");
    assert!(!out.contains("note:"), "{out}");
}

/// `oughta help lock` says what the note is, and the guide's example is what lock prints.
#[test]
fn unread_doc_line_documented() {
    let lock_help = help("lock");
    common::assert_has(
        "oughta help lock",
        &lock_help.split_whitespace().collect::<Vec<_>>().join(" "),
        &[
            "it adds a note for each doc of the project (a .md, .rst or .txt file) that the intent names by its path and the rig never reads",
            "An ought the targets select and already locked as it is gets `= already locked: NAME` with its notes.",
            "Notes never change what is locked or the exit code.",
        ],
    );
    let guide = help("guide/drift-and-locking");
    common::assert_has(
        "oughta help guide/drift-and-locking",
        &guide,
        &[
            &format!("✓ locked: readme_total\n{NOTE}\n"),
            &format!(
                "Nothing to lock: the lock already matches.\n= already locked: readme_total\n{NOTE}\n"
            ),
            "A note never changes what is locked or the exit code.",
        ],
    );
}
