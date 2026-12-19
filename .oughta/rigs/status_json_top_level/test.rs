use crate::common;
use crate::helpers::workflow::*;
use common::{PASSING_RIG, write};
use serde_json::json;

#[test]
fn status_json_top_level() {
    let dir = locked_project();
    let p = dir.path();
    write(p, ".oughta/rigs/stray/rig.star", PASSING_RIG);
    let doc = status(p, &[]);
    assert_eq!(keys(&doc), ["oughts", "orphans"]);
    assert_eq!(doc["orphans"], json!(["stray"]));
    assert_eq!(status(p, &["top"])["orphans"], json!([]), "targets given");
    assert_eq!(status(p, &["one"])["orphans"], json!([]), "targets given");
}
