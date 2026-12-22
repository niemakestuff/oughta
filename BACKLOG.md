# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

- [seen 2] Agents generate near-identical `rig.star` files with a shell or Python loop when rigs differ only in a path or a number; nothing says a function in `.oughta/shared/` can build the whole `Rig` (closures over the parameters) so each `main()` is one call: say it in `oughta help rig` where shared functions are mentioned (feedback farm: Python semver library, sonnet; slugify adoption, sonnet; oughta main at f07927f)
- [seen 1] Planted bug stayed green: migrating a readme's examples, the agent copied them into the rig folder, so a wrong example written into `readme.md` passes, and its cue watches only the code: `oughta help migrate` should say a claim about a file is checked by reading that file in the probe (and the cue watches it); a copy in the rig checks only the copy. Tests are the exception it already describes (feedback farm: slugify adoption, sonnet, oughta main at f07927f)
## Later

- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
