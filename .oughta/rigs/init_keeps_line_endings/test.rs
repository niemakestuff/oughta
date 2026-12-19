use crate::common;
use common::{oughta, output, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_keeps_line_endings() {
    let crlf = |s: &str| s.replace('\n', "\r\n");
    // Appended to a CRLF file.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\r\nkeep\r\n");
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!(
            "# Mine\r\nkeep\r\n\r\n{}\r\n",
            crlf(crate::helpers::docs_behaviors::SECTION)
        )
    );
    // Updated in a CRLF file.
    write(
        p,
        "AGENTS.md",
        "# Mine\r\n<!-- oughta:start -->\r\nold\r\n<!-- oughta:end -->\r\nafter\r\n",
    );
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!(
            "# Mine\r\n{}\r\nafter\r\n",
            crlf(crate::helpers::docs_behaviors::SECTION)
        )
    );
    // A CRLF copy of the current workflow is current: left alone, and nothing said.
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = crlf(&read(p, crate::helpers::docs_behaviors::WORKFLOW));
    write(p, crate::helpers::docs_behaviors::WORKFLOW, &workflow);
    let (code, out, _) = output(p, &["init", "--ci-setup", "github"]);
    assert_eq!(code, 0);
    assert!(!out.contains("oughta.yml"), "{out}");
    assert_eq!(read(p, crate::helpers::docs_behaviors::WORKFLOW), workflow);
}

#[test]
fn init_treats_a_current_section_with_crlf_line_endings_as_settled() {
    let dir = common::project();
    let p = dir.path();
    let text = format!(
        "# Mine\r\n{}\r\n",
        crate::helpers::init::SECTION.replace('\n', "\r\n")
    );
    write(p, "AGENTS.md", &text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success()
        .stdout(contains("AGENTS.md").not());
    assert_eq!(read(p, "AGENTS.md"), text);
}

#[test]
fn init_treats_a_workflow_with_a_byte_order_mark_as_current() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let text = format!(
        "\u{feff}{}",
        read(p, crate::helpers::init::WORKFLOW).replace('\n', "\r\n")
    );
    write(p, crate::helpers::init::WORKFLOW, &text);
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("oughta.yml").not());
    assert_eq!(read(p, crate::helpers::init::WORKFLOW), text);
}
