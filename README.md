# oughta

> Write what ought to be true. Check that it is.

**Work in progress:** oughta is new. The spec format, commands and output may still change before 1.0.

oughta sits above everything else in a project: it states what ought to hold, in plain language, from high-level requirements down to concrete rules. Each concrete statement has a check that runs against code, a document, or anything else a program can look at.

oughta runs the checks when they're relevant, records the results, and tells you when a check no longer matches its statement. Checks are written in Starlark, a small Python-like language that oughta runs itself. They're usually written by AI agents.

## Example

```yaml
# oughts/infra/servers.yaml
intent: The production server is healthy and recoverable.

backups_fresh:
  intent: The newest backup in /mnt/backup is under 26 hours old and not empty.
  when: once a day, in the morning
```

```text
$ oughta run
✓ PASS     backups_fresh  0.2s

1 passed · 0.2s total
```

## Features

- Statements are plain text in YAML files.
- Checks are small Starlark programs run by oughta itself: nothing else to install.
- Changing a statement or its check is detected until the change is accepted.
- A single binary for Linux, macOS and Windows. No config file.

## Install

Any of these installs the same binary, built from the same source and version:

```text
cargo install oughta            # or: cargo binstall oughta
npm install -g oughta           # or: npx oughta
pip install oughta              # or: uv tool install oughta, uvx oughta
```

Or download a release from GitHub: shell and PowerShell installers, or the archives for Linux (x64, arm64), macOS (x64, arm64) and Windows (x64, arm64).

## Quickstart

1. In your project, run `oughta init`. It creates `oughts/` (the statements) and `.oughta/` (the checks and their results), and adds a short section to `AGENTS.md` so your agent knows the project uses oughta.
2. Ask your agent for something, for example "make sure backups are fresh". It records the requirement in `oughts/`, tells you what it recorded, builds the check, sees it fail, then makes it pass.
3. Run `oughta run` yourself, or from cron, a git hook or CI. It exits 0 only when everything that counts is verified.

The precise terms (ought, rig, cue, probe) are in `oughta help guide/glossary`. Agents start with `oughta help agents`.

## Links

- `oughta help`: everything the tool explains about itself, offline. Agents start with `oughta help agents`.
- Issues and feedback: https://github.com/niemakestuff/oughta/issues

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
