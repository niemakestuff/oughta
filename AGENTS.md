# Working on oughta

- Keep it simple: no features, flags, fields or statuses beyond what the design already has.
- Work test-first. Every guarantee (G1, G2, …) has a native test named after its ID (`g01_…`).
- Before calling a change done: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.
- Docs live in `docs/` and are embedded in the binary (`oughta help`). Every error code has a page in `docs/errors/`.

## Commits

One short [Conventional Commits](https://www.conventionalcommits.org) title: `type(scope): description`, in the imperative, lowercase, no trailing period, about 72 characters at most (`fix(lock): refuse while runs are in progress`). A body only when the title and diff can't explain the change. No attribution of any kind: no `Co-Authored-By`, session links or "generated with" lines.

<!-- oughta:start -->
## oughta
This project uses oughta. The spec is in `oughts/`; rigs and state are in `.oughta/`.
Every request goes through it, test-first, before any code changes. Run `oughta help agents` before doing anything else.
Found a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.
<!-- oughta:end -->
