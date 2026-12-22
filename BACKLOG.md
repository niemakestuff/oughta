# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

Nothing.

## Backlog

## Later

- Proposal (feedback farm): A rig can't list a folder's files: the agent fell back to `git ls-files` through `run_command`; say how in `contract` or a recipe, or add a listing call New surface: would replace `git ls-files` in probes and the three git commands in every cue (also seen as the slow git cue on Windows).
- Proposal (feedback farm): `run_command` always runs in the project root: testing "with no folder argument it checks the current folder" took a `node -e` trick to change folder. A working-folder option, or a documented way New surface: would replace per-language tricks such as `node -e` chdir or `git -C`; seen once, so it can't justify itself yet.
- Proposal (feedback farm): Documented, missed: test-first. An agent wrote the script before the oughts (`help agents` says oughts first), so the real run passed at once and it never saw red; nothing in `lock` or `run` notices an ought whose very first reading passed. A line at that moment ("passed on its first reading: was it ever red?") would catch it New surface: a note in `run`/`lock` for an ought whose first reading passed; it can't be enforced, since a requirement that already holds rightly passes at once.
- Proposal (feedback farm): `json.decode` can't fail softly: a record file with broken JSON makes the layout check ERROR instead of FAIL; the agent added an "is it a JSON object" pre-check, but subtler syntax errors still ERROR. A decode that returns a Result, or a documented pattern New surface: nothing existing turns a parse error into FAIL without an external validator; weak, since ERROR still fails the run and names the parse error.
- Proposal (feedback farm): `run_command` closes stdin, so a rig can't drive an interactive program: the agent added a `--choices` argument to its game just for the rigs. A way to pass stdin text, or a documented answer New surface: would replace per-project wrapper scripts; nothing existing feeds text to a command without a shell or a file the probe may not write.
- Proposal (feedback farm): Rigs can decode JSON but not YAML, though `oughta` parses YAML itself: checking Kubernetes manifests took a Node converter in `shared/` with the `yaml` package pinned by a lockfile, and an `npm ci` on every machine before `oughta run`. A `yaml.decode` would remove all of it New surface: can't justify itself: a pinned converter inside the boundary is the documented route.
- Proposal (feedback farm): Nothing exercises a cue: drill cases cover the probe's judging only, so a cue narrower than its `checked` text passes `lock` unnoticed; the agent tested skip, fire and revert by hand New surface: can't justify itself: audits cover cue behavior, and a meta-ought can load and call a cue on a copy.
- At the next release, check the licenses job's time: it now generates without the network, which locally gave the same text in half the time.
- Improve the README.

## Questions

None open.
