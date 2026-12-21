# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

- CI version follows the project: built (bcce309). The workflow reads oughta's version from package-lock.json or uv.lock at CI time, else the pinned one; run, drill, status, lock and history warn when CI would run another version. Only GitHub can check the step on macOS (BSD awk, bash 3.2) and the Windows install line: checked when a project's CI first runs it.
- Faster workflows: done (each native test runs once in CI, the crate is smoke-tested on Linux only, licenses generated at once, actions on Node 24, a watcher reruns jobs GitHub leaves without a runner, here and in the workflow init writes). Thin LTO measured and kept off: 29% faster builds, 15% bigger binary. The next release checks the parallel license step.

## Backlog

Nothing.

## Later

- Improve the README.

## Questions

None open.
