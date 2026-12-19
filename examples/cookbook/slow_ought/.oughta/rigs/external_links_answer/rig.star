# external_links_answer: a slow ought. Its cue fires only at night, so normal runs skip it instantly
# and show its last verdict; cron runs it at night with `oughta run external_links_answer`.
# Its probe may take up to 30 minutes.

LINKS = "docs/links.txt"

def urls(text: str) -> list[str]:
    found = []
    for line in text.splitlines():
        entry = line.strip()
        if entry and not entry.startswith("#"):
            found.append(entry)
    return found

# The decision logic, shared by the probe and the drill probe.
# statuses: URL -> HTTP status as curl prints it ("000" when nothing answered).
def judge(statuses: dict[str, str]) -> Verdict:
    if not statuses:
        return Verdict.Fail(LINKS + " lists no URL")
    broken = []
    unreachable = 0
    for url in sorted(statuses):
        status = statuses[url]
        if status == "000":
            unreachable += 1
        if not status.isdigit() or int(status) >= 400 or status == "000":
            broken.append("%s (%s)" % (url, status))
    if unreachable == len(statuses):
        return Verdict.Unknown("no URL answered: network down?")
    if broken:
        return Verdict.Fail("broken: " + ", ".join(broken))
    return Verdict.Pass

# Nightly: from 00:00 to 06:00, once per night, and on every run in that window while not passing.
def cue(ctx: CueContext) -> bool:
    now = ctx.current_time
    if now.hour_of_day >= 6:
        return False
    last = ctx.previous_reading
    return last == None or last.verdict_kind != Verdict.Pass or last.read_at.date_iso != now.date_iso

def probe(ctx: ProbeContext) -> Verdict:
    listed = ctx.read_file(LINKS)
    if not listed.is_ok:
        return Verdict.Fail("can't read %s: %s" % (LINKS, listed.error.message))
    statuses = {}
    for url in urls(listed.value):
        result = ctx.run_command(
            ["curl", "--silent", "--head", "--location", "--max-time", "60", "--write-out", "%{http_code}", url],
            timeout_in_ms = 70000,
        )
        if not result.is_ok:
            return Verdict.Unknown(result.error.message)
        # --head prints the headers first; the status code is the last line.
        statuses[url] = (result.value.standard_output.strip().splitlines() or ["000"])[-1].strip()
    return judge(statuses)

def drill_case(param: dict[str, str]) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 1800000)
        .set_drill_probe(drill_case, cases = [
            ({"https://example.com/": "200", "https://example.org/old": "301"}, Verdict.Pass),
            ({"https://example.com/": "200", "https://example.com/gone": "404"}, Verdict.Fail),
            ({"https://example.com/": "200", "https://nosuchhost.example/": "000"}, Verdict.Fail),
            ({"https://example.com/": "000", "https://example.org/": "000"}, Verdict.Unknown),
            ({}, Verdict.Fail),
        ])
    )
