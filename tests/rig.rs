//! The rig contract: layout and `main()`, execution, the Starlark dialect, `Context`,
//! environment variables, the store, loading, results and meta-oughts (sections 3.2.1, 4).

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/rig.rs"]
mod helpers;

use helpers::*;

use common::{lock, oughta, read, setup, write};
use serde_json::Value;

// ---- 3.2.1 Rig layout and main() ----

// ---- 4.1 Execution ----

// ---- 4.2 Rig language ----

// ---- 4.2 Context ----

// ---- 4.2 Environment variables ----

// ---- 4.2 Store ----

// ---- 4.2 Loading ----

#[test]
fn loaded_rigs_run_only_their_top_level() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\ny:\n  intent: Y.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "load(\"rig:y\", \"helper\")\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Fail(helper())\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    // y's relative load starts from y's folder; its main() is never called by x.
    write(
        p,
        ".oughta/rigs/y/rig.star",
        "load(\"lib/c.star\", \"C\")\n\ndef helper() -> str:\n    return \"from y \" + C\n\ndef probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    print(\"main of y ran\")\n    return Rig().probe(probe)\n",
    );
    write(p, ".oughta/rigs/y/lib/c.star", "C = \"c\"\n");
    assert_eq!(lock(p, &[]).0, 0);
    let (_, row) = run_x(p, &["x"], &[]);
    assert_eq!(row["reason"], "from y c", "{row}");
    assert!(!read(p, ".oughta/rigs/x/state/last.output").contains("main of y ran"));
}

// ---- 4.3 Results ----

// ---- 4.4 Meta-oughts ----

#[test]
fn created_context_reads_the_target_store_read_only() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: Context[int]) -> Verdict:\n    ctx.write_store(5)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let env = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!(
            "def probe(ctx: Context, OUGHTA_FOO: str) -> Verdict:\n    c = ctx.create_ctx_for_rig(\"x\")\n    before = c.read_store()\n    c.write_store(9)\n    out = c.run_command({env}).value.standard_output\n    return Verdict.Fail(\"%s %s %s %s\" % (c.ought_name, before, c.read_store(), \"OUGHTA_FOO\" in out))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        ),
    );
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).args(["run", "x"]).assert().success();
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    // Its name, the target's store, writes discarded, nothing injected.
    assert_eq!(v["oughts"][0]["reason"], "x 5 5 False", "{v}");
    assert!(read(p, ".oughta/rigs/x/state/store.json").contains('5'));
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
}

#[test]
fn rigs_get_the_root_without_the_verbatim_prefix() {
    let print = if cfg!(windows) {
        r#"["cmd", "/C", "echo %OUGHTA_IS_RUNNING%"]"#
    } else {
        r#"["sh", "-c", "echo \"$OUGHTA_IS_RUNNING\""]"#
    };
    let body = format!(
        "    out = ctx.run_command({print}).value.standard_output\n    return Verdict.Fail(out.strip())"
    );
    let dir = setup("always", &probe_rig("", &body));
    let (_, reason) = verdict(dir.path(), &[]);
    // The canonical root; on Windows, canonicalize gives the verbatim form \\?\C:\....
    let canonical = std::fs::canonicalize(dir.path()).unwrap();
    let canonical = canonical.to_str().unwrap();
    let expected = canonical.strip_prefix(r"\\?\").unwrap_or(canonical);
    assert!(!reason.starts_with(r"\\?\"), "{reason}");
    assert_eq!(reason, expected);
}

// ---- 4.5 Hashing boundary ----
