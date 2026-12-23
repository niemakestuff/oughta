load("shared:changed.star", "changed")

LINE = "* text=auto eol=lf"

def judge(param: dict[str, str]) -> Verdict:
    """param: `attributes`, the text of .gitattributes, and `eol`, the output of git ls-files --eol."""
    lines = [l.strip() for l in param["attributes"].replace("\r\n", "\n").split("\n")]
    if LINE not in lines:
        return Verdict.Fail(".gitattributes has no line `%s`" % LINE)
    crlf = []
    overridden = []
    for line in param["eol"].splitlines():
        fields = line.split()
        if len(fields) == 0:
            continue
        path = line.split("\t")[-1]
        if fields[0] in ["i/crlf", "i/mixed"]:
            crlf.append(path)
        # A later line of .gitattributes (`*.cmd eol=crlf`, `*.md -text`) can still check a text
        # file out without LF.
        attr = line.split("attr/", 1)[1].split("\t")[0] if "attr/" in line else ""
        if fields[0] in ["i/lf", "i/crlf", "i/mixed"] and "eol=lf" not in attr.split(" "):
            overridden.append(path)
    if len(crlf) > 0:
        return Verdict.Fail("stored with CRLF: " + ", ".join(crlf))
    if len(overridden) > 0:
        return Verdict.Fail("not checked out with LF: " + ", ".join(overridden))
    return Verdict.Pass

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, [])

def probe(ctx: ProbeContext) -> Verdict:
    eol = ctx.run_command(["git", "ls-files", "--eol"])
    if not eol.is_ok:
        return Verdict.Unknown(eol.error.message)
    if eol.value.exit_code != 0:
        return Verdict.Unknown("git ls-files failed: " + eol.value.standard_error.strip())
    attributes = ctx.read_file(".gitattributes")
    text = attributes.value if attributes.is_ok else ""
    return judge({"attributes": text, "eol": eol.value.standard_output})

LF = "i/lf    w/lf    attr/text=auto eol=lf \tsrc/main.rs\n"

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe)
        .drill_probe(judge, cases = [
            ({"attributes": LINE + "\n", "eol": LF}, Verdict.Pass),
            ({"attributes": "# LF\r\n" + LINE + "\r\n", "eol": LF}, Verdict.Pass),
            ({"attributes": "", "eol": LF}, Verdict.Fail),
            ({"attributes": "* text=auto\n", "eol": LF}, Verdict.Fail),
            ({"attributes": LINE + "\n", "eol": LF + "i/crlf  w/crlf  attr/text=auto eol=lf \tdocs/a.md\n"}, Verdict.Fail),
            ({"attributes": LINE + "\n", "eol": "i/mixed w/mixed attr/                 \tx.txt\n"}, Verdict.Fail),
            ({"attributes": LINE + "\n*.cmd text eol=crlf\n", "eol": LF + "i/lf    w/lf    attr/text eol=crlf    \tx.cmd\n"}, Verdict.Fail),
            ({"attributes": LINE + "\n*.md -text\n", "eol": LF + "i/lf    w/lf    attr/-text            \tx.md\n"}, Verdict.Fail),
            ({"attributes": LINE + "\n", "eol": LF + "i/none  w/none  attr/text=auto eol=lf \t.gitkeep\ni/-text w/-text attr/text=auto eol=lf \tlogo.png\n"}, Verdict.Pass),
        ])
    )
