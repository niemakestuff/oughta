use crate::helpers::workflow::*;

#[test]
fn status_json_ignores_verbose() {
    let dir = locked_project();
    let p = dir.path();
    let plain = status(p, &[]);
    assert_eq!(plain, status(p, &["-v"]));
    let e = entry(&plain, "one");
    assert_eq!(
        (e["intent"].as_str(), e["checked"].as_str()),
        (Some("First thing."), Some("always"))
    );
}
