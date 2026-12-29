# Design note: the hashing boundary

**Decision.** `oughta` hashes a fixed, simple set of files for each rig: its rig folder, all of `.oughta/shared/`, and the folders of rigs it loads. Nothing else. It isn't a dependency manager.

**Why.**
- **Simple and the same everywhere.** The set is a few folders, filtered only by the project's own `.gitignore` files, with line endings normalized. Every machine, with or without git, computes the same hash.
- **Cautious over clever.** `oughta` doesn't track which rig uses which file in `shared/`: editing anything there makes every rig `MODIFIED`. A re-lock is cheap; a missed change isn't. It also keeps rigs self-contained and `shared/` small.
- **Nothing by the back door.** Loading a file outside the set, or a symlink inside it, makes the ought `BROKEN`, so nothing that affects a rig can change without drift.
- **Not another tool's job.** Packages, toolchains, system tools and the OS already have pinning tools: lockfiles, `rust-toolchain.toml`, `.tool-versions`, `flake.lock`, digest-pinned `Dockerfile`s. A pin file inside the rig folder is hashed like any file, so any of them works with no integration.

**Consequences.**
- A tool run from `PATH` (`python`, `node`, `bash`, `cargo`) is unpinned and unprotected: a change to it won't show as drift. That's the rig writer's choice; pin it when the ought must not pass on a different version (`oughta help cookbook/pinning`). A project that forbids unpinned tools says so with a meta-ought.
- A pin only counts if the rig runs inside it (`nix develop -c …`, `docker run <digest> …`).
- Everything that decides a verdict is inside the boundary. The subject is outside it: it's what oughts judge. Native tests are part of the subject, so a rig runs them only for an ought about them ("all native tests in services/api pass"). An ought about a behavior checks the behavior itself: if its verdict came from a native test in the subject, weakening the test would change the verdict with no drift. A native test that decides a verdict lives in the rig folder instead, where it is hashed; the rigs' tests compile together, in one build.

The rule as rigs see it: `oughta help guide/hashing-boundary`.
