use crate::common;
use crate::helpers::cookbook::*;
use std::path::Path;

#[test]
fn every_recipe_drills_clean_on_a_fresh_copy() {
    for recipe in recipes() {
        let dir = tempfile::tempdir().unwrap();
        copy_dir(&recipe, dir.path());
        let out = common::oughta(dir.path()).arg("drill").output().unwrap();
        assert!(
            out.status.success(),
            "{}: {}{}",
            recipe.display(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn every_recipe_has_a_page_and_every_page_a_recipe() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/cookbook");
    let names: Vec<String> = recipes()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    for name in &names {
        assert!(
            docs.join(format!("{name}.md")).is_file(),
            "docs/cookbook/{name}.md is missing"
        );
    }
    for page in std::fs::read_dir(&docs).unwrap() {
        let page = page.unwrap().path();
        let stem = page.file_stem().unwrap().to_string_lossy().into_owned();
        assert!(
            names.contains(&stem),
            "{} has no example in examples/cookbook/",
            page.display()
        );
    }
}
