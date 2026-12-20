# Backlog

The project's own todos, backlog and open questions. Everything here is done when Now and Backlog are empty; Later holds what waits for a future decision and isn't part of the current work. An answered question moves into the spec as an ought, then leaves this file.

## Now

- Release a new version with the init fixes and the dev dependency default (the user asked, 2026-12-20) so the user can test them.

## Backlog

- Faster releases (user, 2026-12-20; v0.2.0 took 36 min): download a prebuilt, checksum-verified cargo-dist at the pinned version instead of compiling it in each of the 6 build jobs and in global (~7 min each); generate the third-party license files once in a separate job with a prebuilt cargo-about, for every target, instead of compiling cargo-about in each build job (~5 min each); build x86_64-apple-darwin on the arm macOS runner by cross-compiling (the Intel runner is the slowest). Target: about 15 min plus approval. After v0.2.1 is out.

## Later

- Improve the README.

## Questions

None open.
