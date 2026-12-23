# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

- Audit finding 185 (`output_reaches_any_terminal`), skipped before the release: output on a terminal is only checked with TERM unset; the fix needs an `--env` step in `.oughta/shared/sandbox` and an env parameter for `run()` in `shared/sandbox.star`, which makes every ought drift, so do it with other shared changes
- The 138 minor findings of the pre-release audit `.oughta/audits/20261222T230415Z-534o.yaml`, left for after the release (findings 1-6, 8, 10-16, 18-23, 25-32, 35-41, 44-46, 49-51, 53-55, 64, 66-69, 72-75, 78-82, 86-89, 91-92, 95-96, 99, 101, 104-111, 116, 118-119, 122-124, 127-129, 131, 134-135, 137-140, 143-145, 148-151, 153-154, 156, 158-159, 161, 166, 168-173, 175-177, 179, 181-183, 187, 189, 191-192, 194-196, 198-202, 205, 207-212): mostly tests weaker than their intent on docs wording, intents to sharpen, and suggested children
## Later

- Feedback farm: count a planted bug only after showing it changes the subject's behavior (one of round A's didn't), hand bug planting to an isolated session so the orchestrator's context stays small, and run the audit step every round (it found what planted bugs couldn't).
- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
