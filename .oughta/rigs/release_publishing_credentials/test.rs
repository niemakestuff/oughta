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
            // npm takes trusted publishing from 11.5.1 on.
            "run: npm install -g npm@11",
            "npm publish \"$f\" --access public --provenance",
            "uv publish --trusted-publishing always",
            "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
        ],
    );
    assert!(release.contains("  id-token: write\n"));
    assert!(!release.to_lowercase().contains("pypi_token"));
    assert!(!release.contains("UV_PUBLISH_TOKEN"));
    assert!(!release.contains("NPM_TOKEN") && !release.contains("NODE_AUTH_TOKEN"));
}
