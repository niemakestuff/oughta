use crate::common;
use common::{assert_has, file};

#[test]
fn npm_smoke_installs_the_runners_platform_package() {
    // npm refuses (EBADPLATFORM) to install a package whose os or cpu isn't the runner's, so
    // installing every built tarball fails on every system.
    let smoke = &file(".github/actions/smoke/action.yml");
    assert_has(
        "the smoke action",
        smoke,
        &[
            "PLATFORM=$(node -p 'process.platform + \"-\" + process.arch')",
            "npm install \"../artifacts/out/oughta-$VERSION.tgz\" \"../artifacts/out/oughta-$PLATFORM-$VERSION.tgz\" --no-save --ignore-scripts",
        ],
    );
    assert!(
        !smoke.contains("oughta-*.tgz"),
        "the smoke job installs every platform package"
    );
}
