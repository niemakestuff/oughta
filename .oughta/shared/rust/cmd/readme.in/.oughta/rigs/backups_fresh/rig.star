# The README's example, run against a fixture: the newest backup is a file in backup/.

def judge(age_hours: int, size: int) -> Verdict:
    if size == 0:
        return Verdict.Fail("the newest backup is empty")
    if age_hours >= 26:
        return Verdict.Fail("the newest backup is %d hours old" % age_hours)
    return Verdict.Pass

def cue(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass or last.read_at.date_iso != ctx.current_time.date_iso

def probe(ctx: ProbeContext) -> Verdict:
    r = ctx.read_file("backup/latest.txt")
    if not r.is_ok:
        return Verdict.Unknown(r.error.message)
    return judge(0, len(r.value))

def case(ctx: ProbeContext, param: list[int]) -> Verdict:
    return judge(param[0], param[1])

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe)
        .set_drill_probe(case, cases = [([2, 100], Verdict.Pass), ([30, 100], Verdict.Fail), ([2, 0], Verdict.Fail)])
    )
