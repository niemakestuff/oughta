# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty. An answered question moves into the spec as an ought, then leaves this file.

## Now

- API design (`oughts/tool/rigs/api_design.yaml`, approved 2026-12-20), step 1: the naming and types-first rules as checks; `CueContext[T]` and `ProbeContext[T]` with `Context[T]` as their supertype; `create_ctx_for_rig` renamed to `create_context_for_rig`; every rig, example and doc migrated; the docs' "fixtures" called "sample data".

## Backlog

- API design, step 2: `SharedFixture`, `SharedFixtureContext` and `use_shared_fixture` (`shared_fixtures_created_once_per_run`). Then move this repository's `cargo test` rigs to one shared fixture of test outcomes, and measure a full self-run before and after.
- Delete every temporary and junk file from this work that isn't needed anymore (temp dirs, briefs, scripts, unused build dirs).
- Release a new version, then tell the user it's out.
- While waiting for the user: a bug hunt focused on security.

## Questions

None open.
