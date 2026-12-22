# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

Nothing.

## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

- Audit logs still name the hash of `checked` `when_hash`: they're append-only, and this repository's own logs in `.oughta/audits/` can't be rewritten, so renaming it to `checked_hash` would make every command refuse them (E0601). Keep the name, or rename it and decide what happens to existing logs?
