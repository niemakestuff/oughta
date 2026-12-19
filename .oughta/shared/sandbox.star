# Shared probe logic for oughts about what oughta does: build the oughta under test and the
# sandbox helper (sandbox/src/main.rs), then run steps on a throwaway project in the temporary
# folder, never in this one. Make the steps with `write`, `read` and `run`; `oughta(...)` is
# the path of the oughta under test, to run. The rig decides on what the steps report.

load("cargo_test.star", "last_lines")

HELPER = ".oughta/shared/sandbox/Cargo.toml"

# A probe passes its CARGO_TARGET_DIR ("" when unset), so it builds where cargo test does.
def target(target_dir: str) -> str:
    if target_dir != "":
        return target_dir
    return "target"

def oughta(target_dir: str) -> str:
    return target(target_dir) + "/debug/oughta"

def write(path: str, text: str) -> list[str]:
    """Writes `text` to `path` in the throwaway project."""
    return ["--write", path, text]

def read(path: str) -> list[str]:
    """Reports the file's text: {"text": "..."}, or {"text": None} when it's missing."""
    return ["--read", path]

def run(arguments: list[str], input: str | None = None, terminal: bool = False, folder: str = "") -> list[str]:
    """Runs a program in the throwaway project (or its subfolder `folder`, created if missing),
    with `input` as standard input (none by default) and on a terminal if asked. Reports
    {"exit_code", "stdout", "stderr", "ms", "timed_out"}; exit_code is None when it was killed,
    after 60 seconds."""
    steps = []
    if folder != "":
        steps += ["--dir", folder]
    if input != None:
        steps += ["--input", input]
    if terminal:
        steps.append("--terminal")
    return steps + ["--run", str(len(arguments))] + arguments

def sandbox(ctx: Context, target_dir: str, steps: list[str]) -> list | Verdict:
    """Builds oughta and the helper, then does the steps: a list of what each `run` and `read`
    reported, in order. If that can't be done, the verdict: Fail when oughta doesn't compile,
    Unknown otherwise."""
    folder = target(target_dir)
    built = ctx.run_command(["cargo", "build", "-q", "--bin", "oughta", "--target-dir", folder])
    if not built.is_ok:
        return Verdict.Unknown("could not run cargo: %s" % built.error.message)
    if built.value.exit_code != 0:
        output = last_lines(built.value.standard_error, 30)
        if "could not compile `oughta`" in output:
            return Verdict.Fail("oughta doesn't compile:\n%s" % output)
        return Verdict.Unknown("could not build oughta:\n%s" % output)
    helper = ctx.run_command(["cargo", "build", "-q", "--locked", "--manifest-path", HELPER, "--target-dir", folder])
    if not helper.is_ok:
        return Verdict.Unknown("could not run cargo: %s" % helper.error.message)
    if helper.value.exit_code != 0:
        return Verdict.Unknown("could not build the sandbox helper:\n%s" % last_lines(helper.value.standard_error, 30))
    done = ctx.run_command([folder + "/debug/sandbox"] + steps)
    if not done.is_ok and done.error.kind == "NotFound":
        # A path isn't given the system's suffixes: Windows needs .exe.
        done = ctx.run_command([folder + "/debug/sandbox.exe"] + steps)
    if not done.is_ok:
        return Verdict.Unknown("could not run the sandbox helper: %s" % done.error.message)
    if done.value.exit_code != 0:
        return Verdict.Unknown(last_lines(done.value.standard_error, 30))
    return json.decode(done.value.standard_output)
