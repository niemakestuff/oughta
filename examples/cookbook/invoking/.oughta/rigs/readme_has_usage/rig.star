# readme_has_usage: reads README.md; a fast check, read on every run.

# The decision logic, shared by the probe and the drill probe.
def judge(text: str) -> Verdict:
    lines = text.splitlines()
    for n in range(len(lines)):
        if lines[n].strip() == "## Usage":
            body = []
            for line in lines[n + 1:]:
                if line.startswith("#"):
                    break
                if line.strip():
                    body.append(line)
            if body:
                return Verdict.Pass
            return Verdict.Fail("the Usage section of README.md is empty")
    return Verdict.Fail("README.md has no \"## Usage\" section")

def probe(ctx: ProbeContext) -> Verdict:
    result = ctx.read_file("README.md")
    if not result.is_ok:
        if result.error.kind == "NotFound":
            return Verdict.Fail("README.md is missing")
        return Verdict.Unknown(result.error.message)
    return judge(result.value)

def drill_case(param: str) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_probe(probe, timeout_in_ms = 5000)
        .set_drill_probe(drill_case, cases = [
            ("# App\n\n## Usage\n\nRun `app`.\n", Verdict.Pass),
            ("# App\n\n## Usage\n\n## License\n\nMIT\n", Verdict.Fail),
            ("# App\n\nSome text.\n", Verdict.Fail),
        ])
    )
