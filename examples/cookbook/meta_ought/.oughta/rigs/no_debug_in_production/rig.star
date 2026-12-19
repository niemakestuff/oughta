# no_debug_in_production: reads the config file directly; no command needed.

CONFIG = "config/production.toml"

# The decision logic, shared by the probe, the drill probe and the meta-ought that loads this rig.
def judge(text: str) -> Verdict:
    for line in text.splitlines():
        setting = line.split("#")[0].replace(" ", "").replace("\t", "")
        if setting == "debug=true":
            return Verdict.Fail("%s turns on debug: %s" % (CONFIG, line.strip()))
    return Verdict.Pass

# The cue: the store holds the file's text as last seen.
def cue(ctx: CueContext[str]) -> bool:
    result = ctx.read_file(CONFIG)
    text = ""
    if result.is_ok:
        text = result.value
    before = ctx.read_store()
    ctx.write_store(text)
    last = ctx.previous_reading
    if before == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return text != before

def probe(ctx: ProbeContext[str]) -> Verdict:
    result = ctx.read_file(CONFIG)
    if not result.is_ok:
        if result.error.kind == "NotFound":
            return Verdict.Fail(CONFIG + " is missing")
        return Verdict.Unknown(result.error.message)
    return judge(result.value)

def drill_case(param: str) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(drill_case, cases = [
            ("[server]\nport = 8080\ndebug = false\n", Verdict.Pass),
            ("[server]\n# debug = true while testing\n", Verdict.Pass),
            ("[server]\nport = 8080\ndebug = true\n", Verdict.Fail),
            ("[server]\ndebug=true # temporary\n", Verdict.Fail),
        ])
    )
