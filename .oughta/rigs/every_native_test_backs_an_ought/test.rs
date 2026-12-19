use crate::helpers::self_hosting::*;

#[test]
fn every_native_test_backs_an_ought() {
    // A test is run by a rig, or named after an ought whose rig checks the same behavior inside
    // the boundary.
    let oughts = counting_oughts();
    let selections = rig_selections(&oughts);
    let named_after_an_ought = |test: &NativeTest| {
        oughts
            .iter()
            .any(|o| test.name.rsplit("::").next() == Some(o))
    };
    let mut unbacked: Vec<String> = native_tests()
        .into_iter()
        .filter(|test| !selections.iter().any(|s| s.selects(test)) && !named_after_an_ought(test))
        .map(|test| format!("{} {}", test.target, test.name))
        .collect();
    unbacked.sort();
    assert!(
        unbacked.is_empty(),
        "{} native tests no ought's rig runs, and named after no ought:\n{}",
        unbacked.len(),
        unbacked.join("\n")
    );
}
