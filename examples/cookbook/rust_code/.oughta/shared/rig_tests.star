# RIG_TESTS: one `cargo test --test rigs` per `oughta run`, for every rig. It records each test's
# outcome by its full name ("refund_window::day_30_can_be_refunded": "ok" or "FAILED"), the exit
# code and the output; each rig judges its own tests from it.

def run_rig_tests(ctx: SharedFixtureContext) -> dict[str, typing.Any]:
    result = ctx.run_command(["cargo", "test", "--test", "rigs"])
    if not result.is_ok:
        fail(result.error.message)
    output = result.value.standard_output + result.value.standard_error
    outcomes = {}
    for line in output.splitlines():
        if line.startswith("test ") and " ... " in line:
            name, _, outcome = line[len("test "):].partition(" ... ")
            outcomes[name] = outcome
    return {"exit_code": result.value.exit_code, "outcomes": outcomes, "output": output}

RIG_TESTS = SharedFixture(run_rig_tests, timeout_in_ms = 300000)
