# The hashing boundary

> `oughta` hashes your rig folder, all of `.oughta/shared/` and the folders of rigs you load (files not ignored by `.gitignore`), nothing else. Loading a file outside them makes your ought `BROKEN`. Anything your rig depends on outside them (packages, toolchains, system tools) is protected only when pinned in a file inside them (a lockfile, `rust-toolchain.toml`, `flake.lock`, a digest-pinned `Dockerfile`) and run through that pin: changes to an unpinned dependency will not show as drift. Everything that decides your verdict must be inside them. Running the subject to observe what it does (its program, its scripts) is what a probe is for; code that judges the subject (a native test suite, a checking script) runs from outside them only when your ought is about that code, never to check a behavior, or a weakened check won't show as drift.

## Inside the boundary

- The rig folder, `.oughta/shared/`, and the folders of rigs loaded with `load("rig:NAME", ...)`, directly or indirectly.
- A native test that decides a verdict, kept in its rig folder (`oughta help cookbook/native_tests`).
- Files ignored by the project's own `.gitignore` files are skipped. Nothing else decides: no global excludes, no git index. The hash is the same on every machine, with or without git.
- Line endings are normalized, so a Windows checkout hashes the same.
- Editing, adding, deleting or renaming any file inside changes the hash: the ought becomes `MODIFIED`.
- A symlink inside, or a rig folder or `shared/` that is itself a symlink, makes the ought `BROKEN`.

## Outside the boundary

Everything else: the subject (including the native tests that stay in it), packages from registries, toolchains, system tools, the OS. Changes there aren't drift. A rig that depends on them pins them in a file inside the boundary and runs through the pin:

| What to pin | File inside the boundary |
|---|---|
| Libraries | `Cargo.lock`, `uv.lock`, `package-lock.json` |
| Language versions | `rust-toolchain.toml`, `.tool-versions` |
| System tools, OS | `flake.lock`, a `Dockerfile` pinned to an image digest |

A pin only counts if the rig runs inside it, for example `ctx.run_command(["nix", "develop", "-c", ...])`. A tool run from `PATH` (`python`, `node`, `bash`, `cargo`) is unpinned and unprotected: a change to it won't show as drift. That's the rig writer's choice; pin it when the ought must not pass on a different version (`oughta help cookbook/pinning`). A project can forbid unpinned tools with a meta-ought ("every rig runs inside a pinned environment").

Why it's drawn this way: `oughta help design/hashing-boundary`.
