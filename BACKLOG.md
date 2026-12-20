# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

- The init feedback (in Backlog below), being built.
- Default to a per-project dev dependency, so the project pins oughta's version (user, 2026-12-20): README and `oughta help` install instructions lead with `npm install --save-dev oughta` / `uv add --dev oughta`, global install as the option; agents run it through the project (`npx oughta`, `uv run oughta`); Rust-only projects pin with `cargo install oughta --version X --locked`. Ought first.
- After the init fixes and the dev dependency default: release a new version (the user asked, 2026-12-20) so the user can test them.

## Backlog

User feedback from testing on a real project (2026-12-20), all about `oughta init`:
- "Created ..." lines name the file only, with no explanation after it.
- The AGENTS.md question says the section is recommended.
- The hint for agents that read another file: Claude Code doesn't need a symlink, since CLAUDE.md can import AGENTS.md.
- The CI question is confusing ("[github/none, default none]"): make it clear, and GitHub CI the default.
- "Existing tests or docs? Ask your agent to move them into oughta." is easy to miss: a blank line before it, and a color.


## Later

- Improve the README.

## Questions

None open.
