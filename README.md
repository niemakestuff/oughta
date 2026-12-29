<div align="center">

# oughta

**You say what ought to be true. Your agents keep it true.**

[![crates.io](https://img.shields.io/crates/v/oughta)](https://crates.io/crates/oughta) [![npm](https://img.shields.io/npm/v/oughta)](https://www.npmjs.com/package/oughta) [![PyPI](https://img.shields.io/pypi/v/oughta)](https://pypi.org/project/oughta/) [![License](https://img.shields.io/crates/l/oughta)](#license)

<a href="#quickstart">Quickstart</a> · <a href="#examples">Examples</a> · <a href="#trusting-the-checks">Trusting the checks</a> · <a href="#features">Features</a> · <a href="#how-it-compares">How it compares</a> · <a href="#install">Install</a>

</div>

> [!WARNING]
> **Work in progress.** oughta is new: the file format, commands and output may still change before 1.0.

<p align="center"><img src=".github/readme/chat.svg" alt="You ask your agent: Refunds only within 30 days of delivery. The agent adds an ought, Orders can be refunded within 30 days of delivery, and not after, writes a check for it with test cases, locks it and runs oughta run: FAIL refund_window, a refund 31 days after delivery was accepted. The agent asks whether to fix the bug." width="720"></p>

AI agents write code fast, and what you asked for ends up scattered across chats, docs and rules files. oughta keeps it in one place: plain sentences called **oughts**, in a tree from big goals down to small rules. Your agent writes a check for each rule and **locks** it: the rule and its check are recorded together, and if either changes, the rule fails until it's locked again. Lock changes show in your PR diff (`.oughta/oughta.lock`), so you review them there. `oughta run` tells you which rules are still true.

## Quickstart

1. Add oughta to your project (or ask your agent to): `npm install --save-dev oughta` or `uv add --dev oughta`, then run it as `npx oughta` or `uv run oughta` ([Rust and other ways](#install)).
2. In your project, run `oughta init`. It adds `oughts/` and `.oughta/`, and offers to add a section to `AGENTS.md` and a CI workflow.
3. Ask your agent for something that should stay true, like "Refunds only within 30 days of delivery."
4. Run `oughta run`, yourself or from cron, CI or a git hook. It exits non-zero when a rule fails.

## Examples

| Ought | Checked |
|---|---|
| **Security:** After 5 failed logins from the same IP within a minute, the 6th attempt gets HTTP 429, even with the correct password. | whenever the auth code changes |
| **Architecture:** Code in src/domain/ never imports from the web framework or the database driver. | whenever a file in src/domain/ changes |
| **Business rule:** Orders can be refunded within 30 days of delivery, and not after. | whenever billing code changes |
| **Sensor:** Greenhouse humidity is between 60% and 80%. | every 15 minutes |
| **Compliance:** Every personal data breach in the incident log was reported to the supervisory authority within 72 hours of being found. | whenever the incident log changes |
| **Team:** No one has more than 3 cards in the board's In progress column. | every working day |
| **Household:** Groceries are restocked every 2 weeks; the last restock was at most 14 days ago. | once a day |

### What an ought looks like

Oughts are YAML files in `oughts/`. The file's `intent` is a **goal**. Each key under it is a **rule**, with an `intent` (what ought to be true) and a `checked` (when to check it), or a smaller goal with rules of its own, like `billing`:

```yaml
# oughts/app/behavior.yaml
intent: The app behaves as its users and the business expect.

billing:
  intent: Customers are charged and refunded correctly.

  refund_window:
    intent: Orders can be refunded within 30 days of delivery, and not after.
    checked: whenever billing code changes
```

Each rule's **check** is a small Starlark (Python-like) program your agent writes in `.oughta/`. It can run your tests or any command, with your permissions; it is not sandboxed ([see one](https://github.com/niemakestuff/oughta/blob/main/docs/cookbook/native_tests.md)). Your agent turns the `checked` into code too. oughta itself calls no AI model. oughta has no scheduler: you start `oughta run`, and each check decides from its `checked` whether it's due.

Rules don't have to be about code. A check can read anything a program can, such as a log a person keeps, a calendar export or a shared spreadsheet:

```yaml
# oughts/home/household.yaml
intent: The household's chores and bills are kept up.

groceries_restocked:
  intent: Groceries are restocked every 2 weeks; the last restock was at most 14 days ago.
  checked: once a day

room_cleaned:
  intent: The room is cleaned every week; the last cleaning was at most 7 days ago.
  checked: once a day
```

### The tree

`oughta run` checks the rules that are due. `oughta status` shows the tree: a goal passes only when every rule under it passes, and rules marked WIP (written down, not checked yet) don't count.

<p align="center"><img src=".github/readme/demo.svg" alt="oughta run: two oughts pass and refund_window fails with its reason. oughta status: the failure rolls up through billing and behavior to app, and infra passes." width="720"></p>

## Trusting the checks

These help you trust the checks your agent writes:

- **Test cases.** A check can include cases that should pass and cases that should fail. You can't lock it until every case gives the expected result.
- **Edits are caught.** If a rule or its check changes, the rule fails until it's locked again.
- **Audits.** When you ask, another agent reviews checks it didn't write, following `oughta help audit`, and records its findings in `.oughta/audits/`.

## Who reviews what

Your review is best spent on the oughts in `oughts/`, and on the code if you like. Leave the checks to your agents: a check is often longer than the code it checks, and the test cases, locking and audits above already cover it. Ask your agent for an audit at any time, for example before a release.

## Features

- **Not just code.** Servers, documents, sensors, chores, compliance records: anything a program can read.
- **Any coding agent** that can run commands. `oughta init` points it to oughta in `AGENTS.md`. Using Claude Code? Ask it to point `CLAUDE.md` at `AGENTS.md`.
- **One binary.** Linux, macOS and Windows. No account, no config file, and no AI or network calls of its own.

## How it compares

Rules files: AGENTS.md, CLAUDE.md. Spec kits: Spec Kit, Kiro. Tests: pytest, Jest. BDD (behavior-driven development): Cucumber.

| | oughta | Rules files | Spec kits | Tests | BDD |
|---|:---:|:---:|:---:|:---:|:---:|
| Plain language | yes | yes | yes | partly | yes |
| An executable check per requirement | yes | no | partly | yes | yes |
| Goals to rules in one tree | yes | no | partly | partly | partly |
| An edited rule or check fails until locked again | yes | no | no | no | no |
| Checks tested against known cases | yes | no | no | partly | partly |
| Loaded into the agent's context automatically | partly | yes | partly | no | no |
| Mature and widely used | no | partly | partly | yes | yes |

## Benchmarks

Claude Sonnet got the same requests on 8 small projects, with oughta and without it, 4 times each: 3 new projects, and 5 existing ones where it added features, fixed bugs and refactored. Each request started a new session. Hidden tests the agent never saw checked the requirements, and bugs planted in the code afterwards checked whether the project's own checks notice them.

| | With oughta | Without |
|---|---:|---:|
| Requirements kept (hidden tests passed) | 100% | 100% |
| Planted bugs the project's own checks caught | 95% | 90% |
| Cost per project | $2.90 | $0.81 |
| Time per project | 20 min | 8 min |

With oughta, the agent spends more time and tokens writing and running checks. Measured in December 2026 with the version on `main`.

## Install

Add oughta to your project as a dev dependency, so everyone working on it uses the same version:

| Your project | Add it | Run it |
|---|---|---|
| **Node** | `npm install --save-dev oughta` | `npx oughta` |
| **Python** | `uv add --dev oughta` | `uv run oughta` |
| **Rust** | Cargo has no dev dependencies for tools: `cargo install oughta --version X.Y.Z --locked` | `oughta` |

Or install it globally: `cargo install oughta` · `cargo binstall oughta` · `npm install -g oughta` · `pip install oughta` · `uv tool install oughta`, or an installer or archive for Linux, macOS and Windows from [GitHub Releases](https://github.com/niemakestuff/oughta/releases). It's the same program, whichever way you install it.

Everything else is in `oughta help`, offline. [Issues and feedback](https://github.com/niemakestuff/oughta/issues).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
