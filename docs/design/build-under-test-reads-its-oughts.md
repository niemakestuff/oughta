# Design note: the previous build tests the next

**Decision.** `oughta`'s own oughts are read by a pinned, previous known-good build of `oughta`, like a compiler bootstrapping itself. The build under test is the subject and never grades itself.

**Why.** A build that runs its own checks can be wrong in a way that hides itself: a bug in exit codes, drift detection or verdicts could report everything green. A separate, already-trusted build can't share the new build's bugs.

**Stages.**

| Stage | Period | What runs the rigs |
|---|---|---|
| 0: Spec only | Before any code | Nothing. The tool's own oughts are written in prose. |
| 1: Self-run | Until a release tag exists | The build under test runs its own rigs (`cargo run -- run`). It grades itself, so native tests are the gate and oughts are advisory. |
| 2: Pinned self-host | From the first release tag | A binary built from a release tag and installed outside the project (`cargo install --git <oughta repository> --tag vX.Y.Z --locked --root <tool cache> oughta`) runs the rigs against the working tree, in CI and for humans. |
| 3: Steady state | Ongoing | The pin is bumped when a new build passes all oughts read by the old pin. A change to the rig API can't be read by the pin before it: from that change until its release, the pinned stage fails and native tests are the gate; the release then becomes the pin. |

**Safeguards.**
- **Native tests stay ground truth** for core logic: exit codes, drift detection, hashing, spec validation. Oughts cover higher-level behavior.
- **A canary:** `canary_must_fail`, whose probe always returns `Verdict.Fail`. If it passes, the runner is lying.
- **CI** runs `cargo test`, `oughta drill tool`, `oughta run tool --skip-cue`, and `oughta run canary --format json`, which must exit 1 with `FAIL`.

Probes for the tool exercise the subject build (build it, then run it against sample projects). The pinned binary only runs them and records readings.
