# Changelog

All notable changes to this project are documented here. This file is maintained by release-plz from Conventional Commits.

## [0.1.0] - 2026-12-18

The first release: a test runner where each test is a plain-English statement and a small program
that checks it.

- `oughta init`, `status`, `run`, `drill`, `lock` and `history`, and the docs built into `oughta help`.
- Statements (oughts) in YAML under `oughts/`, checks (rigs) in Starlark under `.oughta/rigs/`, run
  by oughta itself on Linux, macOS and Windows.
- Drift detection: a changed statement or check is reported until `oughta lock` accepts it.
- Audit logs in `.oughta/audits/`, validated by every command.
- Installs with cargo, npm and pip, all from the same binaries.
