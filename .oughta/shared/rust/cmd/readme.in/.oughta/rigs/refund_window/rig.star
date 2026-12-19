# The README's demo: this ought fails, with the reason the demo shows.

def cue(ctx: Context) -> bool:
    return True

def probe(ctx: Context) -> Verdict:
    return Verdict.Fail("a refund 31 days after delivery was accepted")

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
