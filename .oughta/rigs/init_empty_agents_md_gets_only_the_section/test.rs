use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::{output, read, write};

#[test]
fn init_empty_agents_md_gets_only_the_section() {
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "");
    let (code, out, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert_eq!(
        out.lines().next(),
        Some("Added the oughta section in AGENTS.md."),
        "{out}"
    );
    // One holding only a byte order mark, as some Windows editors save an empty file, is empty
    // too: it keeps its mark, with no blank line after it.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", "\u{feff}");
    let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(p, "AGENTS.md"), format!("\u{feff}{SECTION}\n"));
}
