# The README's demo: this ought fails, with the reason the demo shows.

def cue(ctx: CueContext) -> bool:
    return True

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Fail("a refund 31 days after delivery was accepted")

def main() -> Rig:
    return Rig().set_cue(cue).set_probe(probe)
