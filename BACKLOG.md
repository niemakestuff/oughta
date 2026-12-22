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
- **Rig code that hangs inside one call or crashes the process.** Four WIP oughts can't be met while rigs run in oughta's own process. `long_builtin_calls_stopped_at_the_limit` and `statementless_loops_stopped_at_the_limit`: starlark-rust has no hook inside a built-in call or a loop that runs no statement, so today E0421 stops the whole command 5 seconds after the limit. `rig_memory_exhaustion_never_crashes`: a failed allocation aborts the process; `("a" * 1000) * 2000000000` aborts even `oughta lock`, since Starlark works it out while compiling the `def`. `rig_deep_values_never_crash`: a stack overflow can't be caught; starlark-rust #289 is open, its `json.encode` is fixed on main but not released (0.14.3 is the newest), `str` and `repr` aren't fixed. Options:
  1. Read each ought, and load each rig, in a child `oughta` process. Meets all four: the child is killed at the limit, its memory is capped (Job Object, rlimit), and a crash costs one reading. Cost: a large rewrite of the runner, since shared fixtures, `create_context_for_rig`, stores and the process tracker live in one process today; a process start per reading.
  2. Leave a stuck reading's thread behind at its limit and report ERROR (timeout); with an allocator that parks a rig's thread whose allocation fails, one impossible allocation also becomes ERROR naming the last line. Meets the two timeout oughts and the one-allocation case. Cost: readings move to detached threads that own their data; a thread left behind keeps its CPU and memory until the run ends, which reverses `rig_typecheck_memory_bounded` (E0421 is there so the machine never runs out of memory); gradual exhaustion and deep values stay unsolved.
  3. Patch starlark-rust, upstream or in a fork until released: a deadline check in loops and comprehensions, a stack check in `repr`. Meets the statementless loop and deep values. Cost: a fork to keep in step and publish for crates.io; long built-ins and memory stay unsolved.
  4. Keep them WIP and wait on starlark-rust #288 and #289.
