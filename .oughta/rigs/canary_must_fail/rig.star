def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Fail("the canary always fails")

def main() -> Rig:
    return Rig().set_probe(probe)
