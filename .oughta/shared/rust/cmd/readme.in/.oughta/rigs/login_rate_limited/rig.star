# The README's demo: this ought passes.

def cue(ctx: CueContext) -> bool:
    return True

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
