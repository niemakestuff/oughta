//! What `oughta help` teaches agents, the `AGENTS.md` section and the hints
//! `oughta init` gives the human.

mod common;

use common::{oughta, read, write};

/// `oughta help TOPIC`'s output.
fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path()).args(["help", topic]).output().unwrap();
    assert!(out.status.success(), "oughta help {topic} failed");
    String::from_utf8(out.stdout).unwrap()
}

/// Fails with every phrase `text` doesn't contain.
fn assert_teaches(topic: &str, text: &str, phrases: &[&str]) {
    let missing: Vec<&&str> = phrases.iter().filter(|p| !text.contains(**p)).collect();
    assert!(
        missing.is_empty(),
        "`oughta help {topic}` doesn't teach: {missing:?}"
    );
}

/// Fails unless the phrases appear in `text` in this order.
fn assert_in_order(topic: &str, text: &str, phrases: &[&str]) {
    let mut from = 0;
    for phrase in phrases {
        match text[from..].find(phrase) {
            Some(at) => from += at + phrase.len(),
            None => panic!("`oughta help {topic}`: `{phrase}` missing or out of order"),
        }
    }
}

#[test]
fn help_agents_is_the_entry_point() {
    let text = help("agents");
    assert_teaches(
        "agents",
        &text,
        &[
            // What oughta is, and that it never calls the agent.
            "`oughts/`",
            "`.oughta/`",
            "never calls you",
            // Every request goes through the spec first.
            "Every request goes through the spec first",
            "**Spec.**",
            "**Red.**",
            "**Green.**",
            "**Refactor.**",
            // Requests that don't fit the cycle.
            "Requests that don't fit the cycle",
            "Just a question",
            "\"Edit this directly\"",
            "\"Don't use oughta\"",
            "\"Use it, but less strictly\"",
            "no override flags",
            // Offering migration.
            "Offer migration",
            "Offer once per source",
            // Relaying requirement changes in plain words.
            "Relay requirement changes",
            "in plain words",
            // The two directories.
            "The two directories",
            // Reading the spec before the code.
            "Read the spec before the code",
            "oughta status -v --depth 1",
            "read their rigs",
            // The index of the other topics.
            "oughta help rig",
            "oughta help spec",
            "oughta help triage",
            "oughta help audit",
            "oughta help migrate",
            "oughta help feedback",
            "oughta help contract",
        ],
    );
}

#[test]
fn help_agents_makes_the_spec_the_source_of_truth() {
    let text = help("agents");
    assert_teaches(
        "agents",
        &text,
        &[
            "The spec is the source of truth",
            "every requirement, behavior and decision the system must keep is an ought",
            // Plans handed over as the work become oughts before any code.
            "Plans and design docs become oughts first",
            "`wip: true`",
            "before you write any code",
            // Native tests don't replace oughts.
            "Native tests don't replace oughts",
            "is a gap",
            "whose rig checks that behavior itself",
        ],
    );
}

#[test]
fn help_rig_teaches_the_cycle() {
    let text = help("rig");
    assert_in_order(
        "rig",
        &text,
        &[
            "oughta status --drift MISSING,STALE,MODIFIED,BROKEN --format json",
            "drill probe",
            "DRILL PASS",
            "oughta drill NAME --drift MISSING",
            "It should `FAIL`",
            "oughta run NAME --skip-cue --drift MISSING -v",
            "oughta lock NAME",
            "oughta run NAME",
        ],
    );
    assert_teaches(
        "rig",
        &text,
        &[
            "What the tool enforces",
            "refuses on any mismatch",
            "`MODIFIED`",
            "`STALE`",
            "Writing rigs in Starlark",
            "Linux, macOS and Windows",
            "while the last verdict isn't `PASS`",
            "The hashing boundary",
            "pin it in a file inside them",
        ],
    );
}

#[test]
fn help_spec_teaches_writing_oughts() {
    let text = help("spec");
    assert_teaches(
        "spec",
        &text,
        &[
            "**Concrete ought:**",
            "**Abstract ought:**",
            "Break it into children",
            "Writing checkable oughts",
            "Workflows",
            "it's guidance",
            "## Names",
            "`wip` while planning",
            "never from here",
        ],
    );
}

