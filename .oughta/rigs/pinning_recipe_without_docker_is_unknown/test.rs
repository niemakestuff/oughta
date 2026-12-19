use crate::helpers::cookbook::*;

#[test]
fn pinning_recipe_without_docker_is_unknown() {
    let (d, r) = fresh("pinning");
    let empty = d.path().join("empty-path");
    std::fs::create_dir(&empty).unwrap();
    let (v, reason) = verdict(
        &r,
        "scripts_pass_shellcheck",
        &[("PATH", empty.to_str().unwrap())],
    );
    assert_eq!(
        (v.as_str(), reason.as_str()),
        ("UNKNOWN", "command `docker` not found on PATH")
    );
}
