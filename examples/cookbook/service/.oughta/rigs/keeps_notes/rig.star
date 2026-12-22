# keeps_notes: runs drive.py, next to this file, which starts the notes service, sends it the
# requests and prints what it saw as JSON. The driver is inside the hashing boundary, so editing it
# is drift. PYTHON names the interpreter: python3 unless set.

DRIVER = ".oughta/rigs/keeps_notes/drive.py"
NOTE = "buy milk"

Run = record(exit_code = int, stdout = str, stderr = str)

# The decision logic, shared by the probe and the drill probe.
def judge(run: Run) -> Verdict:
    text = run.stdout.strip()
    if run.exit_code != 0 or not text.startswith("{"):
        return Verdict.Unknown("the driver failed (exit code %d): %s" % (run.exit_code, (run.stderr + text).strip()[-300:]))
    seen = json.decode(text)
    if not seen["started"]:
        return Verdict.Unknown("the service didn't start: " + seen["error"])
    status, note_id = seen["created"]
    if status != 201:
        return Verdict.Fail("POST /notes answered %d %r, expected 201 and the note's id" % (status, note_id))
    status, body = seen["read"]
    if status != 200 or body != NOTE:
        return Verdict.Fail("GET /notes/%s answered %d %r, expected 200 %r" % (note_id, status, body, NOTE))
    status, body = seen["never_given"]
    if status != 404:
        return Verdict.Fail("GET /notes/999999, an id never given, answered %d %r, expected 404" % (status, body))
    return Verdict.Pass

def probe(ctx: ProbeContext, PYTHON: str = "python3") -> Verdict:
    result = ctx.run_command([PYTHON, "-B", DRIVER, NOTE], timeout_in_ms = 30000)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)    # no interpreter, or the driver timed out
    out = result.value
    return judge(Run(exit_code = out.exit_code, stdout = out.standard_output, stderr = out.standard_error))

def drill_case(param: Run) -> Verdict:
    return judge(param)

# What the driver prints, built by hand.
def seen(created: list, read: list, never_given: list) -> Run:
    return Run(exit_code = 0, stderr = "", stdout = json.encode(
        {"started": True, "created": created, "read": read, "never_given": never_given}))

def not_started(error: str) -> Run:
    return Run(exit_code = 0, stderr = "", stdout = json.encode({"started": False, "error": error}))

NOT_FOUND = [404, "not found"]

def main() -> Rig:
    return (
        Rig()
        .probe(probe, timeout_in_ms = 60000)
        .drill_probe(drill_case, cases = [
            (seen([201, "1"], [200, NOTE], NOT_FOUND), Verdict.Pass),
            (seen([500, "error"], NOT_FOUND, NOT_FOUND), Verdict.Fail),
            (seen([201, "1"], [200, "buy mil"], NOT_FOUND), Verdict.Fail),
            (seen([201, "1"], NOT_FOUND, NOT_FOUND), Verdict.Fail),
            (seen([201, "1"], [200, NOTE], [200, ""]), Verdict.Fail),
            (seen([0, "[WinError 10054] connection reset"], NOT_FOUND, NOT_FOUND), Verdict.Fail),
            (not_started("it exited with code 1 before listening: OSError: [Errno 98] Address in use"), Verdict.Unknown),
            (not_started("it didn't listen within 10 seconds"), Verdict.Unknown),
            (Run(exit_code = 1, stdout = "", stderr = "Traceback (most recent call last): ..."), Verdict.Unknown),
        ])
    )
