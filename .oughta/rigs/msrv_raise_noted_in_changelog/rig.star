# Reads every non-merge commit since the last release tag that changed Cargo.toml, with the lines
# it changed, and checks that each one raising rust-version (or setting one where there was none)
# says so in its title: release-plz makes the changelog from the commit titles.

load("shared:changed.star", "changed")
# The same commits as that rig checks: since the last release tag.
load("rig:conventional_commits", "since_last_release")

# Starts the line with each commit's title in the log the probe reads.
SEPARATOR = "--oughta-commit--"

# One commit: its title and the rust-version it removed and added ("" for none).
Change = record(title = str, old = str, new = str)

def value_of(line: str) -> str:
    """The version in a `rust-version = "1.99"` line, without the diff's leading sign."""
    rest = line[1:].strip()[len("rust-version"):].strip()
    if not rest.startswith("="):
        return ""
    return rest[1:].strip().strip("\"'")

def changes_in(log: str) -> list[Change]:
    """The commits in `git log -p -U0` output whose titles start with SEPARATOR."""
    changes = []
    title = None
    old = ""
    new = ""
    for line in log.splitlines() + [SEPARATOR]:
        if line.startswith(SEPARATOR):
            if title != None:
                changes.append(Change(title = title, old = old, new = new))
            title = line[len(SEPARATOR):]
            old = ""
            new = ""
        elif line.startswith("-rust-version") and old == "":
            old = value_of(line)
        elif line.startswith("+rust-version") and new == "":
            new = value_of(line)
    return changes

def numbers(version: str) -> list[int] | None:
    """`1.99.1` as [1, 99, 1], or None when it isn't a dotted version."""
    parts = version.split(".")
    if [part for part in parts if not part.isdigit()]:
        return None
    return [int(part) for part in parts]

def raises(change: Change) -> bool:
    new = numbers(change.new)
    if new == None:
        return False
    old = numbers(change.old) if change.old != "" else []
    return old == None or new > old

def noted(change: Change) -> bool:
    title = change.title.lower()
    for mark in ["`", "'", "\"", "(", ")", ",", ";", ":"]:
        title = title.replace(mark, " ")
    words = title.split()
    named = change.new in words or "v" + change.new in words
    return named and ("msrv" in words or "rust" in words)

def judge(log: str) -> Verdict:
    bad = []
    for change in changes_in(log):
        if raises(change) and not noted(change):
            bad.append("%s (rust-version %s -> %s)" % (change.title, change.old if change.old != "" else "unset", change.new))
    if bad:
        return Verdict.Fail("%d commit(s) raise rust-version without saying so in the title, such as `build: raise msrv to X`, so the changelog misses it:\n%s" % (len(bad), "\n".join(bad)))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, [])

def probe(ctx: ProbeContext) -> Verdict:
    revisions = since_last_release(ctx)
    if revisions.error != "":
        return Verdict.Unknown(revisions.error)
    log = ctx.run_command(["git", "log", "--no-merges", "--no-ext-diff", "--no-color", "-p", "-U0", "--format=" + SEPARATOR + "%s", revisions.range, "--", "Cargo.toml"])
    if not log.is_ok:
        return Verdict.Unknown("could not run git: %s" % log.error.message)
    if log.value.exit_code != 0:
        return Verdict.Unknown("git log %s exited %d: %s" % (revisions.range, log.value.exit_code, log.value.standard_error.strip()))
    return judge(log.value.standard_output)

def drill(param: str) -> Verdict:
    return judge(param)

def logged(title: str, old: str, new: str) -> str:
    """A commit as the probe's git log shows it."""
    lines = [SEPARATOR + title, "", "diff --git a/Cargo.toml b/Cargo.toml", "--- a/Cargo.toml", "+++ b/Cargo.toml", "@@ -5 +5 @@"]
    if old != "":
        lines.append("-rust-version = \"%s\"" % old)
    if new != "":
        lines.append("+rust-version = \"%s\"" % new)
    return "\n".join(lines) + "\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(drill, cases = [
            ("", Verdict.Pass),
            (logged("build: raise msrv to 1.100", "1.99", "1.100"), Verdict.Pass),
            (logged("build(deps): require rust 1.99.1 for the new toml parser", "1.99", "1.99.1"), Verdict.Pass),
            (logged("build: set the msrv to `1.80`", "", "1.80"), Verdict.Pass),
            # Lowered, or the line moved without changing.
            (logged("build: support older toolchains", "1.100", "1.99"), Verdict.Pass),
            (logged("build: sort the package fields", "1.99", "1.99"), Verdict.Pass),
            (logged("build: bump clap", "", ""), Verdict.Pass),
            # Raised, or set where there was none, with no note.
            (logged("build: bump clap", "1.99", "1.100"), Verdict.Fail("build: bump clap (rust-version 1.99 -> 1.100)")),
            (logged("build: declare the toolchain", "", "1.80"), Verdict.Fail("unset -> 1.80")),
            # The title names another version, or the version without saying what it is of.
            (logged("build: raise msrv to 1.10", "1.99", "1.100"), Verdict.Fail),
            (logged("build: require 1.100", "1.99", "1.100"), Verdict.Fail),
            # Only the commit that raises it counts.
            (logged("build: raise msrv to 1.100", "1.99", "1.100") + logged("build: bump clap", "1.100", "1.101"), Verdict.Fail("1.100 -> 1.101")),
        ])
    )
