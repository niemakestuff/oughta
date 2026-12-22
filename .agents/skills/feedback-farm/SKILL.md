---
name: feedback-farm
description: Run zero-context agents on small pet projects that use oughta, watch how they use it, ask them for feedback, and add what's worth keeping to BACKLOG.md; repeat until a given end time. Use only when the user asks to run the feedback farm, with an end time.
---

# Feedback farm

You are the orchestrator. Pet-project agents use oughta the way any agent would, with nothing but a project and "use oughta". You watch what they do, ask them for feedback, and keep what improves oughta.

It needs a harness that can start a fresh agent knowing only its prompt, choose its model, continue it later, and let you read what it did. The steps name Claude Code's tools (headless `claude -p` sessions, `--resume`, transcripts under `~/.claude/projects/`); with another harness, use its equivalents: a fresh session per project (a new chat, `codex exec`, a headless run), its session log or a transcript the agent writes, and resuming that session for feedback. If it can't show what the agent did, ask the agent to list every `oughta` command it ran with its output and every `oughta help` topic it read, but trust the folder over its account.

## Before starting

The user gives an end time (or date). Ask for it if it's missing; that's the only question. Optional, defaults in brackets:
- oughta to test [the latest release, installed as a user would]: or main's build (`cargo build --release` here, then hand the agent the binary's path);
- usage cap [60% of the 5-hour window]: check with `bash ~/.claude/check-usage.sh`.

## Each round

1. **Stop check.** Stop when it's past the end time, or when the last two rounds produced nothing new. When usage is over the cap, wait for the window to reset (a background wait, not a foreground sleep), then go on until the end time.
2. **Pick a project.** Unlike the last few rounds, and spread across every size: small and simple (one behavior), medium (several features, a few oughts per area), and big and complex (many components, dozens of oughts, decisions that later work must follow). Some rounds return to an earlier round's project with a fresh agent that changes it (a new feature, a refactor, a renamed ought, a changed requirement), since drift, review, renames and re-locking only show up there; keep that project's folder until its follow-up round is done. Rotate the kind: a Rust CLI, a Python library, a Node service, a shell tool, and projects that aren't code (a household's chores and groceries, a small company's compliance, a team's working agreements). Rotate the model too (haiku, sonnet, opus; never fable): weaker models find more friction.
3. **Set it up.** `mktemp -d` gives a fresh folder outside this repository; `git init` it. Nothing else. A follow-up round reuses the earlier project's folder, committed as the earlier agent left it.
4. **Spawn the agent.** Not with the Agent tool: an agent started that way from this repository gets its CLAUDE.md, so it isn't zero-context. Start a headless session whose working directory is the temp folder (`claude -p PROMPT --model MODEL --output-format json`, in the background, run from the folder), with the chosen model; its permission settings are the user's call. The prompt is only:
   > Build <one or two sentences describing the project> in <folder>. Work only in that folder. Use oughta (https://github.com/niemakestuff/oughta) for it<, installed from <path> if main's build>.

   No other hints about oughta, its docs or this repository. One project at a time; two at most. Main's build reports the last release's version: record it as main at its commit.
5. **Watch.** When it finishes, read its transcript (`~/.claude/projects/<the folder>/<session>.jsonl`) with targeted greps, never whole: every `oughta` command and its output, which `oughta help` topics it read and when, errors, retries, and workarounds it built (file locks, version files, generator scripts, hooks). Then check the folder: its `oughts/`, rigs and lock against `oughta help agents`, `help spec` and `help rig`. Note where it went wrong and where oughta let it, or failed to steer it.
6. **Ask for feedback.** Continue the same session (`claude -p --resume SESSION`, from the folder): "Give feedback on oughta, following `oughta help feedback`, but reply here instead of opening an issue."
7. **Filter.** For each point, from the agent or from watching: check it against `oughta help search`, the docs, and BACKLOG.md (all sections).
   - Missing or wrong in oughta: keep it.
   - Already documented: keep it too, as a miss. The agent not finding it is the finding: record where it looked or what it was doing, where the answer is, and what would put the answer in its path (a link at that point, a line in an error message, a hint in the output it was reading).
   - Already in the backlog: count it there instead of adding a line: raise its `[seen N]`, and add this round's source.
   - Drop only what has nothing to do with oughta (the agent's own bugs, its project's choices).
8. **Record.** Add each kept point to BACKLOG.md under Backlog, one line each, starting with `[seen 1]` and ending with its source: "(feedback farm: <project kind>, <model>, oughta <version>)"; mark misses "documented, missed:". The counts say what to fix first. When several items look like one cause (e.g. agents skipping the same part of the docs), add a line naming the suspected root cause and the items it explains. Commit locally: `docs(backlog): add feedback farm findings`. Never push, never open issues.
9. **Clean up.** Delete the round's temp folder (the farm created it) unless a follow-up round will use it, then start the next round. Delete any kept folders when the farm ends.

## Rules

- Keep the machine at about half its capacity: at most two agents building at once, `CARGO_BUILD_JOBS=6`.
- Don't fix anything while the farm runs; findings only go to the backlog.
- At the end, reply with the number of rounds run and of backlog items added.
