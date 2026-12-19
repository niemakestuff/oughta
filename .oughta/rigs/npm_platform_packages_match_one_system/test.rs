use crate::common;
use common::{assert_has, file};

#[test]
fn npm_platform_packages_match_one_system() {
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "EXE=oughta; case \"$TARGET\" in *windows*) EXE=oughta.exe ;; esac",
            "OS=\"${NPM_PLATFORM%-*}\"; CPU=\"${NPM_PLATFORM#*-}\"",
            "\"os\": [\"$OS\"], \"cpu\": [\"$CPU\"]",
            "\"files\": [\"bin/$EXE\", \"LICENSE-MIT\", \"LICENSE-APACHE\", \"THIRD-PARTY-LICENSES.txt\"]",
        ],
    );
    // The package.json the workflow writes, with its shell variables filled in, is valid JSON.
    let start = release
        .find("cat > out/npm/package.json <<JSON\n")
        .expect("the platform package.json")
        + "cat > out/npm/package.json <<JSON\n".len();
    let end = start
        + release[start..]
            .find("\n          JSON\n")
            .expect("its end");
    let json = release[start..end]
        .replace("$NPM_PLATFORM", "linux-x64")
        .replace("$VERSION", "1.2.3")
        .replace("$OS", "linux")
        .replace("$CPU", "x64")
        .replace("$EXE", "oughta");
    let package: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}:\n{json}"));
    assert_eq!(package["name"], "@oughta/linux-x64");
    assert_eq!(package["os"], serde_json::json!(["linux"]));
    assert_eq!(package["cpu"], serde_json::json!(["x64"]));
    assert_eq!(
        package["files"],
        serde_json::json!([
            "bin/oughta",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "THIRD-PARTY-LICENSES.txt"
        ])
    );
    // Yarn Plug'n'Play keeps a package zipped unless it asks to be unpacked, and a zipped binary
    // can't start.
    assert_eq!(package["preferUnplugged"], true, "{json}");
    // Each target's npm platform is npm's own os-cpu name for it.
    for (target, platform) in [
        ("x86_64-unknown-linux-musl", "linux-x64"),
        ("aarch64-unknown-linux-musl", "linux-arm64"),
        ("x86_64-apple-darwin", "darwin-x64"),
        ("aarch64-apple-darwin", "darwin-arm64"),
        ("x86_64-pc-windows-msvc", "win32-x64"),
        ("aarch64-pc-windows-msvc", "win32-arm64"),
    ] {
        let entry = format!("target: {target}, os: ");
        let line = release
            .lines()
            .find(|l| l.contains(&entry))
            .unwrap_or_else(|| panic!("no build for {target}"));
        assert!(line.contains(&format!("npm: {platform},")), "{line}");
        assert!(
            file("npm/package.json").contains(&format!("\"@oughta/{platform}\"")),
            "the launcher depends on @oughta/{platform}"
        );
    }
}
