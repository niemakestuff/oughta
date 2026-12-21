# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

- Faster workflows: each native test runs once in CI, the crate is smoke-tested on Linux only, and the six license files are generated at once (b3c12a6). CI checks it; the next release checks the license step. Every action is on its Node 24 release. Still measuring whether thin LTO is worth it.

## Backlog

- The generated CI workflow pins the oughta that wrote it, so upgrading oughta locally leaves CI on the old version. Proposed: with oughta as a dev dependency, the workflow runs it through the project (npm ci + npx, uv run), so the lockfile sets both; installed globally, every command notes when the workflow pins another version and points at oughta init. Waiting for the user's choice (Questions).

## Later

- Improve the README.

## Questions

- CI version vs local version: both parts (dev dependency workflow + mismatch note), or only one?
