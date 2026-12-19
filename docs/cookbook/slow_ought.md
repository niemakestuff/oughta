# Cookbook: a slow ought, run separately

An ought whose probe takes minutes (here: every external link in the docs answers). Its cue fires only at night, and `.set_probe(..., timeout_in_ms = 1800000)` allows 30 minutes. Normal runs skip it instantly and show its last verdict; cron reads it at night. Parallel runs don't block each other, so the slow run and normal runs can overlap.

Runnable project: `examples/cookbook/slow_ought/`.

```text
cd examples/cookbook/slow_ought
oughta drill
oughta run external_links_answer --skip-cue -v
```

## The spec

```yaml
# oughts/docs.yaml
intent: The documentation stays usable.

external_links_answer:
  intent: Every URL listed in docs/links.txt answers with an HTTP status below 400, after redirects.
  when: nightly, between 00:00 and 06:00
```

## The rig

```python
# .oughta/rigs/external_links_answer/rig.star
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
```

## Running it

```text
# once after building or changing the rig: until it has a reading, normal runs count it as not passing
oughta run external_links_answer --skip-cue

# crontab: the slow ought at night; everything every 15 minutes in the daytime
30 2 * * * cd /srv/app && oughta run external_links_answer
*/15 6-23 * * * cd /srv/app && oughta run
```

A normal `oughta run` in the daytime shows:

```text
✓ PASS     external_links_answer  last reading 9h ago · cue skipped
```

## Notes

- Drill probes have a fixed 5-second limit, so a slow ought needs a drill probe for `oughta drill` and `oughta lock`.
- The cue keeps firing within the night window (00:00 to 06:00) while the last reading isn't `PASS`; outside it, it never fires, so a daytime run never waits for the slow probe. A full `oughta run` inside the window does read it: schedule normal runs outside the window, or give them targets that leave it out.
- A `run_command` call can set its own `timeout_in_ms` within the probe's remaining time: one hanging URL can't use up the whole 30 minutes.
- `oughta history external_links_answer --stats` shows how long the probe takes.
