use crate::common;
use crate::helpers::self_hosting::*;
use common::{file, root};

#[test]
fn every_guarantee_has_a_test_named_after_its_id() {
    let spec = file("oughts/tool/project/guarantees.yaml");
    let ids: Vec<String> = spec
        .lines()
        .filter_map(|l| l.strip_suffix(':'))
        .filter(|key| {
            let b = key.as_bytes();
            b.len() > 4
                && b[0] == b'g'
                && b[1].is_ascii_digit()
                && b[2].is_ascii_digit()
                && b[3] == b'_'
        })
        .map(|key| key[..3].to_string())
        .collect();
    assert!(ids.len() >= 20, "found only {} guarantees", ids.len());
    // Only #[test] functions count, not helpers named like one.
    let tests: Vec<String> = native_tests()
        .into_iter()
        .map(|t| t.name.rsplit("::").next().unwrap().to_string())
        .collect();
    let missing: Vec<&String> = ids
        .iter()
        .filter(|id| !tests.iter().any(|f| f.starts_with(&format!("{id}_"))))
        .collect();
    assert!(
        missing.is_empty(),
        "guarantees without a native test: {missing:?}"
    );
    // Retired IDs: no ought anywhere in the spec, and no function, uses them.
    let functions = test_function_names();
    let mut specs = Vec::new();
    yaml_files(&root().join("oughts"), &mut specs);
    for retired in ["g13", "g23"] {
        for path in &specs {
            let text = std::fs::read_to_string(path).unwrap();
            assert!(
                !text
                    .lines()
                    .any(|l| l.trim_start().starts_with(&format!("{retired}_"))),
                "{} uses the retired {retired}",
                path.display()
            );
        }
        assert!(
            !functions
                .iter()
                .any(|f| f.starts_with(&format!("{retired}_"))),
            "a function reuses the retired {retired}"
        );
    }
}
