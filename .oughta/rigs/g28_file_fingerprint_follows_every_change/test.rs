use crate::common;
use crate::helpers::rig::*;
use common::{setup, write};
use std::path::Path;

/// A cue that fires when `ctx.hash_files(["data"])` differs from the stored one, and a probe that
/// fails with that digest.
const FINGERPRINT_CUE: &str = "def cue(ctx: CueContext[str]) -> bool:
    current = ctx.hash_files([\"data\"]).value
    stored = ctx.read_store()
    ctx.write_store(current)
    return stored != current

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Fail(ctx.hash_files([\"data\"]).value)

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
";

/// A change to the files, by what it does.
type Change<'a> = (&'a str, Box<dyn Fn() + 'a>);

/// One run: whether the cue fired, and the digest the probe saw.
fn run(p: &Path) -> (String, String) {
    let (_, row) = run_x(p, &[], &[]);
    (
        row["result"].as_str().unwrap_or("").to_string(),
        row["reason"].as_str().unwrap_or("").to_string(),
    )
}

#[test]
fn g28_file_fingerprint_follows_every_change() {
    let dir = setup("whenever data changes", FINGERPRINT_CUE);
    let p = dir.path();
    write(p, "data/a.txt", "a\n");
    write(p, "data/b/c.txt", "c\n");
    let mut seen = vec![run(p)];
    assert_eq!(seen[0].0, "read", "never read: {seen:?}");
    assert_eq!(run(p).0, "skipped", "nothing changed: {seen:?}");
    let a = p.join("data/a.txt");
    let changes: Vec<Change> = vec![
        ("edited", Box::new(|| std::fs::write(&a, "A\n").unwrap())),
        (
            "line endings",
            Box::new(|| std::fs::write(&a, "A\r\n").unwrap()),
        ),
        ("added", Box::new(|| drop(write(p, "data/b/d.txt", "d\n")))),
        (
            "renamed",
            Box::new(|| std::fs::rename(p.join("data/b/d.txt"), p.join("data/b/e.txt")).unwrap()),
        ),
        (
            "moved to another folder",
            Box::new(|| std::fs::rename(p.join("data/b/e.txt"), p.join("data/e.txt")).unwrap()),
        ),
        (
            "deleted",
            Box::new(|| std::fs::remove_file(p.join("data/e.txt")).unwrap()),
        ),
        (
            "empty file added",
            Box::new(|| drop(write(p, "data/empty", ""))),
        ),
    ];
    for (change, make) in &changes {
        make();
        let found = run(p);
        assert_eq!(found.0, "read", "{change}: {seen:?}");
        assert_ne!(found.1, seen.last().unwrap().1, "{change}: {seen:?}");
        seen.push(found);
        assert_eq!(run(p).0, "skipped", "{change}, then nothing: {seen:?}");
    }
    // Committing changes nothing: no git is involved.
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(p)
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if git(&["init", "-q"]) {
        assert!(git(&["add", "-A"]) && git(&["commit", "-q", "-m", "all"]));
        assert_eq!(run(p).0, "skipped", "committed: {seen:?}");
    }
    // The same files with the same bytes give the same digest: after the line endings changed, and
    // after the file added then was renamed, moved and deleted.
    assert_eq!(seen[2].1, seen[6].1, "{seen:?}");
    let distinct: std::collections::BTreeSet<&String> = seen.iter().map(|s| &s.1).collect();
    assert_eq!(distinct.len(), seen.len() - 1, "{seen:?}");
    std::fs::remove_file(p.join("data/empty")).unwrap();
    assert_eq!(run(p), ("read".into(), seen[2].1.clone()));
}
