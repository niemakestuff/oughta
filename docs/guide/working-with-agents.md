# Working with agents

`oughta` is used by agents. The human asks for things in plain words ("add CSV export", "make sure backups are fresh") without mentioning the tool; the agent does the rest.

## How agents find it

`oughta init` adds a short section to `AGENTS.md`, between the lines `<!-- oughta:start -->` and `<!-- oughta:end -->`, telling agents to run `oughta help agents` first. Re-running `oughta init` offers to update that section when it's out of date (`oughta init --agents-md yes` updates it without asking); text outside the markers is never touched. Agents that read another file need it pointed at `AGENTS.md`: `CLAUDE.md`, for example, can import it with the line `@AGENTS.md`. `oughta init` replaces `AGENTS.md` rather than writing into it, so a symlink to it sees the update but a hard link keeps the old text.

Everything else an agent needs is in `oughta help`, built into the binary, so it always matches the installed version. `oughta` ships no agent skills or other agent-specific files.

## What the agent does

For every request, test-first:

1. Records the request as oughts in `oughts/`, and tells the human the requirements in plain words.
2. Builds each ought's rig, shows it can fail, and locks it.
3. Changes the subject until the oughts pass.

`oughta lock` prints every requirement change (added, changed, deactivated, renamed, removed), which the agent relays.

## What the tool enforces

The agent isn't trusted to follow rules the tool can check:

- A rig whose drill cases don't all get their expected kind can't be locked.
- A changed intent, checked or rig is drift until re-locked, and drift fails every run.
- `oughta run` and `oughta drill` exit 0 only when everything that counts is `PASS` or `DRILL PASS`. No flag relaxes this.

What can't be enforced (probes that really match their intent, honest `UNKNOWN`, cues that don't miss cases, drill probes that exercise the same logic as the real probe) is checked by audits, run by an agent that didn't build the rigs (`oughta help audit`), and by meta-oughts such as "every probe is shown to fail against a mutated copy". Rigs' `state/` folders and audit logs aren't hashed: hand-editing them is caught only by CI, which starts with no state, and by audits. Following `AGENTS.md` at all, and relaying the lock summary, rest on the agent.

## What the human does

Run `oughta init` once. Read `oughts/` or `oughta status` to see what the system is meant to do and what holds. Edit `oughts/` if a requirement is wrong; an agent then rebuilds the rig. Review the requirements, and the subject if you like, rather than the rigs: rigs are often longer than the code they check, and drills, the lock and audits cover them; ask an agent for an audit at any time, for example before a release. Don't edit `.oughta/`: hand edits show up as `MODIFIED`.

When `oughta` misbehaves, agents draft a report for `oughta`'s own repository and ask the human before sending it (`oughta help feedback`).
