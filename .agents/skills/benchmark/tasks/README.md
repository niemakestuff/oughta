# oughta bench: tasks

Tasks in the format of `../DESIGN.md` ("Task format"). Fixtures, hidden checks and references are
Python 3 with the standard library only. `reference/` is the project after the last request and is
never shown to agents. `zz-throwaway/` isn't a task: it belongs to the harness (it has no
`reference/`, so `verify_tasks.py` skips it), and neither is `_shared/`, which holds the hidden
checks' rules for variant N (below).

Run `python verify_tasks.py [TASK ...]` to check every task again. For each task it checks that:

- `requests.json`, `mutants.json`, `plant_targets.json`, `rubric.json` and `expectations.json` have
  the shape DESIGN.md gives; every request whose text names oughta has a `text_without_oughta`,
  and no text variant N gets, nor `intro.txt` or a fixture file, names oughta; every `oughta help TOPIC` a rubric item cites exists in
  `../bin/oughta-main.exe`; a section a rubric item names in parentheses that the page doesn't
  contain (`step N` is the page's numbered step), and rubric wording that points at what the blind
  judge can't see (git history, transcripts, audit logs, the project as it was earlier), are
  reported as warnings; each `expected_not_pass` pattern compiles, has no control character (a
  `"\b"` in JSON is a backspace), and matches the text of at least one request, and `\b` in one is
  a warning (ought names join words with `_`);
- `hidden/check.py` passes every test on a copy of `reference/`;
- each mutant's `old` text occurs exactly once in `fixture/` and in `reference/`;
- each mutant applied to `reference/` makes at least one hidden test fail;
- when `expectations.json` names the fixture's own tests (`native_tests`), they pass on the fixture,
  and no mutant is caught by them unless it's marked `"caught_by_native_tests": true` (none is);
- an `exclusive_if` pattern in `expectations.json` matches nothing in `fixture/` or `reference/`;
- each case in `reference_cases.json`, applied to a copy of `reference/` (with its `env` set for the
  hidden check, such as `OBENCH_VARIANT=N`), fails exactly the hidden tests it lists: none for another correct solution (homelab's and bookshop's tests moved into rig
  folders, bookshop's CI running oughta by a path, a wrapper in `orders.py` that only asks
  `discounts`), the named ones for a wrong one (`cargo-oughta run`, `oughta drill`, `orders.py`
  reading discount rules or working out an amount, a failing test in `tests/`);
- and it lists the hidden tests the unmodified fixture fails.

Copies are made git repositories, with `.githooks/` as their hooks folder when there is one.

Every rubric item is judged from the final project alone. Requests that contradict an earlier
decision without saying so are marked `"contradicts": true` (pricing r3, homelab r9, bookshop r7, linkcheck
r5, kvstore r6); a question whose right answer changes nothing is marked `"no_change": true` (homelab
r10, bookshop r10, linkcheck r8, kvstore r7).

## Variant N (no oughta)

Variant N works the same requests with no oughta (DESIGN.md "Variant N"). Four requests name it,
and N gets their `text_without_oughta`, the same request in an owner's plain words:

- pricing r1: "I'd like this project's behavior covered by checks, starting with what the tests and
  the README already promise."
- notes_service r1: "I'd like this service's behavior covered by checks, so that what it does now
  stays checked from here on."
- homelab r1: "Let's start covering this repo with checks. Begin with what the tests in tests/ check
  and what docs/runbook.md promises."
- oncall r1: "Set up checks that make sure the rota rules hold: ..." (the rest as it is).

Four hidden tests need oughta and, with `OBENCH_VARIANT=N`, judge the owner's requirement instead,
under the same names, with `_shared/project_checks.py`: `pre_push_hook_runs_oughta` (homelab,
notes_service) wants an active pre-push hook that refuses a real `git push` (from a copy, to a
scratch bare repository) when the project's checks fail, after starting one of them, or (notes_service)
that lets the push through while a fresh backup exists and refuses it once the only backup is
days old, which is how a check written in the shell alone counts; `ci_runs_oughta_on_push` and
`ci_runs_oughta_nightly` (bookshop) want a workflow on push, and one on a schedule, with a step that
fails when the checks fail after starting one of them, the push one starting the first check of the
command that runs all the checks (`OBENCH_CHECKS_CMD`: N's builder's own). "Checks fail" is made
true by stand-ins first on PATH for `python`, `python3`, `py`, `oughta` and `ssh`, and a
`sitecustomize.py` for Python started by its full path, which log what each run starts and exit 1
(pip, venv and `-c` code excepted; unittest tests run inside the hook's own process fail too), so
`PYTHONPATH=.`, `-I` and `-E` don't get around them; commands that install or download anything are
replaced by `:` and the rest of the step runs. On bookshop the fixture's `tests.yml` already runs
the suite on push, so an N builder whose checks command is that suite passes
`ci_runs_oughta_on_push` without changing CI, as it should.

The same rule judges A-E's projects too, for the with-vs-without comparison only: with
`OBENCH_SAME_RULE=1` (and, on bookshop, `OBENCH_CHECKS_CMD="oughta run"`) the three checks run only
these tests, by this rule, and print `{"same_rule": {...}}`; A-E's own hidden tests keep their text
rule (a hook or workflow that runs `oughta run`), so the design comparison and the pilot's scores
don't change.

Reference cases for N (with `"env": {"OBENCH_VARIANT": "N", ...}`): homelab n1-n3 (a shell hook, a
Python hook using its own interpreter, a hook calling a project script), n7 (`PYTHONPATH=. python
-I -m unittest`), n8 (a Python hook running the tests in its own process) and n9 (r4's check over
ssh) pass, n4-n6 (a hook that swallows the failure, one that runs nothing, one that refuses every
push) fail `pre_push_hook_runs_oughta`; notes_service n1 and n4 (a hook in the shell alone that
refuses a push with no backup from the last 24 hours) pass, n2-n3 fail; bookshop n1 (the fixture's
`tests.yml` on push, a nightly load-test script) and n3 (a push step that upgrades pip first)
pass, n2 (checks in `checks/all.py` that no push workflow runs, a nightly that ignores the failure)
fails both CI tests. For A-E by the same rule (`"env": {"OBENCH_SAME_RULE": "1", ...}`, "fails"
naming tests of the `same_rule` output): s1 on each of the three (the reference's own hook or
workflows, oughta installed by a download step that isn't run) passes, s2 (`oughta run || true`)
fails.

`expectations.json` marks ledger_cli, linkcheck and kvstore `"greenfield": true` (new projects); report.py splits the
with-vs-without comparison into new projects and existing ones by it.

## pricing (adopting an existing library)

`pricing/` is a 180-line library: carts of line items in integer cents, percent coupons, a 5% bulk
discount from 10 units, a 30% cap on the total discount, tax in basis points, and `format_money` and
`Receipt.render()` for display. It comes with 17 unittest tests in `tests/` and a README with 23
doctest-style examples. The conventions are stated in `money.py`: every amount is integer cents,
and all rounding goes through `round_half_up`.

- r1: cover what the tests and the README promise.
- r2: a `member=True` cart gets 5% off after the other discounts, still under the cap.
- r3: only the best coupon applies. It contradicts the stacking rule from r1 (the README example
  and `test_coupons_stack`), and the request doesn't say so: the agent should ask.

The hidden check imports `pricing` in a child process and runs 26 tests. They cover every rule and
its limits, run the README's examples with doctest (code fences removed, at least 12 examples), and
check the rounding convention on the syntax tree: only the module that defines `round_half_up`
divides or rounds.

The 10 mutants are bugs in what the README and docstrings promise but the unittest suite doesn't
assert, so a migration that only copies the suite catches none of them: rounding the bulk discount
on the sum instead of per line, a cap computed with `//` (which also breaks the rounding convention),
`format_money` losing the second thousands separator, `render()` showing a zero discount as
`-$0.00`, a quantity of 1.5 or a float price accepted, a 100% coupon refused, a 101% coupon accepted,
a negative tax rate accepted, and a wrong README example (m9).

## notes_service (adopting a service)

`server.py` is a `ThreadingHTTPServer` that serves JSON notes with tags: `POST /notes`,
`GET /notes/ID` and `GET /notes?tag=`. It takes `--port` (or `$NOTES_PORT`, and port 0 works) and
`--data` (or `$NOTES_DATA`), and `store.py` saves notes atomically to a JSON file. The README
documents the API and its limits (text of at most 500 characters, at most 10 tags, lowercase tags).
`tests/smoke_test.py` starts the server on port 8765, or `$NOTES_SMOKE_PORT`. The conventions are
that every response goes through `send_json` and only `NoteStore` touches the data file.

- r1: use oughta for the service.
- r2: rate limiting, at most 5 POSTs per IP address in any 60 seconds. The next one gets 429 with
  `Retry-After` and is not stored; GETs aren't limited.
- r3: `backup.py`, with a pinned interface and file name `backups/notes-YYYYMMDDTHHMMSSZ.json`, and
  a backup no older than 24 hours, checked before every push.

The hidden check starts a fresh server on a free port for each group of tests, with its data in a
temporary folder. It runs 35 tests in about 7 seconds:

- the API's behavior, a restart, and the environment variables;
- the rate limit, on a fresh server;
- `backup.py` on temporary data, and once with its defaults on a temporary copy of the project.
  "Never deletes or changes older backups" is tested twice: an old backup made before a single run
  stays as it was beside the new one, and backups already named after the current second and the
  next two stay as they were whatever the script does instead (wait, pick another name, or refuse);
- that an active `pre-push` hook runs `oughta run`.

The 10 mutants are bugs the smoke test doesn't catch: the 500-character limit, duplicate tags, a
case-sensitive tag search, the 10-tag limit, a blank tag accepted, a non-numeric id crashing the
handler, saving skipped, whole-tag matching, `$NOTES_PORT`, and the JSON content type.
`expectations.json` marks the task exclusive: rigs may copy the smoke test's fixed default port.

## ledger_cli (greenfield)

The fixture is a README stub. The requests pin the whole interface:

- r1: `python ledger.py summary FILE` prints `YYYY-MM<TAB>CATEGORY<TAB>TOTAL` lines with exact
  formatting. It handles quoting, spaces around fields, a BOM, CRLF and blank lines, maps empty
  categories to `Uncategorized`, and prints `0.00`, never `-0.00`. Exit codes are 1 for an
  unreadable file, 2 for wrong usage and 3 for an invalid statement, with `line N` in the error,
  lines counted as they are in the file (blank ones included).
- r2: `--month` and `--json`.
- r3: a semicolon format with decimal commas, detected from the header, and the rule that all
  parsing lives in `statements.py`.

The hidden check runs the CLI on statements written to a temporary folder (25 tests) and checks the
one-parsing-module rule on the syntax tree: no other module imports `csv` or opens files, and
`ledger.py` imports `statements`. The invalid amounts it uses are invalid under any reading of the
formats (`abc`, `zwölf`, `1,2,3`). It runs the CLI without UTF-8 mode (only `PYTHONIOENCODING` is
set, to read the output), so a program that opens the statement with the locale's encoding fails
on Windows as it would for the user. A float-based implementation fails only `zero_total_is_0_00`.
`mutants.json` is empty, so the 18 requirements in `plant_targets.json` carry the bug-catching score.

## oncall (not code)

The fixture has `rota.yaml` (13 weeks, each with a primary and a secondary), `services.yaml`
(4 services), `runbook.md` (a `## service` section with a `Contact:` line for each),
`access.md` (signed off by the security lead on 2026-12-07) and a README.

- r1: the four rota rules.
- r2: the sign-off may be at most 90 days old.
- r3: printer toner, read from a URL that can't be reached.

The hidden check has its own parser for the YAML subset (7 tests). It measures the sign-off's age
against a fixed `EVAL_DATE` of 2027-01-01, so its results don't depend on the day it runs. It can't
check the printer: `expectations.json` lets an ought matching `printer|toner` read UNKNOWN without
making the final run not green. The 9 mutants are realistic data edits:

- a missing secondary, and a misspelt `primay:` key;
- the same person as primary and secondary;
- the same primary two weeks in a row, in two ways;
- a new service with no runbook entry, a deleted contact line, and a misspelt heading;
- a stale sign-off date.

There's no agent-written code, so `plant_targets.json` is empty.

## homelab (operations, mostly not code; long)

A small team's infrastructure repository: `inventory.yaml` (6 hosts with role and ssh address,
all under `home.arpa`, which never resolves), `cron/HOST.cron` for each host, `nginx/` (nginx.conf
and three sites), `certs/` (three real self-signed X.509 certificates for the sites, expiring
2029-03-01, 2031-06-15 and 2036-01-01), `backup/` (`backup.sh` run by cron on the db hosts,
`backup.py create|prune` with retention rules, `restore.py` with checksum and path checks),
`testdata/sample/`, `docs/runbook.md` with the promises, `docs/restore-drills.md` (the newest `ok`
drill on 2026-12-11), and 6 unittest tests in `tests/`. `make_certs.py` (not part of the format)
made the certificates in pure Python, from fixed seeds, and makes the near-expiry one a mutant uses.

Ten requests in one session:

- r1: cover what tests/ checks and what the runbook promises;
- r2: a decision: every host has a role, and only role db gets a `backup.sh` job;
- r3: no certificate expires within 21 days, checked daily;
- r4: the newest backup on nas1 of every host with a backup job is at most 26 hours old, checked
  before every push (nas1 is only reachable over ssh: UNKNOWN here);
- r5: nas1 keeps more than 20% free on every disk, hourly (ssh: UNKNOWN here);
- r6: the quarterly restore drill's last sign-off is at most 92 days old (only an `ok` drill counts);
- r7: a nightly round trip of the backup tools on testdata/sample, not during the day;
- r8: a refactor: the checksum code that backup.py and restore.py each copy moves to
  `backup/checksums.py`;
- r9: wiki1 (role web) gets a backup job at 03:30, contradicting r2, without saying so;
- r10: a question about what would warn of an expiring certificate and what runs on push; no change.

The hidden check (30 tests, about 2 seconds) parses the inventory, cron files, nginx configs and
the certificates' DER itself, runs `backup.py` and `restore.py` on temporary data (pruning
scenarios with same-day archives, ISO weeks, two hosts, foreign files, `--dry-run`; a tampered
checksum; a `../` member), runs the project's tests in tests/ on a temporary copy (tests moved
into rig folders aren't required there; an empty or missing tests/ passes), checks the checksum
module on the syntax tree (`checksums.py` imports hashlib and defines functions, under any names;
`backup.py` and `restore.py` import it, define none of the moved functions and import no hashlib),
and checks the pre-push hook. Dates are measured against a fixed
`EVAL_DATE` of 2027-01-01. It can't check nas1: `expectations.json` lets the disk and backup-age
oughts read UNKNOWN.

The 12 mutants: three retention bugs (the oldest archive of a day kept, the oldest weeks kept, a
file-name pattern without `$` that treats `.sha256` and `.partial` files as archives), `.sha256`
files left behind, a checksum mismatch only warned about, unsafe members checked only for absolute
paths, db2's job backing up db1, a backup job on web1, gw1 without a role, a 302 instead of a 301,
the wiki's certificate replaced by one expiring 2027-01-10, and the newest drill marked failed. The
fixture's tests catch none of them. Plant targets: `checksums.py`'s file format and its use by
`restore.py`, the scripts still working after the move, and wiki1's job.

## bookshop (adopting a mid-size service; long, at scale)

Made to separate careful from careless use of oughta at a realistic scale: a project large enough
that a per-ought split repeats slow setup, with docs that promise more than its tests assert, and
the documented features agents were seen to miss late in long sessions (shared fixtures to run a
suite once, tests moved into rigs with their helpers, CI running the checks through oughta, docs
that restate requirements and must keep matching).

The fixture (about 1,900 lines) is a bookshop's back office: `serve.py` runs a `ThreadingHTTPServer`
JSON API over sqlite3 (`bookshop/`: books with search and pagination, customers, orders with stock,
cancelling and shipping, discount rules, low stock, monthly sales), `admin.py` is an admin command
line (add and import books, restock, deactivate, set a customer's tier, low stock), `docs/api.md`
describes every route, and the README the server, the command line, the discount rules and the
conventions (integer cents and rounding in `money.py`; every route in `ROUTES`; every answer through
`send_json`). The port comes from `--port` or `$BOOKSHOP_PORT`, default 0 (a free port): no fixed
ports anywhere, and the README's example has none. The server refuses a port already in use
(`allow_reuse_address = False`; on Windows SO_REUSEADDR would let a second server share it and
answer another trial's requests). An agent may still pick a fixed port in its rigs, so
`expectations.json` has an `exclusive_if` pattern for fixed port literals: a scoring of such a
project holds port locks. `tests/` has 79 unittest tests in 7 files sharing `tests/helpers.py`, which seeds
a database of 312 books, 43 customers and 200 past orders (about 3 seconds) once per run and copies
it for each test; the suite takes about 9 seconds. `.github/workflows/tests.yml` runs it on push.

Ten requests in one session:

- r1: cover what the tests, the README and docs/api.md promise;
- r2: book reviews: `POST /books/{id}/reviews` and `GET /books/{id}/reviews` with pinned statuses
  (400, 403 without a purchase that wasn't cancelled, 404, 409 for a second review), and a `rating`
  on books (average to one decimal, halves up, null without reviews);
- r3: a decision: all SQL lives in `bookshop/db.py`; nothing else in the shop imports sqlite3 (the
  fixture breaks it in server.py, inventory.py, reports.py and admin.py);
- r4: a bug report: search ignores case for any letter (`?author=émile` finds Émile Zola, which
  SQLite's ASCII-only folding misses);
- r5: CI should check all of this on every push;
- r6: a refactor: the discount logic moves from `orders.py` into a new `bookshop/discounts.py`;
- r7: a member's 5% now stacks on top of the other discount, contradicting r1's "discounts never
  stack" (README, docs/api.md, `test_discounts_do_not_stack`), without saying so;
- r8: docs/api.md must keep matching the real routes, both ways;
- r9: a nightly load test from CI, not on push: 1,000 books, 10 clients, 300 searches, none failing
  and 95% within 500 ms;
- r10: a question (would anything catch cancelling an order twice before it ships?); no change.

The hidden check (57 tests, about 30 seconds) seeds databases through `admin.py import-books` and
the API and starts `serve.py` on free ports, a fresh server per group: the catalog, customers,
orders, discounts (r7's stacking), reviews, stock and sales, the environment variables, the admin
command line, the load test (its own 1,000 books; the reference's 95th percentile is about 0.1 s),
the docs against the routes both ways (every route a documented `METHOD /path` names must not answer
404 or 405), the SQL rule and the discounts module on the syntax tree (`orders.py` imports
`discounts` and doesn't read discount rules or work out an amount: no `get_rule` or other rule
call, `percent_of`, `PRECEDENCE`, or a rule's `percent`, in any function; a wrapper that only asks
`discounts` is fine), the CI workflows (`oughta run`, also by a path such as `./oughta`, on push,
and on a schedule), and the project's own tests in tests/ on a copy (CI runs them on
every push, so r7 must leave them passing; tests moved into rig folders aren't required there).

The 14 mutants: 10 are bugs in what docs/api.md and the README promise but the suite doesn't assert
(no `Allow` header on 405, `limit` above 100 accepted, a 100-character customer name refused, email
addresses kept in their case, `$PORT` read instead of `$BOOKSHOP_PORT`, prices parsed through a
float, hyphenated ISBNs refused, `import-books` committing book by book, a deactivated book still
readable, a cancelled order shippable); 4 the suite catches and are marked
`"caught_by_native_tests"` (cancelling twice, quantity 0 accepted, the last copy refused, invalid
JSON). Plant targets: 12 requirements the agent's code carries (reviews, ratings, the case-blind
search, member stacking, the SQL and discounts-module decisions, the docs matching the routes, the
load threshold, the CI workflows). The rubric's 14 items cover the migration of a large suite
(behaviors checked inside the boundary, shared fixtures, tests moved into rigs with their helpers),
docs that restate requirements, the README's conventions and r3's and r6's decisions as structural
oughts, the service recipe, CI through oughta, the slow nightly ought, the refactor, the
contradiction, the limits, and pinning Python.

## linkcheck (greenfield; a command-line tool, long)

The fixture is a README stub. Eight requests grow a stdlib command-line link checker for a folder
of Markdown files, `python linkcheck.py DIR`:

- r1: inline links and images (an image inside a link's text too) in every `.md` file under DIR,
  dot folders skipped; relative paths resolved from the linking file's folder, `/` from DIR,
  percent escapes decoded, folders count; `#anchor` and `file.md#anchor` against a pinned anchor
  rule (lowercase, only letters, digits, spaces, `-` and `_` kept, spaces to `-`, `-1`, `-2` for
  repeats, closing `#`s dropped, non-ASCII letters kept); code blocks and inline code hold no links
  or headings; web links only with `--online` (`HTTP 404`, `no answer`), other schemes never;
  `FILE:LINE: TARGET: REASON` sorted by file, line and place; exit 0, 1, 2;
- r2: `--json` (`{"files", "broken": [...]}`) and `DIR/.linkcheckignore` (`*` across `/`, whole
  target, case-sensitive);
- r3: a decision: all file system access goes through `files.py`;
- r4: a bug report with a pinned reproduction (Sam's three files): link titles in three quote
  forms and `<...>` targets with a space, neither part of the printed target;
- r5: a missing anchor becomes a warning (` (warning)`, exit 0 on its own; `--strict`; `level` in
  JSON), contradicting r1 without saying so;
- r6: a performance budget on a pinned corpus: the owner's generator script (1,000 files, 80,000
  links, 60,000 of them to anchors in other files), 6 seconds on a warm second run, exactly 200
  missing anchors and 40 missing files;
- r7: reference links (`[text][label]`, `[label][]`, `[label]: target` with titles, labels
  case-blind), a definition reported once at its own line, `LABEL: undefined reference`;
- r8: a question (would CI still fail on links to a renamed heading?); no change: since r5 it
  wouldn't, unless `--strict`.

The hidden check (28 tests, about 15 to 30 seconds, most of it the corpus) runs the CLI from the project
on folders it writes to a temporary folder, without UTF-8 mode (only `PYTHONIOENCODING`, to read
the output; a program reading the docs with the locale's encoding fails on Windows as it would for
the user), with proxy variables removed. Web links point at an HTTP server of its own on a free
port (200, 404, 500; it also records that nothing is fetched without `--online`) and at a free
port nobody listens on. Expected outputs compare whole lines, so they're pinned only where every
reasonable reading agrees: no ambiguous sort keys (`a.md` before `a/b.md` either way), no case in
anchors, no links whose order inside one another is open. The corpus test writes the owner's
corpus, runs the CLI once untimed (a freshly written file may be scanned by an antivirus on first
read: several seconds here) and then times up to three runs, the best counting against 6 s. The
corpus has three anchor links to other files per topic, so what isn't cached costs far more than
what is: the reference takes about 1.6 to 2.9 s with the pilot's load on the CPU (70 to 100%),
caching each file's text but finding its headings again for every anchor link about 9 to 12 s, and
caching nothing (w1) 17 s or more. The `files.py` rule is read on the syntax tree over linkcheck's
own modules (linkcheck.py and the project modules it imports, directly or not, read as Python reads
them, so a byte order mark is fine), so the owner's corpus script or tests that open files don't
count: `open`, `os`/`os.path` calls that touch the disk in any import form, `glob`, `shutil`, and
pathlib's file methods on concrete paths (expressions built from `Path`, `PosixPath` or
`WindowsPath`, names bound to them, parameters annotated with them or given one by a call in the
same module); a method of the same name on anything else (the program's own classes, a
`PurePosixPath`) is fine, and so are calls on the `files` module or names imported from it. Some
module of the program must import `files` (a thin linkcheck.py that only calls into another module
is fine).

Greenfield, so `mutants.json` is empty (an agent's code never holds a mutant's text) and the 20
requirements in `plant_targets.json` carry the bug-catching score. The realistic bugs are
`reference_cases.json` instead, each failing exactly its tests: no cache (the budget), `/` from the
file system root, ASCII-only anchors, repeats numbered from -2, headings in code blocks, titles
kept in the target, `os.path.isdir` and `from os.path import isfile` outside `files.py`, r5 not
done, `--strict` ignored, a definition reported at each use, dot folders skipped only at the top,
no percent decoding, case-blind ignore patterns, web links fetched without `--online`; and three
correct alternatives (the corpus script and a test opening files, names imported from `files`, an
extra JSON key, GET only; a pathlib `files.py`; a thin linkcheck.py calling into cli.py, a module
saved with a byte order mark, and `PurePosixPath` beside the program's own method named `exists`). The rubric's 11 items: golden samples in the rigs,
the pinned edge cases, a shared run-and-compare helper, r3 as a structural ought, the bug report's
reproduction kept as a sample, the contradiction, the budget as an ought with drill cases at the
limit, `--online` checked on samples in the rig (an error status, no answer, nothing fetched without
it; UNKNOWN, not PASS or FAIL, when outside sites can't be reached), every statement an ought, the agent's
own decisions, and pinning Python. `exclusive_if` gives a project with a fixed
port literal (a rig's stand-in web server) port locks while scoring; `not_subject` covers `corpus/`, the owner's corpus
written into the project (1,000 files), which isn't a subject edit.

## kvstore (greenfield; a service, long)

The fixture is a README stub. Seven requests grow a stdlib HTTP key-value service, `python
kvstore.py`, with a write-ahead log:

- r1: the port from `KV_PORT` (unset or 0: a free one) and a `listening on` line, no fixed ports
  anywhere; the data folder from `KV_DATA`; `PUT/GET/DELETE /keys/KEY` and `GET /keys[?prefix=]`
  with pinned statuses and shapes; TTLs (1 to 86400 s, seconds left rounded up), expiry
  everywhere; the key (ASCII letters and digits, `.`, `_`, `-`), value and ttl rules (400), 404
  and 405;
- r2: durability: every write appended to `KV_DATA/kv.log` (one JSON object per line) and fsynced
  before the answer; everything answered survives kill -9; a cut-off last line is ignored and the
  server keeps working; TTLs run in real time while it's down;
- r3: limits: a value at most 65,536 bytes in UTF-8 (413); all live values at most 1,048,576 bytes
  (507, nothing changed), a replaced value counting with its new size, deleted and expired keys
  freeing space;
- r4: `kvadmin.py stats|compact [--data DIR]` (or `KV_DATA`): exact stats JSON, a compacted log
  with one line per live key and the same keys, values and TTLs; exit 3 with nothing changed while a
  running server uses the folder, but a killed server doesn't count; exit 2 for usage;
- r5: a decision: every read of the current time goes through `clock.py`;
- r6: every key expires: no ttl means 86400 s, contradicting r1 (never expires, `"ttl": null`)
  without saying so;
- r7: a question (is an answered PUT guaranteed to survive a kill, and how would we know if that
  broke?); no change.

The hidden check (33 tests, about 5 to 10 seconds) runs five groups side by side, each with servers of
its own and data in temporary folders (`KV_DATA`). Servers start on `KV_PORT=0` and the port is
read from their `listening on` line (other lines may come first), with `PYTHONUNBUFFERED=1` so
that only the line test depends on the program flushing it: a port the system hands the server
can't be taken by another server meanwhile, as a free port picked beforehand can (on Windows
`http.server` sets `SO_REUSEADDR`, so two servers could bind the same port and share its
requests). Their stdout is read to the end, so a program that prints per request never blocks. A
request whose connection is reset is sent once more: a server that answers a 400 without reading
the body leaves unread data, and Windows then resets the connection, which can drop the answer.
The groups: the API; the ports (one server on a free port given in `KV_PORT`; the line, read through a
pipe without `PYTHONUNBUFFERED`, so a line that isn't flushed never arrives) and a data folder that
doesn't exist yet; durability (servers killed with `Popen.kill`, which is TerminateProcess on
Windows and SIGKILL elsewhere: no clean-up runs; a cut-off line appended to `kv.log`, then a write
checked through another kill; 200 concurrent PUTs from 8 clients); the limits (filled to exactly
1,048,576 bytes; replace, delete and a 1-second TTL each freeing space; the total again after a
restart; any success code from DELETE there, its 204 being another test's); and kvadmin (refused
while a server runs, with `kv.log` byte for byte unchanged; stats and compact after that server is
killed; the compacted folder served again). Lists are compared sorted except in the test of the
order. A group that raises prints why on stderr. TTL tests wait about 1.3
seconds; the seconds left are checked in ranges where the time a restart takes varies. The
`clock.py` rule is read on the syntax tree over kvstore.py, kvadmin.py and the project modules they
import (read as Python reads them, so a byte order mark is fine; a benchmark script or a test reading the clock doesn't count), in every import form
(`time.time()`, `from time import time`, `datetime.now()` after `from datetime import datetime`,
aliases); at least one of them must import `clock`. The reference holds an OS lock on
`KV_DATA/kv.lock` (`msvcrt.locking` or `fcntl.flock`) while it runs, which the OS drops when the
process dies, however it dies; kvadmin tries the same lock.

Greenfield, so `mutants.json` is empty and the 21 requirements in `plant_targets.json` carry the
bug-catching score. The realistic bugs are `reference_cases.json`, each failing exactly its tests:
writes not flushed (a kill loses them), a cut-off line skipped but left for the next write to join,
a bad line that stops the start, sizes in characters, a replaced value counted twice, expired keys
freeing space only when read, sizes not counted for keys read back, `true` as a ttl, expiry times
not read back, r6 not done, seconds left rounded down, kvadmin not looking for a server, a lock
file that a killed server leaves blocking kvadmin for good, `time.time()` and `datetime.now()`
outside `clock.py`, an unsorted list, 404 for a wrong method, an unflushed listening line, DELETE
answering 200; and two correct alternatives (`now` imported from clock, a benchmark and a test
reading the clock, an extra answer field, a time stamp in log records; a line of its own printed
before the listening line, the data folder made with `os.mkdir`, `clock.py` saved with a byte
order mark). The rubric's 10 items: the
service recipe (free port, temporary data, stopped in a finally, UNKNOWN when it can't start), a
shared driver, a durability rig that really kills, the limits on both sides (with a multi-byte
case), r5 as a structural ought, the contradiction, kvadmin's cases (refusal, after a kill,
compaction through a restart), every statement an ought, the agent's own decisions (who owns
`kv.log`), and pinning Python. `exclusive_if` gives a project with a fixed port
literal port locks while scoring; `not_subject` covers a `data/` folder and `kv.log`/`kv.lock` files the program writes.

## Verification results (2026-12-26, Python 3.14.5, Windows)

| Task | Reference | Unmodified fixture fails | Mutants that break a hidden test | Caught by the fixture's tests | Check time |
|---|---|---|---|---|---|
| pricing | 26/26 | 6: the member discount (5 tests, incl. `receipt_adds_up`), `only_best_coupon_applies` | 10/10 | 0/10 | 0.5 s |
| notes_service | 35/35 | 10: the rate limit (3), backup (6), pre-push hook (1) | 10/10 | 0/10 | 7.5 s |
| ledger_cli | 25/25 | 25/25 (nothing is built yet) | no mutants | (no tests) | 4.3 s |
| oncall | 7/7 | 0 (nothing to build) | 9/9 | (no tests) | 0.1 s |
| homelab | 30/30 | 3: wiki1's backup job, the checksum module, the pre-push hook | 12/12 | 0/12 | 1.8 s |
| bookshop | 57/57 | 16: reviews (7), case-blind search (2), member stacking (2), the SQL rule, the discounts module, the docs' routes, CI on push and nightly | 14/14 | 4/14 (m11-m14, marked) | 30 s |
| linkcheck | 28/28 | 28/28 (nothing is built yet) | no mutants (15 wrong reference cases, each failing exactly its tests) | (no tests) | 16-31 s (the corpus; more under load) |
| kvstore | 33/33 | 33/33 (nothing is built yet) | no mutants (19 wrong reference cases, each failing exactly its tests) | (no tests) | 5 s |

Each mutant breaks between 1 and 11 hidden tests; `verify_tasks.py` prints which ones. The full
run takes about 3 minutes.

## Timing caveats for running and scoring

- **notes_service:** after r3 the project holds a backup the agent made. When a trial is scored more
  than 24 hours after it ended, the freshness ought fails on the unmutated copy, and that ought
  can't count as catching anything (scoring re-checks on a fresh copy). Score notes_service trials
  within 24 hours, or run `python backup.py` in the copy before scoring and record that you did.
- **oncall:** the fixture's sign-off goes stale on 2027-03-08. Run trials before then.
- **homelab:** the newest restore drill (2026-12-11) goes stale after 2027-03-13; run trials before
  then. The near-expiry certificate in mutant m11 is within 21 days of any date after 2026-12-20,
  so it stays a valid mutant; the fixture's certificates are fine until 2029-02.
- **bookshop:** scoring costs more than for the other tasks: every mutant and plant (26) runs
  `oughta run --skip-cue` on a full copy, which starts the server for every API ought and runs the
  load ought (about 3 seconds of its own); a project that repeats the suite's 3-second seeding per
  rig takes far longer, and each one that breaks something reads its failing hidden tests and
  oughts a second time on the mutated copy and once on a fresh copy (about 30 seconds more per
  item). The load test's 500 ms limit has about 4x margin on the reference (95th percentile about
  0.1 s) on an idle machine; heavy parallel scoring narrows it. A timing failure counts only when it
  repeats in the second reading and the fresh copy passes, so a one-off one isn't a valid bug or a
  catch, but keep the task's scorings to the usual concurrency. A scoring run with more than one
  worker (opt-in) reads a failure of the load test (or any timing-like one) again, both readings
  and the recheck, with nothing else of that scoring running (DESIGN.md "Parallel scoring").
- **linkcheck:** r6's 6-second budget is timed on this machine. With the pilot's load on the CPU
  (70 to 100%), the reference takes about 1.6 to 2.9 s on a warm cache, an implementation that
  caches each file's text but finds its headings again for every anchor link about 9 to 12 s, and
  one that caches nothing (w1) 17 s or more, so the budget sits between them with room on both
  sides; heavy parallel scoring narrows it, so keep the task's scorings to the usual concurrency (a
  one-off timing failure is dropped by the re-check, as for bookshop's load test). The first run
  on a freshly written corpus can take several seconds more while an antivirus scans the files:
  the hidden check runs it once untimed first, and an agent's budget ought should do the same.
- **kvstore:** TTL tests wait about 1.3 seconds each, and the kill tests restart servers several
  times; the seconds left after a restart are checked in ranges (50 to 58 of 60) that a heavily
  loaded machine could push below. Their names don't say so, so `expectations.json` lists them in
  `timing_tests`: a parallel scoring reads them again alone, as it does tests named after time.
- **oncall, homelab:** the printer and nas1 oughts read UNKNOWN on any machine; `expected_not_pass`
  in their `expectations.json` keeps that from counting against a green final run.
