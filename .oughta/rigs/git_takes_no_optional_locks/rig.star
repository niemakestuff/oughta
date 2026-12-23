load("shared:changed.star", "changed")

# `git status` and `git diff` refresh the index and take .git/index.lock to write it; killed at a
# time limit, they leave the lock behind. --no-optional-locks makes them skip that write.
FOLDERS = [".oughta", "examples", "docs"]
FLAG = "\"--no-optional-locks\""
GIT = "\"git\""
SUBCOMMANDS = ["\"status\"", "\"diff\""]
IDENTIFIER = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"
# The longest call read, so a parenthesis left open in a doc can't run on through the file.
LONGEST_CALL = 2000
# This rig quotes the patterns it looks for.
OWN = ".oughta/rigs/git_takes_no_optional_locks/"

def arguments(text: str, opened: int) -> str:
    """What the call whose parenthesis opens at `opened` is given, without whitespace."""
    depth = 0
    quoted = False
    end = min(len(text), opened + LONGEST_CALL)
    for i in range(opened, end):
        c = text[i]
        if quoted:
            if c == "\"" and text[i - 1] != "\\":
                quoted = False
        elif c == "\"":
            quoted = True
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                end = i
                break
    return "".join(text[opened + 1:end].split())

def calls(text: str) -> list[(str, int, str)]:
    """Each call of run_command or of a function named with git, outside a def line: its name,
    line and arguments."""
    out = []
    for needle in ["run_command", "git"]:
        at = text.find(needle)
        for _ in range(len(text)):
            if at < 0:
                break
            # The whole name the needle is part of.
            start = at
            for _ in range(at):
                if start == 0 or text[start - 1] not in IDENTIFIER:
                    break
                start -= 1
            end = at
            for _ in range(at, len(text)):
                if end == len(text) or text[end] not in IDENTIFIER:
                    break
                end += 1
            if end < len(text) and text[end] == "(" and text[max(0, start - 4):start] != "def ":
                out.append((text[start:end], text.count("\n", 0, start) + 1, arguments(text, end)))
            at = text.find(needle, end)
    return out

def runs_status_or_diff(args: str) -> bool:
    return any([s in args for s in SUBCOMMANDS])

def helpers(text: str) -> dict[str, bool]:
    """Functions named with git that run git: whether every git they run passes the flag."""
    out = {}
    parts = ("\n" + text).split("\ndef ")
    for body in parts[1:]:
        name = body.split("(")[0].strip()
        if "git" not in name:
            continue
        runs = [args for (callee, _, args) in calls(body) if callee == "run_command" and GIT in args]
        if len(runs) > 0:
            out[name] = all([FLAG in args for args in runs])
    return out

def problems(files: dict[str, str]) -> list[str]:
    # Helpers from every file, for those loaded from another; a file's own come first.
    shared = {}
    for path in files:
        for name, flagged in helpers(files[path]).items():
            shared[name] = shared.get(name, True) and flagged
    out = []
    for path in sorted(files.keys()):
        text = files[path]
        own = helpers(text)
        for (name, line, args) in calls(text):
            if not runs_status_or_diff(args):
                continue
            if name == "run_command":
                ok = GIT not in args or FLAG in args
            else:
                ok = own.get(name, shared.get(name, False))
            if not ok:
                out.append("%s:%d: runs git status or diff without --no-optional-locks" % (path, line))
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

FLAGGED_HELPER = "def git(ctx: Context, arguments: list[str]) -> None:\n    ctx.run_command([\"git\", \"--no-optional-locks\"] + arguments)\n"
BARE_HELPER = "def git_output(ctx: Context, arguments: list[str]) -> None:\n    ctx.run_command([\"git\"] + arguments)\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(case, cases = [
            ({"a.star": "ctx.run_command([\"git\", \"--no-optional-locks\", \"status\"])"}, Verdict.Pass),
            ({"a.star": FLAGGED_HELPER + "git(ctx, [\"status\", \"--porcelain\"])"}, Verdict.Pass),
            ({"s.star": FLAGGED_HELPER, "a.star": "git(ctx, [\"diff\"])"}, Verdict.Pass),
            ({"a.star": "ctx.run_command([\"git\", \"ls-files\"])\nrun([\"status\"])"}, Verdict.Pass),
            ({"a.star": "ctx.run_command([\"git\", \"status\", \"--porcelain\"])"}, Verdict.Fail("a.star:1")),
            ({"a.md": "x\nctx.run_command([\"git\", \"diff\", base])"}, Verdict.Fail("a.md:2")),
            ({"a.star": BARE_HELPER + "git_output(ctx, [\"status\", \"--\"])"}, Verdict.Fail("a.star:3")),
            ({"a.star": "git_output(ctx, [\"status\"])"}, Verdict.Fail("a.star:1")),
            # Each call on its own, however it's written.
            ({"a.star": "ctx.run_command([\"git\", \"--no-optional-locks\", \"status\"])\nctx.run_command([\"git\", \"diff\"])"}, Verdict.Fail("a.star:2")),
            ({"a.star": "ctx.run_command([\n    \"git\",\n    \"status\",\n])"}, Verdict.Fail("a.star:1")),
            ({"a.star": "ctx.run_command([\"git\",\"diff\"])"}, Verdict.Fail("a.star:1")),
            ({"a.star": "ctx.run_command([\"git\", \"-C\", d, \"status\"])"}, Verdict.Fail("a.star:1")),
        ])
    )
