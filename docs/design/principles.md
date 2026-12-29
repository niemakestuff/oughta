# Design note: principles

**What `oughta` is for.** One place to declare everything that ought to be true about a system (code, machines, services, the physical world through sensors) and to check that it is. The spec in `oughts/` is the source of truth for the system's intended behavior. Rigs are disposable: they can always be rebuilt from their oughts.

**Who uses it.** Agents, not people. A human asks their agent for something ("add CSV export", "make sure backups are fresh") without mentioning the tool. The agent records the request as oughts, tells the human the requirements in plain words, builds each rig, sees it fail, then changes the subject until it passes. `oughta` runs cues and probes, records readings, detects drift between the spec and the rigs, and refuses shortcuts. The only command a human needs to run is `oughta init`; humans can read or edit `oughts/` and look into `.oughta/`, but never need to.

## Principles

0. **Keep it simple. This outranks every other principle.** `oughta` is a small tool with a small idea: prose intents, small programs that check them, a lock that links the two. Its design and its interface stay that small.
1. **Rigs are small Starlark programs, run by `oughta` itself.** Nothing needs to be installed, and anything a command can reach can be checked. No DSL, no built-in probe types (`oughta help design/no-dsl`, `oughta help design/why-starlark`).
2. **The spec is prose only.** No rig logic in the spec, whoever writes it.
3. **The tool doesn't schedule** (`oughta help design/no-scheduler`).
4. **The tool doesn't call agents.** It's agent-agnostic: it tells agents what needs doing and detects what changed.
5. **Never silently trust a stale rig.** If an ought or its rig changed since it was locked, no reading is taken as if nothing happened.
6. **Enforce, don't rely on discipline.** Agents do the work and nobody watches every step, so every rule the tool can check, it checks. Instructions in `oughta help` are the fallback, not the mechanism. What can't be checked by the tool is checked by audits and meta-oughts (`oughta help guide/working-with-agents`).
7. **Strict, with no escape hatches.** No lenient modes, no override flags, no "warn instead of fail". When something isn't verified, it fails, and the error says how to fix it. The only ways to set something aside are visible ones: mark it `wip`, delete the ought, or leave it drifting, which fails every run.
8. **A low-level tool.** `oughta` is something higher-level tools and apps can build on, the way GitHub builds on git. Persistence across machines, scheduling, serving and dashboards belong to whatever is built on top. Building on it is possible because of how it's made (a CLI, JSON output, plain files), not offered as a feature.
9. **Fast, without rushing.** A request with `oughta` takes as little time as it can without lowering quality or skipping steps. Every step it adds (writing oughts, drilling, locking, running) has to raise what gets checked, and nothing is hurried to save time. Expensive steps, such as an audit, are for now and then, not every request.

## Simplicity

- **Every concept can be explained in one sentence** to someone who has never seen the tool. If it needs a paragraph, it's redesigned or dropped.
- **Fewer things over more options.** One command with one clear job beats a command with modes. One default beats a flag. No flag is added for a case that a script, an ought or an existing command already covers.
- **Removing over adding.** When a problem comes up, the first question is whether something can be taken away.
- **Other tools' problems stay theirs.** Scheduling, dependency management, benchmarking, sandboxing and documentation hosting belong to tools built for them. `oughta` draws a boundary and states it, as with the hashing boundary (`oughta help design/hashing-boundary`).
- **No configuration file.** If something seems to need configuration, the design is wrong. A rig's settings, such as its probe timeout, are arguments of the `Rig` its `main()` returns: part of that rig, not project configuration.
- **Errors explain, defaults decide.** The user rarely chooses anything: the tool does the obvious thing and says what to do when it can't.

## One behavior everywhere

There's no lenient local mode and no CI mode. An agent reads exit 0 as "done", so exit 0 means everything that counts is verified, wherever `oughta` runs. `UNKNOWN` fails too, because "couldn't check" isn't "verified". `--drift` lets an agent read half-finished work (`--drift MISSING` in the red step), but drift still sets the exit code: a `MISSING` ought that passes still exits 1.

`UNKNOWN` is a verdict of its own because outside code, "I can't tell right now" is common (a sensor offline, a network down) and must not look like a failure, nor like a pass.

## Non-goals

- **No daemon, scheduler, watcher or built-in LLM integration.**
- **No guidance.** Instructions that leave no trace ("think about naming before coding", style advice) aren't oughts and aren't stored by `oughta`. They belong in the project's own docs or `AGENTS.md`. Anything whose results can be checked afterwards is an ought (`oughta help spec`, "Workflows").
- **No asynchronous or background probes** (`oughta help design/no-async-probes`).
- **No built-in performance thresholds.** `oughta` times every cue and probe but has no "slow" flag. A real performance requirement ("the parser handles 1 MB in under 50 ms") is an ought whose probe runs a benchmark (criterion, hyperfine) and returns `Verdict.Fail` when the target is missed.
- **No running remotely or across machines.**
- **No persistence across machines.** State lives on local disk, in each rig's `state/` folder. On a fresh machine, history, timing stats, last verdicts and stored values are gone; nothing passes falsely, because an ought with no previous verdict counts as not passing until it's read. To keep state across restarts, back up and restore `.oughta/rigs/*/state/`, or use a tool built on `oughta`.
