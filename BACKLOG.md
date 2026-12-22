# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

- [seen 1] A drill case can only expect a verdict kind, so a `Fail` case whose sample has an unrelated mistake still gives DRILL PASS and the rule it was meant for goes untested: let an expected `Verdict.Fail("text")` (and `Unknown`, `Error`) require the actual reason to contain that text; a bare kind still matches any reason (feedback farm: bakery compliance records, opus, oughta main at ace2604)
- [seen 1] Rigs have `json` and `yaml.decode` but no CSV reader, so an agent wrote a quote-aware parser character by character: add `csv.decode(text)` returning a list of rows (lists of strings), quoting per RFC 4180 (feedback farm: bakery compliance records, opus, oughta main at ace2604)
- [seen 1] On an unlocked spec, `oughta drill` prints E0201 "Check it with its drill cases, then run: oughta lock NAME" on every row, which is what the agent just tried: in `drill`, the E0201 line should give the command that drills it (`oughta drill NAME --drift MISSING`), and the closing hint the one for the whole set (feedback farm: Node service, sonnet, oughta main at ace2604)
- [seen 1] No recipe for checking a long-running service (an HTTP server): start it on a free port with temporary data from a driver script in the rig folder or `.oughta/shared/`, wait for it to listen, send requests, stop it, report observations as JSON for a Starlark judge; UNKNOWN when it can't start. The agent searched for "http server" and "listening" and found nothing: add `cookbook/service` (feedback farm: Node service, sonnet, oughta main at ace2604)

## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
