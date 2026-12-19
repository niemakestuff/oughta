use crate::common;
use crate::helpers::run::*;
use common::{lock, read, write};

#[test]
fn g05_readings_cant_change_the_boundary() {
    // x touches one file; y doesn't; z's cue says not now.
    let skip = "def cue(ctx: CueContext) -> bool:\n    return False\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n";
    for path in [
        "oughts/touched.txt",
        ".oughta/oughta.lock",
        ".oughta/rigs/y/touched.star",
        ".oughta/shared/touched.star",
        ".oughta/audits/touched.yaml",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\nz:\n  intent: Z.\n  when: never\n",
        );
        let body = format!("    {}\n    return Verdict.Pass", touch(path));
        write(p, ".oughta/rigs/x/rig.star", &probe_rig("", &body, 10000));
        write(p, ".oughta/rigs/y/rig.star", common::PASSING_RIG);
        write(p, ".oughta/rigs/z/rig.star", skip);
        assert_eq!(lock(p, &[]).0, 0);
        let (code, rows) = run(p, &[]);
        assert_eq!(code, 1, "{path}");
        for name in ["x", "y", "z"] {
            assert_eq!(
                (
                    rows[name]["verdict"].as_str(),
                    rows[name]["reason"].as_str()
                ),
                (Some("ERROR"), Some("boundary modified during the run")),
                "{path}: {name}"
            );
            assert!(
                !p.join(format!(".oughta/rigs/{name}/state/last.json"))
                    .exists(),
                "{path}: {name} recorded"
            );
        }
    }
    // drill's fallback reading, and lock's drill cases, likewise.
    let body = format!(
        "    {}\n    return Verdict.Pass",
        touch("oughts/touched.txt")
    );
    let dir = setup("always", &probe_rig("", &body, 10000));
    let p = dir.path();
    let (code, v) = common::json(p, &["drill"]);
    assert_eq!(code, 1);
    assert_eq!(
        (
            v["oughts"][0]["verdict"].as_str(),
            v["oughts"][0]["reason"].as_str()
        ),
        (Some("ERROR"), Some("boundary modified during the run"))
    );
    assert!(!p.join(".oughta/rigs/x/state/last.json").exists());
    let rig = format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    {}\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        touch("oughts/touched2.txt")
    );
    write(p, ".oughta/rigs/x/rig.star", &rig);
    let before = read(p, ".oughta/oughta.lock");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("Nothing was locked"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}
