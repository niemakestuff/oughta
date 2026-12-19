use crate::common;
use common::{assert_has, file};

#[test]
fn packages_name_the_repository() {
    let manifest = file("Cargo.toml");
    assert_has(
        "Cargo.toml",
        &manifest,
        &[
            "\nrepository = \"https://github.com/niemakestuff/oughta\"\n",
            "\nreadme = \"README.md\"\n",
            "\ncategories = [\"command-line-utilities\", \"development-tools::testing\"]\n",
        ],
    );
    let npm: serde_json::Value = serde_json::from_str(&file("npm/package.json")).unwrap();
    assert_eq!(
        npm["repository"],
        serde_json::json!({ "type": "git", "url": "git+https://github.com/niemakestuff/oughta.git" })
    );
}
