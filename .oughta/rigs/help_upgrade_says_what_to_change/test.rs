use crate::common;
use crate::helpers::docs_behaviors::*;
use common::assert_has;

#[test]
fn help_upgrade_says_what_to_change() {
    let text = help("upgrade");
    assert_has(
        "oughta help upgrade",
        &text,
        &[
            "Before 1.0, `oughta` keeps no backwards compatibility",
            "Each release with breaking changes has a section below, newest first.",
        ],
    );
    // Sections are releases, newest first.
    let versions: Vec<Vec<u32>> = text
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .map(|v| v.split('.').map(|n| n.parse().unwrap()).collect())
        .collect();
    assert!(!versions.is_empty(), "{text}");
    assert!(versions.windows(2).all(|w| w[0] > w[1]), "{versions:?}");
    let start = text.find("\n## 0.3.0\n").expect("a section for 0.3.0");
    let section = &text[start..];
    let section = &section[..section[1..].find("\n## ").map_or(section.len(), |e| e + 1)];
    assert_in_order(
        "the 0.3.0 section of oughta help upgrade",
        section,
        &[
            "1. **Rename the field in the spec.**",
            "rename each key `when:` to `checked:`",
            "find oughts -name '*.yaml' -exec sed -i -E 's/^([[:space:]]*)when:/",
            "2. **Update the audit logs.**",
            "add the line `format_version: 1` at the top",
            "rename each key `when_hash:` to `checked_hash:`",
            "4. **Update what reads the field",
            "5. **Replace `ctx.run_command_as_verdict`.**",
            "def run_as_verdict(ctx: Context, arguments: list[str]",
            "6. **Run `oughta init`**",
            "7. **Run `oughta lock`.**",
            "8. **Run `oughta status`.**",
        ],
    );
    let agents = help("agents");
    let topics = &agents[agents.find("## Topics").expect("a Topics list")..];
    assert_has(
        "the Topics of oughta help agents",
        topics,
        &[
            "- `oughta help upgrade`: what to change in the project after upgrading `oughta`. Read it after every upgrade.",
        ],
    );
    for page in ["E0303", "E0504", "E0610"] {
        assert_has(page, &help(page), &["`oughta help upgrade`"]);
    }
}
