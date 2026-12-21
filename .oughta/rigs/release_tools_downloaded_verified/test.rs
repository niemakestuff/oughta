use crate::common;
use common::file;

/// Whether `sum` is a SHA-256 in lowercase hex.
fn sha256(sum: &str) -> bool {
    sum.len() == 64
        && sum
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The value of each `key=VALUE` word in `text`, quotes taken off.
fn assigned<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.split_whitespace()
        .filter_map(|w| w.strip_prefix(key))
        .map(|v| v.trim_matches('"'))
        .collect()
}

#[test]
fn release_tools_downloaded_verified() {
    assert!(sha256(&"0a".repeat(32)));
    assert!(!sha256(&"0A".repeat(32)) && !sha256("0a") && !sha256(&"0g".repeat(32)));
    assert_eq!(assigned("asset=a.zip sum=0f ;;", "sum="), ["0f"]);

    let release = file(".github/workflows/release.yml");
    assert!(
        !release.contains("cargo install") && !release.contains("binstall"),
        "release.yml compiles or fetches a tool without a pinned checksum"
    );
    // Each download comes from the tool's own release of the pinned version, over HTTPS.
    let sources = [
        "\"https://github.com/axodotdev/cargo-dist/releases/download/v$DIST_VERSION/$asset\"",
        "\"https://github.com/EmbarkStudios/cargo-about/releases/download/$ABOUT_VERSION/$asset\"",
    ];
    let mut found = [0; 2];
    let mut pinned: Vec<(String, String)> = Vec::new();
    // Each step that downloads: from its `- ` line to the next one.
    for step in release.split("\n      - ").filter(|s| s.contains("curl ")) {
        let curl = step.find("curl ").unwrap();
        let line = step[curl..].lines().next().unwrap();
        let source = sources
            .iter()
            .position(|s| line.ends_with(&format!(" {s}")));
        let Some(source) = source else {
            panic!("a download from anywhere but a pinned tool release: {line}");
        };
        found[source] += 1;
        assert!(
            line.starts_with("curl --proto '=https' --tlsv1.2 -fsSL -o \"$RUNNER_TEMP/$asset\" "),
            "{line}"
        );
        // Checked against its pinned SHA-256 before it's unpacked or run.
        let check = "test \"${actual%% *}\" = \"$sum\" || {";
        let checked = step
            .find(check)
            .unwrap_or_else(|| panic!("unchecked: {line}"));
        let hashes: Vec<usize> = step.match_indices("actual=$(").map(|(at, _)| at).collect();
        assert!(
            hashes.first().is_some_and(|&first| curl < first)
                && hashes.last().is_some_and(|&last| last < checked)
                && hashes.iter().all(|&at| {
                    ["sha256sum", "shasum -a 256"].iter().any(|tool| {
                        step[at..]
                            .starts_with(&format!("actual=$({tool} < \"$RUNNER_TEMP/$asset\")"))
                    })
                }),
            "{line}: the SHA-256 isn't taken of the download before it's checked"
        );
        for unpack in ["tar -x", "tar.exe\" -x", "unzip "] {
            if let Some(at) = step.find(unpack) {
                assert!(checked < at, "{line}: unpacked before it's checked");
            }
        }
        // Every pinned sum is a SHA-256, given with its archive, before the download.
        let head = &step[..curl];
        let assets = assigned(head, "asset=");
        let sums = assigned(head, "sum=");
        assert!(
            !sums.is_empty() && assets.len() == sums.len(),
            "{line}: {assets:?} {sums:?}"
        );
        for (asset, sum) in assets.iter().zip(&sums) {
            assert!(sha256(sum), "{asset}: {sum} isn't a SHA-256");
            pinned.push((asset.to_string(), sum.to_string()));
        }
    }
    assert!(found[0] >= 2 && found[1] >= 1, "downloads: {found:?}");
    // One archive, one checksum, wherever it's pinned.
    for (asset, sum) in &pinned {
        for (other, other_sum) in &pinned {
            assert!(
                asset != other || sum == other_sum,
                "{asset} pinned twice: {sum}, {other_sum}"
            );
        }
    }
}
