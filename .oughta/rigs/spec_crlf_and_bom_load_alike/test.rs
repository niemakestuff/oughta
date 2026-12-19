use crate::common;
use common::{PASSING_RIG, drift_of, lock, read, write};

#[test]
fn spec_crlf_and_bom_load_alike() {
    let dir = common::project();
    let p = dir.path();
    let lf = "intent: >\n  The thing works,\n  every time.\nwhen: |\n  whenever\n  it changes\n";
    write(p, "oughts/a.yaml", lf);
    let rig = PASSING_RIG
        .replace(
            "def main",
            "def cue(ctx: CueContext) -> bool:
    return True

def main",
        )
        .replace("Rig()", "Rig().set_cue(cue)");
    write(p, ".oughta/rigs/a/rig.star", &rig);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let locked = read(p, ".oughta/oughta.lock");
    let crlf = lf.replace('\n', "\r\n");
    for text in [
        crlf.clone(),
        format!("\u{feff}{lf}"),
        format!("\u{feff}{crlf}"),
    ] {
        write(p, "oughts/a.yaml", &text);
        assert_eq!(drift_of(p, "a"), "OK", "{text:?}");
        let (code, out) = lock(p, &[]);
        assert_eq!(code, 0, "{out}");
        assert!(out.starts_with("Nothing to lock"), "{text:?}: {out}");
        assert_eq!(read(p, ".oughta/oughta.lock"), locked, "{text:?}");
    }
}
