# Cookbook: an ought judged by a model

Some intents code can't judge: tone, wording, whether the docs match what the program does. Here a model judges the tone of a program's error messages: the probe runs a command that asks the model, reads its one-line answer and decides in Starlark. `oughta` doesn't require checks to be deterministic: it calls no AI model itself, but a rig may run any command. When the model can't answer, or its answer isn't in the asked format, the probe returns `UNKNOWN`, never `FAIL`.

Runnable project: `examples/cookbook/model_judge/`. The real probe needs `JUDGE` set to a command that asks a model, such as Claude Code's `claude`, installed and signed in. With `JUDGE` unset it gives `UNKNOWN`.

```text
cd examples/cookbook/model_judge
oughta drill
oughta run --skip-cue -v
```

## The spec

```yaml
# oughts/messages.yaml
intent: Users understand what went wrong and how to fix it.

error_messages_help:
  intent: Every error message in messages/errors.txt is calm, doesn't blame the user, and says what to do next.
  when: whenever messages/errors.txt changes
```

## The rubric

The prompt is a file in the rig folder, so editing it is drift, as editing the code is.

```text
# .oughta/rigs/error_messages_help/rubric.md
You review the error messages of a command-line program. They are below the line that starts
with "---", one message per line.

Every message must:

1. Be calm: no shouting, no alarming words such as "fatal" or "illegal".
2. Not blame the user: say what is wrong, not what the user did wrong.
3. Say what to do next.

Judge only these three rules. Answer with one line and nothing else:

PASS

if every message keeps all three rules, otherwise:

FAIL: <the first message that breaks a rule, and which rule>
```

## The rig

```python
# .oughta/rigs/error_messages_help/rig.star
# error_messages_help: a model judges what code can't, the tone of the error messages.
# JUDGE is the command that asks the model: any command that takes a prompt and prints the
# answer, for example `claude` (Claude Code). The rig names none: set JUDGE in the environment,
# or the probe is UNKNOWN. It's run as JUDGE --print --model MODEL PROMPT, the arguments `claude`
# takes: give another command its own.
# The rubric is rubric.md in this folder: editing it is drift, like editing this file.

MODEL = "claude-opus-5-5"    # exact: another model is another check
SUBJECT = "messages/errors.txt"
RUBRIC = ".oughta/rigs/error_messages_help/rubric.md"

# What the judge printed: its output on success, its errors and output otherwise.
Answer = record(exit_code = int, text = str)

# The decision logic, shared by the probe and the drill probe. The rubric asks for one line,
# PASS or FAIL: reason; the last line counts, and anything else is UNKNOWN, not FAIL.
def judge(answer: Answer) -> Verdict:
    if answer.exit_code != 0:
        return Verdict.Unknown("the judge failed (exit code %d): %s" % (answer.exit_code, answer.text.strip()[:200]))
    lines = [line.strip() for line in answer.text.splitlines() if line.strip()]
    if not lines:
        return Verdict.Unknown("the judge gave no answer")
    last = lines[-1]
    if last == "PASS":
        return Verdict.Pass
    if last.startswith("FAIL:") and last[len("FAIL:"):].strip():
        return Verdict.Fail(last[len("FAIL:"):].strip())
    return Verdict.Unknown("the judge's answer isn't PASS or FAIL: " + last[:200])

# Whenever messages/errors.txt changes, and on every run while the last verdict isn't PASS.
# The store holds the text the model last judged, so an unchanged file costs no model call.
def cue(ctx: CueContext[str]) -> bool:
    text = ctx.read_file(SUBJECT)
    state = text.value if text.is_ok else ""
    base = ctx.read_store()
    ctx.write_store(state)
    last = ctx.previous_reading
    if base == None or last == None or last.verdict_kind != Verdict.Pass:
        return True
    return base != state

def probe(ctx: ProbeContext, JUDGE: str = "") -> Verdict:
    if not JUDGE:
        return Verdict.Unknown("set JUDGE to the command that asks the model")
    rubric = ctx.read_file(RUBRIC)
    if not rubric.is_ok:
        return Verdict.Unknown(rubric.error.message)
    text = ctx.read_file(SUBJECT)
    if not text.is_ok:
        return Verdict.Unknown("can't read %s: %s" % (SUBJECT, text.error.message))
    prompt = rubric.value + "\n--- " + SUBJECT + "\n" + text.value
    result = ctx.run_command([JUDGE, "--print", "--model", MODEL, prompt], timeout_in_ms = 120000)
    if not result.is_ok:
        return Verdict.Unknown(result.error.message)    # JUDGE not found, or no answer in time
    out = result.value
    if out.exit_code == 0:
        return judge(Answer(exit_code = 0, text = out.standard_output))
    return judge(Answer(exit_code = out.exit_code, text = out.standard_error + out.standard_output))

def drill_case(param: Answer) -> Verdict:
    return judge(param)

def main() -> Rig:
    return (
        Rig()
        .set_cue(cue)
        .set_probe(probe, timeout_in_ms = 150000)
        .set_drill_probe(drill_case, cases = [
            (Answer(exit_code = 0, text = "PASS\n"), Verdict.Pass),
            (Answer(exit_code = 0, text = "Each message is calm and says what to do.\nPASS\n"), Verdict.Pass),
            (Answer(exit_code = 0, text = "FAIL: \"You entered an invalid date\" blames the user\n"), Verdict.Fail),
            (Answer(exit_code = 0, text = "FAIL:\n"), Verdict.Unknown),
            (Answer(exit_code = 0, text = "Mostly fine, but the second message is borderline.\n"), Verdict.Unknown),
            (Answer(exit_code = 0, text = ""), Verdict.Unknown),
            (Answer(exit_code = 1, text = "API Error: 529 overloaded\n"), Verdict.Unknown),
        ])
    )
```

## Notes

- The model is named exactly. An alias such as `opus` or `latest` can point at another model tomorrow, with no drift. Changing `MODEL` changes the rig, so the ought is `MODIFIED` until re-locked.
- The rubric asks for one fixed line, `PASS` or `FAIL: reason`, so every answer can be read. Only the last line counts; any other answer is `UNKNOWN`.
- Each reading is one model call, with its cost and time. The cue stores the text the model last judged and fires only when it changes, or while the last verdict isn't `PASS`.
- A model can answer differently on the same text. If the verdict flips without a change, make the rubric more concrete, with examples of what passes and what fails.
- The drill cases are model answers: they check the reading of the answer, for both verdicts and for answers that aren't clear, without calling the model.
- The prompt is one command-line argument. On Windows it can be at most about 32,000 characters, and a `.cmd` or `.bat` file can't receive its line breaks: the command can't start and the probe gives `UNKNOWN`. Use a program (an `.exe`), not a script such as the ones npm installs.
- The judge is any command that takes a prompt and prints an answer: a model's command line or an agent. The rig names no judge of its own: `JUDGE` has no default, and while it's unset the probe gives `UNKNOWN` saying to set it.
- The probe passes the arguments `claude` takes. Another command needs its own arguments in the probe. Keep the model and the rubric in the rig.
