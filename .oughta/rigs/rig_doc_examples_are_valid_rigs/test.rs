use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{drift_of, lock, status_text, write};
use std::path::Path;

#[test]
fn rig_doc_examples_are_valid_rigs() {
    let rig = rig_examples("rig");
    let cues = rig_examples("guide/cues-and-probes");
    let meta = rig_examples("guide/meta-oughts");
    // The contract's first example is complete, indented under a list item; its cue examples
    // leave out the probe.
    let contract: Vec<String> = rig_examples("contract")
        .into_iter()
        .filter(|block| !block.contains("# probe not shown"))
        .map(|block| {
            block
                .lines()
                .map(|line| line.strip_prefix("  ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect();
    assert_eq!(
        (rig.len(), cues.len(), meta.len(), contract.len()),
        (1, 1, 1, 1)
    );
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/docs.yaml",
        "intent: The docs' examples.\n\n\
domain_has_no_framework_imports:\n  intent: Code in src/domain/ never imports from the web framework or the database driver.\n  checked: whenever a file in src/domain/ changes\n\n\
greenhouse_humidity:\n  intent: Greenhouse humidity is between 60% and 80%.\n  checked: every 15 minutes\n\n\
domain_imports_check_can_fail:\n  intent: The probe of domain_has_no_framework_imports fails on a copy of the code with a forbidden import added to src/domain/.\n  checked: whenever the rig of domain_has_no_framework_imports changes\n\n\
foo_value_at_most_ten:\n  intent: The value foo reports is at most 10.\n  checked: whenever foo changes\n",
    );
    write(
        p,
        ".oughta/rigs/domain_has_no_framework_imports/rig.star",
        &rig[0],
    );
    write(p, ".oughta/rigs/greenhouse_humidity/rig.star", &cues[0]);
    write(
        p,
        ".oughta/rigs/domain_imports_check_can_fail/rig.star",
        &meta[0],
    );
    write(
        p,
        ".oughta/rigs/foo_value_at_most_ten/rig.star",
        &contract[0],
    );
    let text = status_text(p);
    for name in [
        "domain_has_no_framework_imports",
        "greenhouse_humidity",
        "domain_imports_check_can_fail",
        "foo_value_at_most_ten",
    ] {
        assert_eq!(drift_of(p, name), "MISSING", "{name}: {text}");
    }
    // Locking runs their drill cases, which must all get their expected kinds.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");

    // The example in `oughta help rig` does what its comments say, before the first commit and
    // in a git repository.
    let name = "domain_has_no_framework_imports";
    // Whether the probe ran (`read`) or the cue skipped it (`skipped`), the verdict, the reason.
    let reading = |p: &Path| {
        let (_, row) = run_row(p, name, &[name], &[]);
        let text = |key: &str| row[key].as_str().unwrap_or("").to_string();
        (text("result"), text("verdict"), text("reason"))
    };
    let pass = ("read".to_string(), "PASS".to_string(), String::new());
    let skipped = ("skipped".to_string(), "PASS".to_string(), String::new());
    let fail = |why: &str| ("read".to_string(), "FAIL".to_string(), why.to_string());
    let clean = "from decimal import Decimal\n";
    write(p, "src/domain/order.py", clean);
    // Never checked: the cue fires, with no git repository.
    assert_eq!(reading(p), pass);
    // Passed, nothing changed: it skips.
    assert_eq!(reading(p), skipped);
    // Without git, an edit fires it, and so does the revert once passing again.
    write(p, "src/domain/order.py", "import flask\n");
    assert_eq!(reading(p), fail("src/domain/order.py imports flask"));
    write(p, "src/domain/order.py", clean);
    assert_eq!(reading(p), pass);
    assert_eq!(reading(p), skipped);
    // In a repository before its first commit: an added file fires it, and so does removing it.
    git(p, &["init", "-q"]);
    assert_eq!(reading(p), skipped);
    write(p, "src/domain/note.py", clean);
    assert_eq!(reading(p), pass);
    assert_eq!(reading(p), skipped);
    std::fs::remove_file(p.join("src/domain/note.py")).unwrap();
    assert_eq!(reading(p), pass);
    assert_eq!(reading(p), skipped);
    // Committing changes no file: it still skips.
    git(p, &["add", "src"]);
    git(p, &["commit", "-q", "-m", "order"]);
    assert_eq!(reading(p), skipped);
    // An untracked file fires it, and the probe names the import.
    write(p, "src/domain/user.py", "from flask import request\n");
    assert_eq!(reading(p), fail("src/domain/user.py imports flask"));
    // Not passing: it fires again with nothing changed.
    assert_eq!(reading(p), fail("src/domain/user.py imports flask"));
    std::fs::remove_file(p.join("src/domain/user.py")).unwrap();
    assert_eq!(reading(p), pass);
    // An uncommitted change fires it.
    write(p, "src/domain/order.py", "import sqlalchemy.orm\n");
    assert_eq!(reading(p), fail("src/domain/order.py imports sqlalchemy"));
    // So does a revert in the working tree, once passing again.
    write(p, "src/domain/order.py", clean);
    assert_eq!(reading(p), pass);
    assert_eq!(reading(p), skipped);
    // Editing an untracked file fires it, not only adding one, whatever its name.
    let cafe = "src/domain/caf\u{e9}.py";
    write(p, cafe, clean);
    assert_eq!(reading(p), pass);
    assert_eq!(reading(p), skipped);
    write(p, cafe, "import flask\n");
    assert_eq!(reading(p), fail(&format!("{cafe} imports flask")));
    std::fs::remove_file(p.join(cafe)).unwrap();
    assert_eq!(reading(p), pass);
    // A committed file deleted but not yet staged is gone.
    std::fs::remove_file(p.join("src/domain/order.py")).unwrap();
    assert_eq!(reading(p), pass);
    // A new commit fires it, and every import found is named.
    write(
        p,
        "src/domain/user.py",
        "from flask import request\nimport sqlalchemy\n",
    );
    git(p, &["add", "src"]);
    git(p, &["commit", "-q", "-m", "user"]);
    assert_eq!(
        reading(p),
        fail("src/domain/user.py imports flask; src/domain/user.py imports sqlalchemy")
    );
}
