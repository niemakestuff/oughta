use crate::common;
use common::{assert_has, file};

#[test]
fn release_publishing_credentials() {
    let release = file(".github/workflows/release.yml");
    let publish = &release[release.find("  publish:").expect("a publish job")..];
    assert_has(
        "release.yml publish",
        publish,
        &[
            "    environment: release\n",
            "npm publish \"$f\" --access public --provenance",
            "uv publish --trusted-publishing always",
            "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
        ],
    );
    // npm takes trusted publishing from 11.5.1 on; any later npm does too.
    let npm: Vec<u32> = publish
        .lines()
        .find_map(|l| l.trim().strip_prefix("- run: npm install -g npm@"))
        .expect("the publish job installs npm at a version")
        .split('.')
        .map(|n| n.parse().expect("an exact npm version"))
        .collect();
    assert!(
        npm.len() == 3 && npm.as_slice() >= [11, 5, 1].as_slice(),
        "the publish job installs npm 11.5.1 or newer, not {npm:?}"
    );
    assert!(release.contains("  id-token: write\n"));
    assert!(!release.to_lowercase().contains("pypi_token"));
    assert!(!release.contains("UV_PUBLISH_TOKEN"));
    assert!(!release.contains("NPM_TOKEN") && !release.contains("NODE_AUTH_TOKEN"));
}
