use crate::common;
use crate::helpers::init::SECTION;
use common::{output, read, write};

#[test]
fn init_e0802_on_unmatched_markers() {
    for text in [
        "<!-- oughta:start -->\nno end\n",
        "no start\n<!-- oughta:end -->\n",
        "<!-- oughta:end -->\nbackwards\n<!-- oughta:start -->\n",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, "AGENTS.md", text);
        let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
        assert_eq!(code, 2, "{text}");
        assert_eq!(
            err.trim_end(),
            "E0802: AGENTS.md has an unmatched oughta marker: `<!-- oughta:start -->` and `<!-- oughta:end -->` must both be there, in that order. Fix or remove them, then run `oughta init` again"
        );
        assert_eq!(read(p, "AGENTS.md"), text);
    }
    // An end marker before the section is the user's text: kept, and the section updated.
    let dir = common::project();
    let p = dir.path();
    let stray = "<!-- oughta:end -->\n";
    write(
        p,
        "AGENTS.md",
        &format!("{stray}<!-- oughta:start -->\nold\n<!-- oughta:end -->\n"),
    );
    let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(p, "AGENTS.md"), format!("{stray}{SECTION}\n"));
}
