use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, drift_of, lock, status_json, write};
use std::path::Path;

#[test]
fn broken_lists_every_invalid_rig() {
    let rig = |prefix: &str| format!("{prefix}{PASSING_RIG}");
    let main_with = |chain: &str| {
        format!(
            "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return {chain}\n"
        )
    };
    let probe_with = |params: &str| {
        format!(
            "def probe(ctx: ProbeContext{params}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        )
    };
    let drill_with = |cases: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef judge(param: int) -> Verdict:\n    return Verdict.Pass if param < 10 else Verdict.Fail(\"big\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(judge, cases = {cases})\n"
        )
    };
    // (what, when, files in the rig folder, other files) for an ought `x` in `oughts/t.yaml`.
    let cases: Vec<BrokenCase> = vec![
        ("parse error", "always", vec![("rig.star", "def probe(:\n".into())], vec![]),
        ("type error", "always", vec![("rig.star", rig("X: int = \"a\"\n"))], vec![]),
        ("no main()", "always", vec![("rig.star", "X = 1\n".into())], vec![]),
        (
            "main() returns no Rig",
            "always",
            vec![("rig.star", "def main() -> int:\n    return 1\n".into())],
            vec![],
        ),
        ("no probe", "hourly", vec![("rig.star", main_with("Rig().set_cue(cue)"))], vec![]),
        ("a method twice", "hourly", vec![("rig.star", main_with("Rig().set_cue(cue).set_cue(cue).set_probe(probe)"))], vec![]),
        ("a cue for always", "always", vec![("rig.star", main_with("Rig().set_cue(cue).set_probe(probe)"))], vec![]),
        ("no cue for prose", "hourly", vec![("rig.star", main_with("Rig().set_probe(probe)"))], vec![]),
        ("a bad parameter name", "always", vec![("rig.star", probe_with(", foo: str"))], vec![]),
        ("an injected parameter not str", "always", vec![("rig.star", probe_with(", HOME: int = 0"))], vec![]),
        ("drill cases that can't fail", "always", vec![("rig.star", drill_with("[(1, Verdict.Pass)]"))], vec![]),
        ("a mistyped drill case", "always", vec![("rig.star", drill_with("[(1, Verdict.Pass), (\"a\", Verdict.Fail)]"))], vec![]),
        (
            "mismatched store types",
            "hourly",
            vec![(
                "rig.star",
                "def cue(ctx: CueContext[int]) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext[str]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n".into(),
            )],
            vec![],
        ),
        (
            "a load loop",
            "always",
            vec![
                ("rig.star", rig("load(\"a.star\", \"A\")\n")),
                ("a.star", "load(\"b.star\", \"B\")\nA = 1\n".into()),
                ("b.star", "load(\"a.star\", \"A\")\nB = 1\n".into()),
            ],
            vec![],
        ),
        (
            "a load with ..",
            "always",
            vec![("rig.star", rig("load(\"../y/h.star\", \"H\")\n"))],
            vec![(".oughta/rigs/y/h.star", "H = 1\n")],
        ),
        (
            "a load of an ignored file",
            "always",
            vec![
                ("rig.star", rig("load(\"h.star\", \"H\")\n")),
                ("h.star", "H = 1\n".into()),
                (".gitignore", "h.star\n".into()),
            ],
            vec![],
        ),
        (
            "a load of an abstract ought",
            "always",
            vec![("rig.star", rig("load(\"rig:t\", \"H\")\n"))],
            vec![],
        ),
        (
            "rig.star matched by a .gitignore",
            "always",
            vec![("rig.star", PASSING_RIG.into()), (".gitignore", "rig.star\n".into())],
            vec![],
        ),
        ("no rig.star", "always", vec![("helper.star", "H = 1\n".into())], vec![]),
    ];
    // The reason each case shows in `oughta status`.
    let reasons = [
        ("parse error", "Parse error"),
        ("type error", "does not match the type annotation"),
        ("no main()", "has no main()"),
        ("main() returns no Rig", "main() must return a Rig"),
        ("no probe", "the rig has no probe"),
        ("a method twice", "Rig.set_cue is called twice"),
        (
            "a cue for always",
            "the rig has a cue, but its ought's when is `always`",
        ),
        ("no cue for prose", "the rig has no cue"),
        ("a bad parameter name", "parameter `foo`"),
        ("an injected parameter not str", "must be typed str"),
        (
            "drill cases that can't fail",
            "at least one case expecting Verdict.Pass and one",
        ),
        ("a mistyped drill case", "doesn't match param's type"),
        ("mismatched store types", "different store types"),
        ("a load loop", "load loop"),
        ("a load with ..", "without `..` or absolute paths"),
        ("a load of an ignored file", "outside the hashed set"),
        ("a load of an abstract ought", "is not a concrete ought"),
        (
            "rig.star matched by a .gitignore",
            "rig.star is matched by a .gitignore",
        ),
        ("no rig.star", "rig.star is missing"),
    ];
    for (what, when, rig_files, others) in cases {
        let dir = common::project();
        let p = dir.path();
        write(
            p,
            "oughts/t.yaml",
            &format!("intent: t\nx:\n  intent: X.\n  when: {when}\n"),
        );
        for (name, text) in &rig_files {
            write(p, &format!(".oughta/rigs/x/{name}"), text);
        }
        for (path, text) in &others {
            write(p, path, text);
        }
        let s = status_json(p);
        assert_eq!(s["x"]["drift"], "BROKEN", "{what}: {}", s["x"]);
        let line = line_of(&status_text(p), "x");
        let why = reasons
            .iter()
            .find(|(w, _)| *w == what)
            .map(|(_, r)| *r)
            .unwrap();
        assert!(line.contains(why), "{what}: {line}");
        let (code, out) = lock(p, &["x"]);
        assert_eq!(code, 1, "{what}: {out}");
        assert!(out.contains("not locked: x — BROKEN"), "{what}: {out}");
    }
    // Locked, then its rig folder disappears; and a symlink in the hashed set. Symlinks need
    // Developer Mode or admin rights on Windows: without them this test can't check that case.
    let refused = |p: &Path, name: &str, why: &str| {
        assert_eq!(drift_of(p, name), "BROKEN");
        let line = line_of(&status_text(p), name);
        assert!(line.contains(why), "{line}");
        let (code, out) = lock(p, &[name]);
        assert_eq!(code, 1, "{out}");
        assert!(
            out.contains(&format!("not locked: {name} — BROKEN")),
            "{out}"
        );
    };
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    refused(p, "one", "its rig folder .oughta/rigs/one/ is missing");
    let dir = locked_project();
    let p = dir.path();
    let target = p.join(".oughta/rigs/two/rig.star");
    let link = p.join(".oughta/rigs/two/link.star");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link);
    if let Err(e) = made {
        panic!("can't make a symlink here, so the symlink case isn't checked: {e}");
    }
    refused(p, "two", ".oughta/rigs/two/link.star is a symlink");
}