#[test]
fn help_triage_teaches_investigation() {
    let text = help("triage");
    assert_teaches(
        "triage",
        &text,
        &[
            "`FAIL`",
            "`ERROR`",
            "`UNKNOWN`",
            "`last.output`",
            "oughta history NAME",
            "Deciding who is wrong",
            "The subject breaks the intent",
            "The rig checks less, more or something else than the intent",
            "Report",
            "Never quietly change a rig to make it pass",
        ],
    );
}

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
            "**The cue matches the when.**",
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
            "6. **Don't touch the sources.**",
            "only if the human asks",
        ],
    );
    assert_teaches(
        "migrate",
        &text,
        &["Migration is not a command", "only when the human agrees"],
    );
}

#[test]
fn help_feedback_teaches_reporting() {
    let text = help("feedback");
    assert_in_order(
        "feedback",
        &text,
        &[
            "https://github.com/niemakestuff/oughta",
            "1. **Draft the issue.**",
            "`[agent feedback]`",
            "what you attempted",
            "what happened",
            "what you expected",
            "`oughta --version`",
            "OS and architecture",
            "a minimal reproduction",
            "**Nothing from the user's project:**",
            "2. **Show the draft to the human and ask before sending.**",
            "3. **Send it**",
            "gh issue create --repo niemakestuff/oughta",
            "https://github.com/niemakestuff/oughta/issues/new?template=agent-feedback.yml",
        ],
    );
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let form = std::fs::read_to_string(root.join(".github/ISSUE_TEMPLATE/agent-feedback.yml"))
        .expect("the Agent feedback issue form exists");
    for needed in [
        "name: Agent feedback",
        "title: \"[agent feedback] \"",
        "labels: [\"agent-feedback\"]",
    ] {
        assert!(form.contains(needed), "agent-feedback.yml lacks {needed}");
    }
}

/// The section `oughta init` writes into `AGENTS.md`, between its markers.
fn agents_section(text: &str) -> &str {
    let start = text.find("<!-- oughta:start -->").expect("start marker");
    let end = text.find("<!-- oughta:end -->").expect("end marker");
    &text[start..end + "<!-- oughta:end -->".len()]
}

#[test]
fn agents_md_section_points_agents_at_oughta() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\n\nKeep this.\n");
    let out = oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "none"])
        .output()
        .unwrap();
    assert!(out.status.success());
    // Agents that read another file are pointed at AGENTS.md through the human.
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains("point that file at AGENTS.md, for example with a CLAUDE.md symlink"),
        "{said}"
    );
    let text = read(p, "AGENTS.md");
    assert!(text.starts_with("# Mine\n\nKeep this.\n"), "{text}");
    let section = agents_section(&text);
    for needed in [
        "## oughta",
        "This project uses oughta.",
        "The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there.",
        "Rigs and state are in `.oughta/`.",
        "Every request, plan or design doc becomes oughts first, test-first, before any code changes.",
        "Run `oughta help agents` before doing anything else.",
    ] {
        assert!(
            section.contains(needed),
            "section lacks {needed}:\n{section}"
        );
    }
    // Re-running updates the section in place instead of adding a second one.
    let edited = text.replace("This project uses oughta.", "Old text.");
    write(p, "AGENTS.md", &format!("{edited}\nAfter.\n"));
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    let again = read(p, "AGENTS.md");
    assert_eq!(again.matches("<!-- oughta:start -->").count(), 1);
    assert_eq!(agents_section(&again), section);
    assert!(again.starts_with("# Mine\n\nKeep this.\n") && again.ends_with("\nAfter.\n"));
}

#[test]
fn init_offers_migration_only_while_the_spec_is_empty() {
    const LINE: &str = "Existing tests or docs? Ask your agent to move them into oughta.";
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let out = oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.trim_end().lines().last(), Some(LINE), "{text}");
    write(
        p,
        "oughts/a.yaml",
        "intent: A.\n\nx:\n  intent: Something holds.\n  when: always\n",
    );
    let out = oughta(p).arg("init").output().unwrap();
    assert!(!String::from_utf8_lossy(&out.stdout).contains(LINE));
}
