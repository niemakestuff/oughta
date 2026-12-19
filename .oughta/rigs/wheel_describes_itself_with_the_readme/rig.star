load("shared:changed.star", "RELEASE", "changed")

# Builds a wheel with release.yml's own wheel script, in a temporary directory with copies of the
# files it reads, and reads back its METADATA: the headers declare Markdown, and the body, after
# the blank line that ends them, is README.md.
WORKFLOW = ".github/workflows/release.yml"
README = "README.md"

# Runs the wheel script (argv[1]) as the build job does and prints the wheel's METADATA.
BUILD = """
import os, shutil, subprocess, sys, tempfile, zipfile
with tempfile.TemporaryDirectory() as d:
    for f in ["README.md", "LICENSE-MIT", "LICENSE-APACHE"]:
        shutil.copy(f, d)
    with open(os.path.join(d, "THIRD-PARTY-LICENSES.txt"), "w") as f:
        f.write("notices")
    os.mkdir(os.path.join(d, "out"))
    with open(os.path.join(d, "oughta"), "wb") as f:
        f.write(b"binary")
    with open(os.path.join(d, "build.py"), "w", encoding="utf-8") as f:
        f.write(sys.argv[1])
    subprocess.run([sys.executable, "-I", "build.py", "oughta", "1.2.3", "linux_x86_64", "oughta"], cwd=d, check=True)
    with zipfile.ZipFile(os.path.join(d, "out", "oughta-1.2.3-py3-none-linux_x86_64.whl")) as z:
        metadata = z.read("oughta-1.2.3.dist-info/METADATA")
sys.stdout.buffer.write(metadata)
"""

def wheel_script(text: str) -> str | None:
    start = text.find("<<'PY'\n")
    end = text.find("\n          PY\n")
    if start < 0 or end < start:
        return None
    lines = []
    for line in text[start + len("<<'PY'\n"):end].splitlines():
        lines.append(line[10:] if line.startswith("          ") else line)
    return "\n".join(lines) + "\n"

def judge(metadata: str, readme: str) -> Verdict:
    at = metadata.find("\n\n")
    if at < 0:
        return Verdict.Fail("METADATA has no description: no blank line after its headers")
    headers = metadata[:at].splitlines()
    body = metadata[at + 2:]
    problems = []
    if "Description-Content-Type: text/markdown" not in headers:
        problems.append("METADATA doesn't declare Description-Content-Type: text/markdown")
    if body != readme:
        problems.append("the METADATA body isn't README.md (%d characters, README.md has %d)" % (len(body), len(readme)))
    if len(problems) > 0:
        return Verdict.Fail("\n".join(problems))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, RELEASE)

def probe(ctx: ProbeContext) -> Verdict:
    texts = []
    for path in [WORKFLOW, README]:
        text = ctx.read_file(path)
        if not text.is_ok:
            return Verdict.Fail("could not read %s: %s" % (path, text.error.message))
        texts.append(text.value.replace("\r\n", "\n"))
    script = wheel_script(texts[0])
    if script == None:
        return Verdict.Fail("release.yml has no wheel script")
    errors = []
    for python in ["python3", "python"]:
        built = ctx.run_command([python, "-I", "-c", BUILD, script])
        if not built.is_ok:
            errors.append("%s: %s" % (python, built.error.message))
            continue
        if built.value.exit_code != 0:
            errors.append("%s exited %d: %s" % (python, built.value.exit_code, built.value.standard_error.strip()))
            continue
        return judge(built.value.standard_output.replace("\r\n", "\n"), texts[1])
    return Verdict.Unknown("couldn't build a wheel with Python:\n" + "\n".join(errors))

# Drill cases: a METADATA, judged against this README.
SAMPLE_README = "# oughta\n\nA test runner.\n"

def drill(param: str) -> Verdict:
    return judge(param, SAMPLE_README)

HEADERS = "Metadata-Version: 2.4\nName: oughta\nVersion: 1.2.3\nDescription-Content-Type: text/markdown\n"

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill, cases = [
            (HEADERS + "\n" + SAMPLE_README, Verdict.Pass),
            # No description.
            (HEADERS, Verdict.Fail),
            (HEADERS + "\n", Verdict.Fail),
            # The README as plain text.
            (HEADERS.replace("Description-Content-Type: text/markdown\n", "") + "\n" + SAMPLE_README, Verdict.Fail),
            # Another text, or the README cut short.
            (HEADERS + "\nA tool.\n", Verdict.Fail),
            (HEADERS + "\n" + SAMPLE_README[:-1], Verdict.Fail),
            # The README glued to the headers, without the blank line: it reads as headers.
            (HEADERS + SAMPLE_README, Verdict.Fail),
        ])
    )
