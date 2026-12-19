# Cues and probes

Each concrete ought's rig has up to three functions, declared in its `main()`:

- **Cue:** decides whether to look now. Returns `True` or `False`; `False` means `SKIPPED`, and the last verdict stands. Required unless the ought's `when` is `always`. Fixed 1-second timeout. A cue that goes over is run once more after the rest of the run, on its own; only a second timeout makes the reading `ERROR` (E0420).
- **Probe:** looks and reports. Returns a `Verdict`: `Verdict.Pass`, `Verdict.Fail("reason")` or `Verdict.Unknown("reason")`. Required. Timeout `timeout_in_ms`, default 60000.
- **Drill probe:** the probe's decision logic run against mock inputs (`cases`), so `oughta drill` can check the rig anywhere, including CI. Optional, but needed in practice when the real probe is slow, manual or tied to one place.

Each gets its context as `ctx`: a cue a `CueContext`, a probe or drill probe a `ProbeContext`. A helper that both call takes a `Context`.

```python
# greenhouse_humidity: "Greenhouse humidity is between 60% and 80%." when: "every 15 minutes"
def judge(humidity: int) -> Verdict:
    if humidity < 60 or humidity > 80:
        return Verdict.Fail("humidity is %d%%, allowed 60%% to 80%%" % humidity)
    return Verdict.Pass

def due(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    if last == None or last.verdict_kind != Verdict.Pass:
        return True                                  # not passing: look on every run
    return ctx.current_time.unix_time_in_ms - last.read_at.unix_time_in_ms >= 15 * 60 * 1000

def measure(ctx: ProbeContext, SENSOR_HUB: str) -> Verdict:
    result = ctx.run_command(["curl", "--silent", "--fail", "--max-time", "5", SENSOR_HUB + "/humidity"])
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)
    if result.value.exit_code != 0:
        return Verdict.Unknown("sensor hub unreachable: curl exited with %d" % result.value.exit_code)
    return judge(int(result.value.standard_output.strip()))

def measure_case(ctx: ProbeContext, param: int) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(due)
        .set_probe(measure, timeout_in_ms = 10000)
        .set_drill_probe(measure_case, cases = [
            (70, Verdict.Pass),
            (59, Verdict.Fail),
            (81, Verdict.Fail),
        ])
    )
```

What this shows:

- The cue is fast and local: it reads the previous reading and the time. The network call is in the probe.
- The cue keeps firing while the last verdict isn't `PASS`, so a failure is re-checked on every run until it clears.
- The probe returns `UNKNOWN` when the sensor hub is offline: it couldn't tell, which isn't a failure of the greenhouse.
- `SENSOR_HUB` is an environment variable, injected because the probe declares it.
- `judge` is shared by the probe and the drill probe, so `DRILL PASS` says something about the real check.

## Verdicts

A reading gives `PASS`, `FAIL`, `UNKNOWN` or `ERROR`. `ERROR` can't be returned: it comes from a runtime error, `fail()`, a timeout or a wrong type. A drill gives `DRILL PASS`, `DRILL FAIL`, or `ERROR` if it couldn't run; drill results are never stored.

More: `oughta help rig` (building rigs), `oughta help contract` (the full interface).
