# oughta

> Write what ought to be true. Check that it is.

oughta keeps a list of statements about your system, written in plain English, and a check for each one that tells whether it's true. It runs the checks when they're relevant, records the results, and tells you when a check no longer matches its statement.

Checks are written in Starlark, a small Python-like language that oughta runs itself. They can check anything a command can reach: code, files, services, hardware. They're usually written by agents.

## Features

- Statements are plain text in YAML files.
- Checks are small Starlark programs run by oughta itself: nothing else to install.
- Changing a statement or its check is detected until the change is accepted.
- A single binary for Linux, macOS and Windows. No config file.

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
✓ PASS   backups_fresh   0.2s
```

## Install

```text
cargo install oughta
```

## Quickstart

1. In your project, run `oughta init`. It creates `oughts/` (the statements) and `.oughta/` (the checks and their results), and adds a short section to `AGENTS.md` so your agent knows the project uses oughta.
2. Ask your agent for something, for example "make sure backups are fresh". It records the requirement in `oughts/`, tells you what it recorded, builds the check, sees it fail, then makes it pass.
3. Run `oughta run` yourself, or from cron, a git hook or CI. It exits 0 only when everything that counts is verified.

The precise terms (ought, rig, cue, probe) are in `oughta help guide/glossary`. Agents start with `oughta help agents`.

## License

MIT or Apache-2.0, at your option.
