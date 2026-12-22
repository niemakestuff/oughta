load("shared:changed.star", "changed")

FIELDS = ["intent", "checked", "wip"]

def spec_files(ctx: Context) -> dict[str, str] | str:
    """Every YAML file under oughts/, git-ignored ones too (the spec reads them), or why it couldn't
    tell."""
    listed = ctx.run_command(["git", "ls-files", "--cached", "--others", "--", "oughts"])
    if not listed.is_ok:
        return listed.error.message
    if listed.value.exit_code != 0:
        return "git ls-files failed: " + listed.value.standard_error.strip()
    files = {}
    for path in listed.value.standard_output.splitlines():
        if not path.endswith(".yaml"):
            continue
        text = ctx.read_file(path)
        if text.is_ok:
            files[path] = text.value
        elif text.error.kind != "NotFound":
            return "could not read %s: %s" % (path, text.error.message)
        # NotFound: tracked by git but deleted in the working tree, so not in the spec.
    return files

def indent_of(line: str) -> int:
    return len(line) - len(line.lstrip(" "))

def problems(files: dict[str, str]) -> list[str]:
    out = []
    for path in sorted(files.keys()):
        lines = files[path].replace("\r\n", "\n").split("\n")
        block_indent = -1
        for n in range(len(lines)):
            line = lines[n]
            stripped = line.strip()
            if block_indent >= 0:
                if stripped == "" or indent_of(line) > block_indent:
                    continue
                block_indent = -1
            if stripped == "" or stripped.startswith("#"):
                continue
            colon = stripped.find(":")
            if colon <= 0:
                continue
            key = stripped[:colon]
            value = stripped[colon + 1:].strip()
            if value.startswith(">") or value.startswith("|"):
                block_indent = indent_of(line)
                continue
            if key in FIELDS or not (value == "" or value.startswith("#")):
                continue
            above = ""
            for m in range(n - 1, -1, -1):
                if not lines[m].strip().startswith("#"):
                    above = lines[m].strip()
                    break
            if n > 0 and above != "":
                out.append("%s:%d: put a blank line above `%s`" % (path, n + 1, key))
    return out

def judge(files: dict[str, str]) -> Verdict:
    found = problems(files)
    if len(found) > 0:
        return Verdict.Fail("\n".join(found))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, ["oughts"])

def probe(ctx: ProbeContext) -> Verdict:
    files = spec_files(ctx)
    if type(files) == "string":
        return Verdict.Unknown(files)
    return judge(files)

def case(param: dict[str, str]) -> Verdict:
    return judge(param)

GOOD = """intent: Top.

first:
  intent: First.
  checked: always

# A comment above an ought is fine.
second:
  intent: >
    A folded intent

    with a blank line inside.
  checked: always

group:
  intent: Group.

  child:
    intent: Child.
    checked: always
"""

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(case, cases = [
            ({"oughts/a.yaml": GOOD}, Verdict.Pass),
            ({"oughts/a.yaml": GOOD.replace("  checked: always\n\n# A comment", "  checked: always\n# A comment")}, Verdict.Fail),
            ({"oughts/a.yaml": "intent: Top.\nfirst:\n  intent: First.\n  checked: always\n"}, Verdict.Fail),
            ({"oughts/a.yaml": GOOD.replace("Group.\n\n  child", "Group.\n  child")}, Verdict.Fail),
            ({"oughts/a.yaml": GOOD.replace("\n", "\r\n")}, Verdict.Pass),
        ])
    )
