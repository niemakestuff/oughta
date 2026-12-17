def probe(ctx: Context) -> Verdict:
    return Verdict.Fail("the canary always fails")

def main() -> Rig:
    return Rig().probe(probe)
