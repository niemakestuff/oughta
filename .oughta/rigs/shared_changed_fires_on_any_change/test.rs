use crate::common;
use crate::helpers::self_hosting::*;
use std::process::Command;

#[test]
fn shared_changed_fires_on_any_change() {
    // The probe calls the cue helper, so its 1-second limit can't make the test flaky.
    let dir = shared_project(
        "load(\"shared:changed.star\", \"changed\")\n\n\
         def probe(ctx: ProbeContext[str]) -> Verdict:\n    \
         print(\"fired\" if changed(ctx, [\"src\"]) else \"quiet\")\n    \
         text = ctx.read_file(\"src/a.txt\")\n    \
         if text.is_ok and \"fail\" in text.value:\n        return Verdict.Fail(\"asked to\")\n    \
         return Verdict.Pass\n\n\
         def main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let p = dir.path();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(p)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    common::write(p, "src/a.txt", "one\n");
    common::write(p, "README.md", "readme\n");
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "start"]);
    let fired = |expected: &str, verdict: &str, step: &str| {
        let (v, reason, output) = read_x(p, &[]);
        assert_eq!(
            (v.as_str(), output.as_str()),
            (verdict, expected),
            "{step}: {reason}"
        );
    };
    fired("fired", "PASS", "never read");
    fired("quiet", "PASS", "nothing changed");
    common::write(p, "src/a.txt", "two\n");
    fired("fired", "PASS", "an edit");
    fired("quiet", "PASS", "nothing changed since");
    common::write(p, "src/a.txt", "three\n");
    fired("fired", "PASS", "another edit to a modified file");
    common::write(p, "src/new.txt", "new\n");
    fired("fired", "PASS", "an untracked file");
    common::write(p, "README.md", "changed\n");
    fired("quiet", "PASS", "a change outside the paths");
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "next"]);
    fired("fired", "PASS", "a commit");
    common::write(p, "src/a.txt", "fail\n");
    fired("fired", "FAIL", "a failing edit");
    fired("fired", "FAIL", "not passing, unchanged");
    common::write(p, "src/a.txt", "fixed\n");
    fired("fired", "PASS", "a fix");
    fired("quiet", "PASS", "passing, unchanged");
    std::fs::remove_dir_all(p.join(".git")).unwrap();
    fired("fired", "PASS", "no git");
    fired("fired", "PASS", "still no git");
}
