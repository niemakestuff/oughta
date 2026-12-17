# Design note: why Starlark

**Decision.** Rigs are written in Starlark, run by the interpreter built into `oughta` (the `starlark` crate, the Rust implementation used by Buck2).

**Requirements.** Pure Rust (no C, so one static binary on every platform), a language agents already write reliably, deterministic by design, and in production use.

## Alternatives

Compared on pure Rust, agent familiarity, determinism and maturity:

- **JavaScript via Boa:** pure Rust and best known to agents, but self-described experimental, a larger binary, and `Date` and `Math.random` prevent determinism.
- **Rhai:** pure Rust and mature, but its own syntax, which agents know poorly, and no records.
- **Rune:** pre-1.0, niche.
- **Lua/Luau via mlua:** well known, but C, against the no-C rule.

Starlark is the only one that is pure Rust, Python-like, deterministic by design and in production use.

## Measured

starlark 0.14.3, Linux x86_64, release build, stripped, LTO:

- **Binary size:** about 4.2 MB added when optimized for size, 5.8 MB when optimized for speed (empty baseline 0.3 MB).
- **Speed:** a 359-byte sample rig with a cue, a probe and a drill probe loads and runs in 3–5 ms for the first rig, almost all one-time setup, then about 35 µs per rig: 1,000 rigs in 34 ms, 10,000 in 360 ms, on one core.
- **Static typecheck:** about 2 µs per rig.

## Consequences

- Nothing to install: no shell, interpreter or runtime, identical behavior on Linux, macOS and Windows.
- Types are required on every function and checked before anything runs.
- Python habits that Starlark rejects (`while`, recursion, `try`/`except`, f-strings) are listed in `oughta help rig`.
- Starlark's types extension is marked experimental upstream, so the `starlark` crate version is pinned and every upgrade is checked against all known rigs before release.
