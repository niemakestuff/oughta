# Triage

How to investigate a `FAIL`, `ERROR` or `UNKNOWN`, and decide whether the subject or the rig is wrong. Report what you find. Never quietly change a rig to make it pass.

## Gather the evidence

1. Read the ought: `oughta status NAME -v` shows its drift, last verdict, intent and checked.
2. Take a fresh reading, with output:

   ```text
   oughta run NAME --skip-cue -v
   ```

   `-v` shows the rig's `print()` output and cue times. The reason of a `FAIL` or `UNKNOWN` is always shown.
3. Read the stored files of the last reading, in `.oughta/rigs/NAME/state/`:
   - `last.output`: the captured `print()` output.
   - `last.json`: verdict, reason, time, the hashes it was taken under, and `history_length`, the length in bytes of `history.jsonl` with this reading's line. When the file has another length the next reading starts on a new line, so a line cut by a crash or an edit loses only itself.
4. Read past readings:

   ```text
   oughta history NAME -n 50
   oughta history NAME --stats
   ```

   A verdict that flips between readings with no change points to the environment or a race; a steady change in probe time points to the subject or the machine.
5. Read the rig, `.oughta/rigs/NAME/rig.star`, next to the intent.

## By verdict

**`FAIL`**: the probe looked and the intent is false, according to the rig. Compare the reason with the intent:
- The subject breaks the intent: the subject is wrong. Fix the subject (green step of `oughta help rig`), or report to the human.
- The probe checks something the intent doesn't say, or checks it more strictly: the rig is wrong. Report it.

**`UNKNOWN`**: the probe couldn't tell (sensor offline, network down, tool missing). Fix the cause in the environment and run again. If the probe returns `UNKNOWN` where it could have decided, the rig is wrong. Report it.

**`ERROR`**: the rig didn't finish. Causes:
- A runtime error or `fail()` in the rig: the message names the location.
- Reading `.value` of an `Err` result, or `.error` of an `Ok`: check `.is_ok` first.
- A timeout: cues have 1 second, probes their `timeout_in_ms` (default 60000), drills 5 seconds per ought. Move slow work from the cue into the probe, or raise the probe's `timeout_in_ms`.
- A required environment variable that isn't set: the message names it. Set it where `oughta` is invoked (cron, CI, shell).
- `boundary modified during the run`: something changed `oughts/`, the lock, or a rig, `shared/` or audit file while `oughta` ran. Find what wrote there; a probe must only look. A Python probe writes `__pycache__` next to what it imports: run it with `python -B`.

## Not a verdict

- **Drift** (`MISSING`, `STALE`, `MODIFIED`, `BROKEN`, a WIP ought still in the lock, `ORPHAN`): the ought wasn't read. Follow `oughta help rig`.
- **`no reading under the current rig`**: the cue said not now and there is no verdict under the current intent, `checked` and rig. Run `oughta run NAME --skip-cue`.
- **`being read by another run`**: another invocation holds this ought. Its last verdict is shown. Wait for that run, then read again.
- **`DRILL FAIL`**: a drill case got the wrong kind. The output lists the case and what it got. Either the decision logic or the case is wrong; compare both with the intent.

## Deciding who is wrong

| Finding | Action |
|---|---|
| The subject breaks the intent | Fix the subject, or report to the human if it's not your task. |
| The rig checks less, more or something else than the intent | Report it. Fixing the rig makes it `MODIFIED`; drill and lock it again (`oughta help rig`). The lock summary lists it as "rig changed, intent unchanged"; relay that. |
| The intent is ambiguous or no longer what the human wants | Report it to the human. Changing the intent is a requirement change: it goes through the spec and the full cycle. |
| The environment (a tool missing, a variable unset, a host down) | Report what's missing and where. |

Never edit `state/`, the lock or an intent to make a reading pass.
