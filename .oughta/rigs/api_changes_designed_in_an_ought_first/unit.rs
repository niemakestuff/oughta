use super::unit_helpers::*;
use std::collections::BTreeSet;
use std::path::Path;

/// Every word-like token (letters, digits and `_`) of the intents and names under `oughts/`.
fn spec_tokens() -> BTreeSet<String> {
    fn walk(dir: &Path, out: &mut BTreeSet<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "yaml") {
                let text = std::fs::read_to_string(&path).unwrap();
                out.extend(
                    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                        .filter(|t| !t.is_empty())
                        .map(str::to_string),
                );
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("oughts"),
        &mut out,
    );
    out
}

#[test]
fn api_changes_designed_in_an_ought_first() {
    let api = rig_api();
    assert!(api.len() >= 40, "only {} names in {api:?}", api.len());
    let spec = spec_tokens();
    let missing: BTreeSet<String> = api
        .iter()
        .flat_map(|n| {
            [
                n.name.clone(),
                n.owner.split('.').next().unwrap().to_string(),
            ]
        })
        .filter(|name| !name.is_empty() && !spec.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "names of the rig API that no ought names, so a change to them changes no ought: {}",
        missing.into_iter().collect::<Vec<_>>().join(", ")
    );
}
