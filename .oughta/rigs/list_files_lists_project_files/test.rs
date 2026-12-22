use crate::common;
use crate::helpers::rig::*;
use common::{setup, write};

/// A probe that fails with what `ctx.list_files` gives for each path, `|`-separated: the files
/// it lists, comma-separated (only those under `data/` or named `.git` for "."), or the error's
/// kind.
const LIST: &str = "    out = []\n    for path in [\"data\", \"data/b/c.txt\", \"./data/a.txt\", \".\", \"data/missing\", \"data/ignored\", \"data/x.log\"]:\n        r = ctx.list_files(path)\n        if not r.is_ok:\n            out.append(r.error.kind)\n            continue\n        listed = r.value\n        if path == \".\":\n            listed = [f for f in listed if f.startswith(\"data/\") or \".git\" in f.split(\"/\")]\n        out.append(\",\".join(listed))\n    return Verdict.Fail(\" | \".join(out))";

#[test]
fn list_files_lists_project_files() {
    let dir = setup("always", &probe_rig("", LIST));
    let p = dir.path();
    write(p, "data/b/c.txt", "c\n");
    write(p, "data/a.txt", "a\n");
    write(p, "data/Z.txt", "z\n");
    write(p, "data/.gitignore", "*.log\nignored/\n");
    write(p, "data/x.log", "log\n");
    write(p, "data/ignored/y.txt", "y\n");
    // .git is left out, a folder or a file (a worktree's or a submodule's).
    write(p, ".git/HEAD", "ref: refs/heads/main\n");
    write(p, "data/sub/.git", "gitdir: ../../.git/modules/sub\n");
    let all = "data/.gitignore,data/Z.txt,data/a.txt,data/b/c.txt";
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            format!("{all} | data/b/c.txt | data/a.txt | {all} | NotFound |  | ")
        )
    );
    // A path leaving the project root is a bug: ERROR, worded as for ctx.read_file.
    let outside = if cfg!(windows) { "C:/x" } else { "/etc" };
    for path in ["../x", "data/../../x", outside] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!("    r = ctx.list_files(\"{path}\")\n    return Verdict.Pass"),
            ),
        );
        let (kind, reason) = verdict(dir.path(), &[]);
        assert_eq!(kind, "ERROR", "{path}");
        assert!(
            reason.contains(&format!(
                "ctx.list_files takes a path relative to the project root, without `..`: `{path}`"
            )),
            "{path}: {reason}"
        );
    }
    // A symbolic link is listed by its own path, never followed into.
    #[cfg(unix)]
    {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                "    return Verdict.Fail(\",\".join(ctx.list_files(\"data\").value))",
            ),
        );
        let p = dir.path();
        write(p, "data/real/a.txt", "a\n");
        write(p, "outside/b.txt", "b\n");
        std::os::unix::fs::symlink(p.join("outside"), p.join("data/folder")).unwrap();
        std::os::unix::fs::symlink(p.join("data/real/a.txt"), p.join("data/file")).unwrap();
        std::os::unix::fs::symlink(p.join("nowhere"), p.join("data/dangling")).unwrap();
        assert_eq!(
            verdict(p, &[]),
            (
                "FAIL".into(),
                "data/dangling,data/file,data/folder,data/real/a.txt".into()
            )
        );
    }
}
