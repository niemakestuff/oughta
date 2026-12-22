use crate::common;
use crate::helpers::run::*;
use common::{lock, read, write};

#[test]
fn g05_readings_cant_change_the_boundary() {
    // x touches one file; y doesn't; z's cue says not now.
    let skip = "def cue(ctx: CueContext) -> bool:\n    return False\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";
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
            "intent: t\nx:\n  intent: X.\n  checked: always\ny:\n  intent: Y.\n  checked: always\nz:\n  intent: Z.\n  checked: never\n",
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
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    {}\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"no\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
        touch("oughts/touched2.txt")
    );
    write(p, ".oughta/rigs/x/rig.star", &rig);
    let before = read(p, ".oughta/oughta.lock");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("Nothing was locked"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}

#[test]
fn g05_shared_fixture_finishes_before_the_last_hash() {
    use crate::helpers::shared_fixtures::*;
    // The fixture writes into the boundary after its only asker gave up waiting: the run waits
    // for it before hashing the boundary again, so no reading of that run counts.
    let late = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"echo x> .oughta\\shared\\late.txt\"]"
    } else {
        "[\"sh\", \"-c\", \"echo x > .oughta/shared/late.txt\"]"
    };
    let star = format!(
        "def create_late(ctx: SharedFixtureContext) -> int:\n    ctx.run_command({})\n    ctx.run_command({late})\n    return 1\n\n\
LATE = SharedFixture(create_late, timeout_in_ms = 30000)\n",
        common::sleep_cmd(2)
    );
    let impatient = fixture_rig("late.star", "LATE", "Verdict.Pass", 500);
    let dir = fixture_project(
        &[("a", &impatient), ("b", common::PASSING_RIG)],
        &[(".oughta/shared/late.star", &star)],
    );
    let p = dir.path();
    let (code, found) = readings(p, &[]);
    assert_eq!(code, 1);
    assert!(p.join(".oughta/shared/late.txt").is_file());
    for name in ["a", "b"] {
        assert_eq!(
            found[name],
            ("ERROR".into(), "boundary modified during the run".into()),
            "{found:?}"
        );
    }
}
