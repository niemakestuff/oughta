load("shared:changed.star", "changed")

# `git status` and `git diff` refresh the index and take .git/index.lock to write it; killed at a
# time limit, they leave the lock behind. --no-optional-locks makes them skip that write.
FOLDERS = [".oughta", "examples", "docs"]
FLAG = "\"--no-optional-locks\""
# This rig quotes the patterns it looks for.
OWN = ".oughta/rigs/git_takes_no_optional_locks/"

def runs_status_or_diff(line: str) -> bool:
    if "\"git\", \"status\"" in line or "\"git\", \"diff\"" in line:
        return True
    # A helper that prepends "git": git(ctx, ["status", ...]).
    return "git" in line and ("[\"status\"" in line or "[\"diff\"" in line)

def problems(files: dict[str, str]) -> list[str]:
    out = []
    for path in sorted(files.keys()):
        text = files[path]
        if FLAG in text:
            continue
        lines = text.split("\n")
        for n in range(len(lines)):
            if runs_status_or_diff(lines[n]):
                out.append("%s:%d: runs git status or diff without --no-optional-locks" % (path, n + 1))
    return out

def judge(files: dict[str, str]) -> Verdict:
    found = problems(files)
    if len(found) > 0:
        return Verdict.Fail("\n".join(found))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, FOLDERS)

def probe(ctx: ProbeContext) -> Verdict:
    files = {}
    for folder in FOLDERS:
        listed = ctx.list_files(folder)
        if not listed.is_ok:
            return Verdict.Unknown("could not list %s: %s" % (folder, listed.error.message))
        for path in listed.value:
            if not (path.endswith(".star") or path.endswith(".md")) or "/state/" in path or path.startswith(OWN):
                continue
            text = ctx.read_file(path)
            if not text.is_ok:
                return Verdict.Unknown("could not read %s: %s" % (path, text.error.message))
            files[path] = text.value
    if len(files) == 0:
        return Verdict.Unknown("found no rigs or docs to check")
    return judge(files)

def case(param: dict[str, str]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(case, cases = [
            ({"a.star": "ctx.run_command([\"git\", \"--no-optional-locks\", \"status\"])"}, Verdict.Pass),
            ({"a.star": "ctx.run_command([\"git\", \"--no-optional-locks\"] + arguments)\ngit(ctx, [\"status\", \"--porcelain\"])"}, Verdict.Pass),
            ({"a.star": "ctx.run_command([\"git\", \"ls-files\"])\nrun([\"status\"])"}, Verdict.Pass),
            ({"a.star": "ctx.run_command([\"git\", \"status\", \"--porcelain\"])"}, Verdict.Fail("a.star:1")),
            ({"a.md": "x\nctx.run_command([\"git\", \"diff\", base])"}, Verdict.Fail("a.md:2")),
            ({"a.star": "ctx.run_command([\"git\"] + arguments)\ngit_output(ctx, [\"status\", \"--\"])"}, Verdict.Fail("a.star:2")),
        ])
    )
