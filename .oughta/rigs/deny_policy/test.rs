use crate::common;
use common::{assert_has, file};

#[test]
fn deny_policy() {
    let deny = file("deny.toml");
    assert_has(
        "deny.toml",
        &deny,
        &[
            "allow = [\"MIT\", \"Apache-2.0\", \"Apache-2.0 WITH LLVM-exception\", \"BSD-2-Clause\", \"BSD-3-Clause\", \"ISC\", \"Unicode-3.0\", \"Zlib\", \"Unlicense\", \"BSL-1.0\", \"CC0-1.0\", \"MPL-2.0\"]",
            "[bans]\nmultiple-versions = \"warn\"",
            "[advisories]\nyanked = \"deny\"",
            "[sources]\nunknown-registry = \"deny\"\nunknown-git = \"deny\"",
        ],
    );
}
