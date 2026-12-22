---
name: feedback-farm
description: Run zero-context agents on pet projects that use oughta, watch how they use it, ask them for feedback, keep what's worth applying in BACKLOG.md and, in the second mode, implement it; repeat until a given end time. Use only when the user asks to run the feedback farm.
---

# Feedback farm

You are the orchestrator. Pet-project agents use oughta the way any agent would, with nothing but a project and "use oughta". You watch what they do, ask them for feedback, and keep what improves oughta.

It needs a harness that can start a fresh agent knowing only its prompt, choose its model, continue it later, and let you read what it did. The steps name Claude Code's tools (headless `claude -p` sessions, `--resume`, transcripts under `~/.claude/projects/`); with another harness, use its equivalents: a fresh session per project (a new chat, `codex exec`, a headless run), its session log or a transcript the agent writes, and resuming that session for feedback. If it can't show what the agent did, ask the agent to list every `oughta` command it ran with its output and every `oughta help` topic it read, but trust the folder over its account.

## Before starting

The user gives each of these; there are no defaults. Ask for every one that's missing, all in one question, before starting:
- **End time** (or date).
- **Mode:**
  1. **Feedback only:** each round ends with its findings in the backlog; nothing is fixed while the farm runs.
  2. **Feedback, then implement:** each round's findings are also implemented (step 10), so later rounds test the improved oughta.
- **oughta to test:** the latest release, installed as a user would, or main's build (`cargo build --release` here, then hand the agent the binary's path). Mode 2 needs main's build.
- **Usage cap:** the share of the 5-hour window the farm may use (check with `bash ~/.claude/check-usage.sh`).

## Each round

1. **Stop check.** Stop when it's past the end time, or when the last two rounds produced nothing new. When usage is over the cap, wait for the window to reset (a background wait, not a foreground sleep), then go on until the end time.
2. **Pick a project.** Unlike the last few rounds, and spread across every size: small and simple (one behavior), medium (several features, a few oughts per area), and big and complex (many components, dozens of oughts, decisions that later work must follow). Some rounds return to an earlier round's project with a fresh agent that changes it (a new feature, a refactor, a renamed ought, a changed requirement), since drift, review, renames and re-locking only show up there; keep that project's folder until its follow-up round is done. Rotate the kind: a Rust CLI, a Python library, a Node service, a shell tool, and projects that aren't code (a household's chores and groceries, a small company's compliance, a team's working agreements). Rotate the model too (haiku, sonnet, opus; never fable): weaker models find more friction.
3. **Set it up.** `mktemp -d` gives a fresh folder outside this repository; `git init` it. Nothing else. A follow-up round reuses the earlier project's folder, committed as the earlier agent left it.
4. **Spawn the agent.** Not with the Agent tool: an agent started that way from this repository gets its CLAUDE.md, so it isn't zero-context. Start it with `bash .agents/skills/feedback-farm/spawn.sh FOLDER MODEL PROMPT`, in the background, from this repository's root; the project's `.claude/settings.local.json` allows exactly that command. The script starts a headless session in the folder that loads no CLAUDE.md, memory, user settings, hooks, skills or connectors, can't start subagents, and edits files only inside the folder; it uses `claude` from PATH, or the binary the editor bundles. Before the first round, check isolation once with a cheap session (haiku) asking it to quote any instruction file in its context. The prompt is only:
   > Build <one or two sentences describing the project> in <folder>. Work only in that folder. Use oughta (https://github.com/niemakestuff/oughta) for it<, installed from <path> if main's build>.

   No other hints about oughta, its docs or this repository. One project at a time; two at most. Main's build reports the last release's version: record it as main at its commit.
5. **Keep asking.** Real projects grow request by request, so don't stop at the first: when the agent finishes, continue the same session (`bash .agents/skills/feedback-farm/spawn.sh FOLDER MODEL PROMPT SESSION`, SESSION being the `session_id` its first run printed) with 3 to 5 further requests, one at a time, each the way a human would ask it: a new feature, a changed requirement, something renamed or dropped, a bug report, a question about what's covered. Mix in one that contradicts an earlier decision. Each continuation is only the request; no hints about oughta.
6. **Watch.** When the last request is done, read its transcript (`~/.claude/projects/<the folder>/<session>.jsonl`) with targeted greps, never whole: every `oughta` command and its output, which `oughta help` topics it read and when, errors, retries, and workarounds it built (file locks, version files, generator scripts, hooks). Then check the folder: its `oughts/`, rigs and lock against `oughta help agents`, `help spec` and `help rig`. Note where it went wrong and where oughta let it, or failed to steer it.
7. **Ask for feedback.** Continue the same session once more: "Give feedback on oughta, following `oughta help feedback`, but reply here instead of opening an issue."
8. **Filter.** For each point, from the agent or from watching: check it against `oughta help search`, the docs, and BACKLOG.md (all sections).
   - Missing or wrong in oughta: keep it.
   - Already documented: keep it too, as a miss. The agent not finding it is the finding: record where it looked or what it was doing, where the answer is, and what would put the answer in its path (a link at that point, a line in an error message, a hint in the output it was reading).
   - Already in the backlog: count it there instead of adding a line: raise its `[seen N]`, and add this round's source.
   - Drop what has nothing to do with oughta (the agent's own bugs, its project's choices).
   - Then keep only what's worth applying (`AGENTS.md`, first bullet: improve without bloat). Verify a claimed bug before keeping it (reproduce it in a fresh temp folder). Drop what wouldn't clearly stop an agent going wrong, or costs more docs than it saves, or came from this repository's CLAUDE.md rather than oughta's docs. Decide a needed addition (a new argument, call or value) instead of parking it: keep it if it earns its place, drop it if not. Prefer one well-placed sentence, error hint or output line over a new page.
9. **Record.** Add each kept point to BACKLOG.md under Backlog, one line each, starting with `[seen 1]` and ending with its source: "(feedback farm: <project kind>, <model>, oughta <version>)"; mark misses "documented, missed:". The counts say what to fix first. When several items look like one cause (e.g. agents skipping the same part of the docs), add a line naming the suspected root cause and the items it explains. Commit locally: `docs(backlog): add feedback farm findings`. Never push, never open issues.
10. **Implement** (mode 2 only). Hand the round's kept items, and any whose count rose, to a building agent (the Agent tool is right here, since it works on this repository) in its own worktree beside this one: test-first as `AGENTS.md` says, small topic commits. Merge into main only when `cargo fmt --check`, clippy with `-D warnings` (host and the other systems' targets), the full `cargo test` and oughta's own run on the affected oughts pass, then remove the implemented lines from the backlog and rebuild main's binary, so the next round tests it. A pet-project round may run while the previous round's items are implemented.
11. **Clean up.** Delete the round's temp folder (the farm created it) unless a follow-up round will use it, then start the next round. Delete any kept folders when the farm ends.

## Rules

- Keep the machine at about half its capacity: at most two agents building at once (pet-project agents and implementers together), `CARGO_BUILD_JOBS=6`.
- In mode 1, don't fix anything while the farm runs; findings only go to the backlog.
- Never push, release or open issues.
- At the end, reply with the number of rounds run, of backlog items added and, in mode 2, of items implemented.
