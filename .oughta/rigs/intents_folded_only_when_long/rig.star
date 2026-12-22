load("shared:changed.star", "changed")
# The same YAML files under oughts/ as that rig checks.
load("rig:oughts_separated_by_blank_lines", "spec_files")

# Characters per line: an intent that fits stays on one line; a longer one is folded (>).
LIMIT = 100

def indent_of(line: str) -> int:
    return len(line) - len(line.lstrip(" "))

def problems(files: dict[str, str]) -> list[str]:
    out = []
    for path in sorted(files.keys()):
        lines = files[path].replace("\r\n", "\n").split("\n")
        skip_until = -1
        for n in range(len(lines)):
            if n <= skip_until:
                continue
            line = lines[n].rstrip()
            stripped = line.strip()
            if not stripped.startswith("intent:"):
                continue
            indent = indent_of(line)
            value = stripped[len("intent:"):].strip()
            if not (value.startswith(">") or value.startswith("|")):
                if len(line) > LIMIT:
                    out.append("%s:%d: the intent line is %d characters; over %d, fold it: `intent: >`" % (path, n + 1, len(line), LIMIT))
                # A plain intent that goes on over more-indented lines is longer than one line.
                for m in range(n + 1, len(lines)):
                    body = lines[m].rstrip()
                    if body.strip() == "":
                        continue
                    if indent_of(body) > indent and not body.strip().startswith("#"):
                        out.append("%s:%d: the intent goes on over several lines; fold it: `intent: >`" % (path, n + 1))
                    break
                continue
            block = []
            last = n
            for m in range(n + 1, len(lines)):
                body = lines[m].rstrip()
                if body.strip() != "" and indent_of(body) <= indent:
                    break
                last = m
                block.append((m, body))
            skip_until = last
            if value.startswith("|"):
                continue
            words = " ".join([body.strip() for (_, body) in block if body.strip() != ""])
            one_line = indent + len("intent: ") + len(words)
            if one_line <= LIMIT and "" not in [body.strip() for (_, body) in block[:-1]]:
                out.append("%s:%d: the intent fits on one line (%d characters): write `intent: %s`" % (path, n + 1, one_line, words))
            for (m, body) in block:
                if len(body) > LIMIT:
                    out.append("%s:%d: this line of the intent is %d characters; wrap it at %d" % (path, m + 1, len(body), LIMIT))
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

LONG = "word " * 30

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(case, cases = [
            ({"oughts/a.yaml": "intent: Short and on one line.\nchecked: always\n"}, Verdict.Pass),
            ({"oughts/a.yaml": "intent: >\n  %s\n  %s\nchecked: always\n" % (LONG[:90].strip(), LONG[:60].strip())}, Verdict.Pass),
            ({"oughts/a.yaml": "intent: |\n  Meant\n  line breaks.\nchecked: always\n"}, Verdict.Pass),
            ({"oughts/a.yaml": "intent: %s\nchecked: always\n" % LONG.strip()}, Verdict.Fail),
            ({"oughts/a.yaml": "intent: >\n  Short enough for one line.\nchecked: always\n"}, Verdict.Fail),
            ({"oughts/a.yaml": "intent: >\n  %s\nchecked: always\n" % LONG.strip()}, Verdict.Fail),
            ({"oughts/a.yaml": "intent: A plain intent\n  that goes on.\nchecked: always\n"}, Verdict.Fail),
            ({"oughts/a.yaml": "intent: Top.\n\nchild:\n  intent: Child.\n  checked: always\n"}, Verdict.Pass),
        ])
    )
