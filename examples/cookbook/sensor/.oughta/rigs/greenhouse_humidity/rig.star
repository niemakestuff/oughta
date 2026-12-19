# greenhouse_humidity: asks the sensor hub over HTTP with curl.
# SENSOR_HUB is the hub's base URL, for example "http://greenhouse-hub.local".
# The hub answers GET /api/humidity with {"humidity": 71.5}, or {"humidity": null} when the sensor is offline.

LOW = 60
HIGH = 80

Reading = record(exit_code = int, output = str)

# The decision logic, shared by the probe and the drill probe.
def judge(reading: Reading) -> Verdict:
    if reading.exit_code != 0:
        return Verdict.Unknown("sensor hub unreachable (curl exit code %d): %s" % (reading.exit_code, reading.output.strip()))
    text = reading.output.strip()
    if not text.startswith("{"):
        return Verdict.Unknown("unexpected answer from the hub: " + text[:200])
    value = json.decode(text).get("humidity")
    if value == None:
        return Verdict.Unknown("the hub has no humidity reading: sensor offline")
    if value < LOW or value > HIGH:
        return Verdict.Fail("humidity is %s%%, allowed %d%% to %d%%" % (value, LOW, HIGH))
    return Verdict.Pass

# Every 15 minutes, and on every run while the last reading didn't pass.
def cue(ctx: CueContext) -> bool:
    last = ctx.previous_reading
    if last == None or last.verdict_kind != Verdict.Pass:
        return True
    return ctx.current_time.unix_time_in_ms - last.read_at.unix_time_in_ms >= 15 * 60 * 1000

def probe(ctx: ProbeContext, SENSOR_HUB: str) -> Verdict:
    result = ctx.run_command(["curl", "--silent", "--show-error", "--fail", "--max-time", "10", SENSOR_HUB + "/api/humidity"])
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)    # curl missing or timed out
    out = result.value
    return judge(Reading(exit_code = out.exit_code, output = out.standard_output + out.standard_error))

def drill_case(param: Reading) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 20000)
        .set_drill_probe(drill_case, cases = [
            (Reading(exit_code = 0, output = "{\"humidity\": 71.5}"), Verdict.Pass),
            (Reading(exit_code = 0, output = "{\"humidity\": 60}"), Verdict.Pass),
            (Reading(exit_code = 0, output = "{\"humidity\": 84.2}"), Verdict.Fail),
            (Reading(exit_code = 0, output = "{\"humidity\": 55}"), Verdict.Fail),
            (Reading(exit_code = 0, output = "{\"humidity\": null}"), Verdict.Unknown),
            (Reading(exit_code = 7, output = "curl: (7) Failed to connect to greenhouse-hub.local port 80"), Verdict.Unknown),
        ])
    )
