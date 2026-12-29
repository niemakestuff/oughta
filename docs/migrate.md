# Migrating existing requirements

How to move requirements that already exist (native test suites, READMEs and docs that describe behavior, specifications, PRDs, issue checklists) into `oughts/`. Migration is not a command. Offer it (`oughta help agents`) and do it only when the human agrees. A plan or design doc handed to you as the work needs no offer: it becomes oughts first, with these same steps.

## Steps

1. **Inventory.** List the sources and the claims each one makes. Keep the source and location of each claim. Include the conventions the code already follows without saying so (one module owns a job, a layering rule, one way to register routes): those are decisions, and they become oughts too (`oughta help spec`, "Decisions are oughts"). Guidance with no checkable result ("prefer small functions") isn't an ought: leave it where it is (`oughta help spec`, "Workflows"). A claim about a file (a README's examples, a config, a docs page) is classified as a claim about that file: its ought's probe reads that file, and its cue watches it too unless the ought is `checked: always` (`oughta help agents`, "The spec is the source of truth"). The intent may state the source's numbers, but the probe takes them from the file: a probe that checks a copy (in the rig folder, or only the numbers written in the intent) checks only the copy, and a wrong example written into the file later still passes.
2. **Propose the tree.** Show the human, area by area and in plain words, which abstract oughts you'll create and which claims go under each, before writing anything big. Let them correct it.
3. **Record** the claims as oughts, all with `wip: true` at first. Nothing is lost and nothing has to be built at once. `wip: true` on an ought makes everything under it WIP, so putting it at the top of each new file is enough (a directory can't hold fields). Run `oughta status` to check the spec loads.
4. **Activate one area at a time.** Remove `wip` from the area, then for each concrete ought in it follow the cycle in `oughta help rig`: build the rig with a drill probe, show it can fail, lock it. Relay the requirement changes `oughta lock` prints. Then move to the next area.
5. **Leave native tests where they are.** They're part of the subject. An ought about the suite may run it ("all native tests in services/api pass"). An ought about a behavior a test covers checks that behavior in its own rig, never by running that test where it is: an edited test would change its verdict with no drift. Check it in Starlark, or, if the human agrees, move the test into the rig folder (`oughta help cookbook/native_tests`). Then read each of its assertions against the ought's intent: one that asserts more, less or the opposite of the intent is a conflict, so ask the human which is meant before locking.
6. **Don't change the sources.** Files outside `oughts/` and `.oughta/` (the original docs, specifications, tests) are changed only if the human asks, for example to remove text now covered by the spec. Reading them is not changing them: a probe that reads a README or docs page, as step 1 asks for a claim about a file, leaves it as it is.

## Writing the oughts

- One concrete ought per checkable claim, with the same numbers and limits as the source.
- An ambiguous claim ("exports are fast") becomes a question for the human, or a measurable stand-in they confirm ("exporting 10,000 orders takes under 2 seconds").
- A claim that conflicts with another source, or with what the subject does: ask the human which is meant. Don't pick one silently.
- Names are unique across the whole spec: check with `oughta status` after adding each area.

## Done

An area is migrated when its oughts are locked (drift `OK`). Run `oughta run AREA`; report each `FAIL` to the human: the subject doesn't meet a requirement that was already written down. Tell the human which areas are still WIP (`oughta status`).
