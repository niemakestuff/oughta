# Shared probe logic for oughts about what oughta does: build the oughta under test and the
# sandbox helper (sandbox/src/main.rs), then run steps on a throwaway project in the temporary
# folder, never in this one. Make the steps with `write`, `read` and `run`; `oughta(...)` is
# the path of the oughta under test, to run. The rig decides on what the steps report.

load("cargo_test.star", "last_lines")

HELPER = ".oughta/shared/sandbox/Cargo.toml"

# Where the run's copies of oughta and the helper are: cargo relinks a binary on every build, even
# when nothing changed, so a probe never runs one from target/debug/ while another builds.
BINARIES = "target/sandbox-bin"

def oughta() -> str:
    """The path of the oughta under test, to run in the steps."""
    return BINARIES + "/oughta"

def build(ctx: SharedFixtureContext) -> dict[str, str]:
    """Builds oughta and the helper once per run and copies both into BINARIES: {} when done,
    {"fail": ...} when oughta doesn't compile, {"unknown": ...} otherwise."""
    built = ctx.run_command(["cargo", "build", "-q", "--bin", "oughta"])
    if not built.is_ok:
        return {"unknown": "could not run cargo: %s" % built.error.message}
    if built.value.exit_code != 0:
        output = last_lines(built.value.standard_error, 30)
        if "could not compile `oughta`" in output:
            return {"fail": "oughta doesn't compile:\n%s" % output}
        return {"unknown": "could not build oughta:\n%s" % output}
    helper = ctx.run_command(["cargo", "build", "-q", "--locked", "--manifest-path", HELPER, "--target-dir", "target"])
    if not helper.is_ok:
        return {"unknown": "could not run cargo: %s" % helper.error.message}
    if helper.value.exit_code != 0:
        return {"unknown": "could not build the sandbox helper:\n%s" % last_lines(helper.value.standard_error, 30)}
    copy = ["--copy-into", BINARIES, "target/debug/oughta", "target/debug/sandbox"]
    copied = ctx.run_command(["target/debug/sandbox"] + copy)
    if not copied.is_ok and copied.error.kind == "NotFound":
        # A path isn't given the system's suffixes: Windows needs .exe.
        copied = ctx.run_command(["target/debug/sandbox.exe"] + copy)
    if not copied.is_ok:
        return {"unknown": "could not run the sandbox helper: %s" % copied.error.message}
    if copied.value.exit_code != 0:
        return {"unknown": last_lines(copied.value.standard_error, 30)}
    return {}

SANDBOX_BINARIES = SharedFixture(build, timeout_in_ms = 900000)

def write(path: str, text: str) -> list[str]:
    """Writes `text` to `path` in the throwaway project."""
    return ["--write", path, text]

def read(path: str) -> list[str]:
    """Reports the file's text: {"text": "..."}, or {"text": None} when it's missing."""
    return ["--read", path]

def run(arguments: list[str], input: str | None = None, terminal: bool = False, folder: str = "", env: dict[str, str] = {}) -> list[str]:
    """Runs a program in the throwaway project (or its subfolder `folder`, created if missing),
    with `input` as standard input (none by default), on a terminal if asked, and with the
    variables in `env` set on top of the probe's environment. Reports
    {"exit_code", "stdout", "stderr", "ms", "timed_out"}; exit_code is None when it was killed,
    after 60 seconds."""
    steps = []
    if folder != "":
        steps += ["--dir", folder]
    if input != None:
        steps += ["--input", input]
    if terminal:
        steps.append("--terminal")
    for name, value in env.items():
        steps += ["--env", "%s=%s" % (name, value)]
    return steps + ["--run", str(len(arguments))] + arguments

def sandbox(ctx: ProbeContext, steps: list[str]) -> list | Verdict:
    """Gets the run's build of oughta and the helper (SANDBOX_BINARIES), then does the steps: a
    list of what each `run` and `read` reported, in order. If that can't be done, the verdict:
    Fail when oughta doesn't compile, Unknown otherwise."""
    built = ctx.use_shared_fixture(SANDBOX_BINARIES)
    if not built.is_ok:
        return Verdict.Unknown("could not build oughta and the sandbox helper: %s" % built.error.message)
    if "fail" in built.value:
        return Verdict.Fail(built.value["fail"])
    if "unknown" in built.value:
        return Verdict.Unknown(built.value["unknown"])
    done = ctx.run_command([BINARIES + "/sandbox"] + steps)
    if not done.is_ok and done.error.kind == "NotFound":
        # A path isn't given the system's suffixes: Windows needs .exe.
        done = ctx.run_command([BINARIES + "/sandbox.exe"] + steps)
    if not done.is_ok:
        return Verdict.Unknown("could not run the sandbox helper: %s" % done.error.message)
    if done.value.exit_code != 0:
        return Verdict.Unknown(last_lines(done.value.standard_error, 30))
    return json.decode(done.value.standard_output)
