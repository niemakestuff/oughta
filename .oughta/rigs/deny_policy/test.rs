use crate::common;
use common::file;

/// deny.toml's settings, line by line, without blank lines or comments: any added key or table (an
/// exception, a clarification, an allowed git source or registry, a skipped crate) fails.
#[test]
fn deny_policy() {
    let deny = file("deny.toml");
    let lines: Vec<&str> = deny
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(
        lines,
        [
            "[licenses]",
            "allow = [\"MIT\", \"Apache-2.0\", \"Apache-2.0 WITH LLVM-exception\", \"BSD-2-Clause\", \"BSD-3-Clause\", \"ISC\", \"Unicode-3.0\", \"Zlib\", \"Unlicense\", \"BSL-1.0\", \"CC0-1.0\", \"MPL-2.0\"]",
            "[bans]",
            "multiple-versions = \"warn\"",
            "[advisories]",
            "yanked = \"deny\"",
            "[sources]",
            "unknown-registry = \"deny\"",
            "unknown-git = \"deny\"",
        ],
        "deny.toml holds exactly the policy, with nothing that loosens it"
    );
}
