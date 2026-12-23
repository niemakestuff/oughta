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
    // One for each release the changelog marks breaking, and at most one for the release being
    // prepared, newer than every release there.
    let mut released: Vec<(Vec<u32>, bool)> = Vec::new();
    for line in common::file("CHANGELOG.md").lines() {
        if let Some(heading) = line.strip_prefix("## [") {
            let version = heading.split(']').next().unwrap();
            let version = version.split('.').map(|n| n.parse().unwrap()).collect();
            released.push((version, false));
        } else if line.contains("[**breaking**]") {
            released.last_mut().expect("a release heading").1 = true;
        }
    }
    let newest = released.iter().map(|(v, _)| v.clone()).max().unwrap();
    let mut expected: Vec<Vec<u32>> = released
        .into_iter()
        .filter(|(_, breaking)| *breaking)
        .map(|(v, _)| v)
        .collect();
    if versions[0] > newest {
        expected.insert(0, versions[0].clone());
    }
    assert_eq!(versions, expected, "the sections, against CHANGELOG.md");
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
    let start = text
        .find(
            "
## 0.2.0
",
        )
        .expect("a section for 0.2.0");
    let section = &text[start..];
    let section = &section[..section[1..]
        .find(
            "
## ",
        )
        .map_or(section.len(), |e| e + 1)];
    assert_in_order(
        "the 0.2.0 section of oughta help upgrade",
        section,
        &[
            "1. **Type each function's context by its role.**",
            "type a cue's `ctx` as `CueContext`",
            "a probe's or drill probe's as `ProbeContext`",
            "2. **Rename `ctx.create_ctx_for_rig`** to `ctx.create_context_for_rig`",
            "3. **Call only `Verdict.Fail` and `Verdict.Unknown`.**",
            "4. **Run `oughta lock`.**",
            "5. **Run `oughta status`.**",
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
