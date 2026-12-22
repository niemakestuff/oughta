use crate::common;
use common::{output, write};

#[test]
fn drift_flag_repeats_add_up() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app.yaml",
        "intent: app\n\nbuilt:\n  intent: built\n  checked: always\n\nplanned:\n  intent: planned\n  checked: always\n  wip: true\n\nother:\n  intent: other\n  checked: always\n",
    );
    write(p, ".oughta/rigs/other/rig.star", common::PASSING_RIG);
    common::lock(p, &["other"]);
    let (code, joined, err) = output(p, &["status", "--drift", "missing,wip", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let (code, repeated, err) = output(
        p,
        &[
            "status", "--drift", "missing", "--drift", "wip", "--format", "json",
        ],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(repeated, joined);
    for name in ["\"built\"", "\"planned\""] {
        assert!(repeated.contains(name), "{name}: {repeated}");
    }
    assert!(!repeated.contains("\"other\""), "{repeated}");
    for bad in ["", "missing,", ",missing"] {
        let (code, out, err) = output(p, &["status", "--drift", bad]);
        assert_eq!((code, out.as_str()), (2, ""), "--drift {bad:?}: {err}");
        assert!(err.starts_with("error: "), "--drift {bad:?}: {err}");
    }
}
