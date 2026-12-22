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

- The glossary's lock is `.oughta/oughta.lock`, but the spec and the code also call `.oughta/run.lock` "the project lock" and `state/.lock` "the ought lock" (`oughts/tool/drift/state_files.yaml`, `oughts/tool/running/concurrency.yaml`, `status_and_history_take_no_locks`). The docs now name those files instead. Rename them in the spec and code too (and the ought `status_and_history_take_no_locks`), or add a glossary term for them?
