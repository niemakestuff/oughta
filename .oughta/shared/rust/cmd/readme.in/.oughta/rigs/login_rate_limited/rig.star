# The README's demo: this ought passes.

def cue(ctx: Context) -> bool:
    return True

def probe(ctx: Context) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
