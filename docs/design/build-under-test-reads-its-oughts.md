# Design note: the build under test reads its own oughts

**Decision.** `oughta`'s own oughts are read by the build under test, in CI and locally. No released `oughta` is pinned to read them.

**Why.**
- A change to the spec format or the rig API can only be read by the build that makes it. A pinned release can't read the oughts from that change until the next release, so CI would fail on every such change.
- The risk of a build grading itself is a bug that reports everything green: a broken exit code, drift check or verdict. A gate that doesn't go through `oughta` catches that, without a second build.

**Safeguards.**
- **A gate judges what the verdicts rest on.** While the oughts are read, CI runs the test programs of the binary's own tests, the test targets other than the rigs' and the tests of every guarantee (G1, G2, …) directly, not through `oughta`: the ways `oughta` could give a wrong answer, exit codes, drift detection and hashing among them. A broken build can't turn those green, and the step fails if they fail; with them passing its verdicts on the other native tests can be trusted, so those run once, in the rigs.
- **A canary:** `canary_must_fail`, whose probe always returns `Verdict.Fail`. If it passes, the runner is lying.
- **CI** copies the `oughta` binary `cargo test --no-run` built out of `target/` (the rigs' own builds replace it there while it runs) and runs `oughta drill tool`, `oughta run tool --skip-cue`, and `oughta run canary --format json`, which must exit 1 with `FAIL`.

**Consequences.**
- Locally, agents run the oughts the same way, with a copy of the debug build outside `target/` (`AGENTS.md` says how), never an installed `oughta`.
- Projects that use `oughta` still pin it (`oughta help cookbook/pinning`): they read their oughts with a released `oughta`, not one they're building.
