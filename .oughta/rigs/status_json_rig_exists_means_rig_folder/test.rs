use crate::common;
use crate::helpers::workflow::*;
use common::{PASSING_RIG, write};
use serde_json::json;

#[test]
fn status_json_rig_exists_means_rig_folder() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/top.yaml", SPEC);
    write(p, ".oughta/rigs/two/notes.txt", "no rig.star yet\n");
    let doc = status(p, &["--drift", "MISSING,BROKEN"]);
    assert_eq!(entry(&doc, "one")["rig_exists"], false);
    let two = entry(&doc, "two");
    assert_eq!(
        (two["drift"].as_str(), &two["rig_exists"]),
        (Some("BROKEN"), &json!(true))
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    let one = entry(&status(p, &[]), "one");
    assert_eq!(
        (one["drift"].as_str(), &one["rig_exists"]),
        (Some("MISSING"), &json!(true))
    );
}
