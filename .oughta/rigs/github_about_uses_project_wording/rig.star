# The About description lives on GitHub, outside the repository: no file change shows it changed,
# so the rig looks once a day. It asks gh for the description of the repository Cargo.toml names
# and compares it with Cargo.toml's description, so the sentence is written in one place.

GITHUB = "https://github.com/"

# The quoted value of Cargo.toml's first `key = "..."` line, or None.
def manifest_value(manifest: str, key: str) -> str | None:
    for line in manifest.replace("\r\n", "\n").split("\n"):
        if line.startswith(key + " = \"") and line.endswith("\""):
            return line[len(key + " = \""):-1]
    return None

def judge(param: dict[str, str]) -> Verdict:
    """param: `manifest`, Cargo.toml's text, and `about`, the About description gh printed."""
    description = manifest_value(param["manifest"], "description")
    if description == None:
        return Verdict.Fail("Cargo.toml has no description")
    about = param["about"].strip()
    if about != description:
        return Verdict.Fail("GitHub's About description is %r, not Cargo.toml's %r" % (about, description))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass or last.read_at.date_iso != ctx.current_time.date_iso

def probe(ctx: ProbeContext) -> Verdict:
    manifest = ctx.read_file("Cargo.toml")
    if not manifest.is_ok:
        return Verdict.Fail("could not read Cargo.toml: " + manifest.error.message)
    repository = manifest_value(manifest.value, "repository")
    if repository == None or not repository.startswith(GITHUB):
        return Verdict.Fail("Cargo.toml names no GitHub repository")
    about = ctx.run_command(["gh", "api", "repos/" + repository[len(GITHUB):], "--jq", ".description"])
    if not about.is_ok:
        return Verdict.Unknown("couldn't ask GitHub with gh: " + about.error.message)
    if about.value.exit_code != 0:
        return Verdict.Unknown("gh couldn't read the repository (offline or not signed in?): " + about.value.standard_error.strip())
    return judge({"manifest": manifest.value, "about": about.value.standard_output})

MANIFEST = "[package]\nname = \"oughta\"\ndescription = \"A tool.\"\nrepository = \"https://github.com/o/oughta\"\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(judge, cases = [
            ({"manifest": MANIFEST, "about": "A tool.\n"}, Verdict.Pass),
            ({"manifest": MANIFEST.replace("\n", "\r\n"), "about": "A tool.\r\n"}, Verdict.Pass),
            # Another sentence, an empty About, or none to compare with.
            ({"manifest": MANIFEST, "about": "A test runner.\n"}, Verdict.Fail),
            ({"manifest": MANIFEST, "about": "A tool\n"}, Verdict.Fail),
            ({"manifest": MANIFEST, "about": "\n"}, Verdict.Fail),
            ({"manifest": MANIFEST.replace("description", "summary"), "about": "A tool.\n"}, Verdict.Fail),
        ])
    )
