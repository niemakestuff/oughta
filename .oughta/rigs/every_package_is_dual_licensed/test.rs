use crate::common;
use common::{assert_has, file, read, root};

#[test]
fn every_package_is_dual_licensed() {
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "\"name\": \"@oughta/$NPM_PLATFORM\", \"version\": \"$VERSION\", \"license\": \"MIT OR Apache-2.0\"",
        ],
    );
    // Each platform package carries both license files next to its binary.
    let copied = release
        .find("cp LICENSE-MIT LICENSE-APACHE THIRD-PARTY-LICENSES.txt out/npm/\n")
        .expect("the platform package gets the license files");
    let packed = release.find("(cd out/npm && npm pack").expect("npm pack");
    assert!(
        copied < packed,
        "the license files are copied after npm pack"
    );
    assert!(
        release.contains(
            "\"files\": [\"bin/$EXE\", \"LICENSE-MIT\", \"LICENSE-APACHE\", \"THIRD-PARTY-LICENSES.txt\"]"
        ),
        "the platform package doesn't ship the license files"
    );
    // Each wheel declares the license as an SPDX expression and carries both files in
    // .dist-info/licenses, named by License-File and listed in RECORD.
    let entries = common::release_wheel("oughta");
    let metadata = common::wheel_text(&entries, "oughta-1.2.3.dist-info/METADATA");
    let headers: Vec<&str> = metadata
        .split_once("\n\n")
        .map_or(metadata.as_str(), |(h, _)| h)
        .lines()
        .collect();
    for needed in [
        "Metadata-Version: 2.4",
        "License-Expression: MIT OR Apache-2.0",
        "License-File: LICENSE-MIT",
        "License-File: LICENSE-APACHE",
    ] {
        assert!(
            headers.contains(&needed),
            "METADATA lacks {needed}: {headers:?}"
        );
    }
    assert!(
        !headers.iter().any(|h| h.starts_with("License: ")),
        "METADATA has both License and License-Expression: {headers:?}"
    );
    for name in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let packed =
            common::wheel_text(&entries, &format!("oughta-1.2.3.dist-info/licenses/{name}"));
        assert_eq!(packed, read(root(), name), "{name} in the wheel");
    }
    common::assert_wheel_record(&entries);
}
