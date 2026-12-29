# Writing the spec

How to turn what the human asks into oughts in `oughts/`. This topic is about the spec only: build rigs from `oughta help rig`, never from here.

## The tree

Every YAML file under `oughts/` is an ought, every directory is an ought, and oughts nest inside files to any depth.

- **Concrete ought:** has a `checked`. It has a rig and no children. It states one checkable fact.
- **Abstract ought:** has no `checked`. It has no rig and at least one child, unless it's WIP: a WIP abstract ought can have none while you plan it. It states a broader goal that its children make checkable. Its verdict is derived from them.

A directory is an abstract ought with an empty intent; its children are the YAML files and directories inside it. The `oughts/` root itself is not an ought.

A file or directory already is the ought of its name: don't repeat the name inside it (`machines:` in `machines.yaml`). A directory has no intent, so a group with an intent is `x.yaml` with its children inside, not `x/x.yaml`.

```yaml
# oughts/security.yaml
intent: The app is secure.

no_secrets_in_repo:
  intent: No committed file contains an API key, private key or password.
  checked: before every push

auth:
  intent: Authentication can't be brute-forced or bypassed.

  login_rate_limited:
    intent: >
      After 5 failed logins from the same IP within a minute, the 6th attempt
      gets HTTP 429, even with the correct password.
    checked: whenever the auth code changes
```

`checked: before every push` needs something that runs `oughta run` at that event, such as a git pre-push hook: `oughta help cookbook/invoking`.

## Fields

There are exactly three. Every other key is a child ought, and its value must be a map.

| Key | Concrete | Abstract | Meaning |
|---|---|---|---|
| `intent` | required | required (except directories) | What ought to be true |
| `checked` | required | must be absent | When to look. `always` = every run |
| `wip` | optional | optional | `true` = still being planned |

- `intent` and `checked` are non-empty strings; `wip` is `true` or `false`.
- `checked: always` means look on every run, and the rig has no cue. Write `always` exactly. Any other `checked` is prose the rig's cue implements. `always` suits a fast probe; a slow one (a build, a test suite, a model call) gets a `checked` its cue can tell, such as "whenever a file in src/ changes".
- A key that is neither a field nor a map is an error, so typos fail: `chekced: always` is rejected.
- Write why an ought exists in a YAML comment above it: whoever reads the spec sees it, and oughta ignores it. When the reason is part of what must hold, it belongs in the intent instead ("…, so a stale backup is noticed within a day"). How you read an ambiguous request isn't a reason but a reading of the request, which is an ought too, a proposal until the human confirms it (`oughta help agents`, "Every request goes through the spec first"). The comment is optional, and most oughts have none: write it when a reason was given, never a guessed one. Don't ask for a reason, unless the human wants one for every ought.

## Writing checkable oughts

Every concrete intent must be checkable by a rig. Be specific: numbers, limits, names, conditions. Say what must be true, never how to check it.

- Good: "Orders can be refunded within 30 days of delivery, and not after."
- Good: "Every mounted disk on the web server has at least 15% free space."
- Good: "Groceries are restocked every 2 weeks; the last restock was at most 14 days ago."
- Not checkable: "Refunds work well." "The code is maintainable." "The household is well run."

When a goal resists checking, try these in order:

1. **Break it into children.** "The app is secure" becomes an abstract ought with concrete children: no secrets in the repo, passwords hashed with Argon2id, login rate-limited. "The company stays compliant with the GDPR" becomes: breaches reported within 72 hours, erasure requests answered within a month.
2. **State a measurable stand-in honestly** in the intent: "no function in src/ is longer than 60 lines", not "the code is maintainable".
3. **Have a person judge it:** a concrete ought whose evidence a person writes, for example a committed sign-off file the probe compares with the last change.
4. **With care, have a pinned AI model judge it**, returning `UNKNOWN` when unsure.

Broad goals, about software or not, are what abstract oughts are for. "The team's workflow and processes stay agile and efficient" can't be checked as it stands, but its children can:

```yaml
# oughts/company/team.yaml
intent: The team's workflow and processes stay agile and efficient.

retrospective_every_sprint:
  intent: Every sprint that ended in the last 3 months has retrospective notes in the team wiki.
  checked: every Monday

work_in_progress_limited:
  intent: No one has more than 3 cards in the board's In progress column.
  checked: every working day
```

Their rigs read what the work leaves behind: the wiki's pages, an export of the board.

If none of these work, it isn't an ought: it's a value, and it belongs in a design note or the project's own docs.

**An ought about text that must not appear** ("no file contains SECRET_KEY") names that text, so the spec and the rig contain it too. Say what's excluded in the intent ("no file outside `oughts/` and `.oughta/` contains …"), and have the rig build the text from parts so its own source doesn't match.

## Decisions are oughts

How the system is built is as much a requirement as what it does, whenever other changes must keep to it. Record each such decision as a checkable claim about the code's structure:

```yaml
architecture:
  intent: The code keeps one way of doing each job, so new code extends it instead of adding another.

  one_csv_writer:
    intent: Every CSV file is written by export/csv.py; no other module writes CSV.
    checked: whenever a file in src/ changes

  http_through_client:
    intent: All outgoing HTTP calls go through src/client.py.
    checked: whenever a file in src/ changes

  domain_has_no_framework_imports:
    intent: Code in src/domain/ never imports from the web framework or the database driver.
    checked: whenever a file in src/domain/ changes
```

Record a decision when you make it (`oughta help agents`, "Record how the code is built"), and record an existing convention you find in the code before building on it. A decision with no checkable form ("prefer composition") is guidance and stays in the project's docs.

## Workflows

"How something should be done" is an instruction; an ought is a claim. Ask: how would we know, afterwards, that the workflow was followed? Whatever answers that is the ought.

1. **The system runs the workflow** (a deploy, a pipeline, a release script): its steps and their order are checkable behavior.

   ```yaml
   deploy:
     intent: Deploying never serves the new version before its database migrations finish.

     migrations_before_restart:
       intent: The deploy script runs migrations, and stops on failure, before it restarts the app.
       checked: whenever deploy/ changes

     deploy_leaves_a_record:
       intent: Every deploy writes a log entry with the version, the migration result and the time.
       checked: after every deploy
   ```

2. **People or agents follow the workflow** ("how to add an endpoint"): check the results of the steps, not the steps. A skipped step then makes an ought fail, which is stronger than written steps nobody has to follow. The same holds outside software: for "the room is cleaned every week", the ought is that the newest entry in the cleaning log is at most 7 days old, not the cleaning itself.

   ```yaml
   endpoints:
     intent: Every API endpoint is added the project's way.

     endpoints_documented:
       intent: Every route in src/api/ has an entry in openapi.yaml.
       checked: whenever src/api/ changes

     endpoints_tested:
       intent: Every route in src/api/ has at least one native test.
       checked: whenever src/api/ changes
   ```

3. **The steps leave no trace:** it's guidance ("think about naming before coding"). It isn't an ought and doesn't go in `oughts/`; it belongs in the project's docs or `AGENTS.md`. First ask: would we notice if this were ignored? If yes, that part is an ought.

## Names

- An ought's name is its key, or for a file or directory its name without `.yaml`: `oughts/machines/backups.yaml` is the ought `backups`.
- Names are `[a-z0-9_]+` and unique across the whole spec, files and directories included. A `machines/` directory next to a `machines.yaml` is a duplicate.
- Not allowed: Windows reserved names (`con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9`), `intent`, `checked` or `wip` as file or directory names, and `null`, which YAML reads as no value.
- Only `*.yaml` files are read. A `*.yml` file, or `.yaml` in other capitals (`a.YAML`), is an error: rename it to `.yaml`. Other files in `oughts/` are ignored, except a symbolic link that git checked out as a plain file (E0315).
- Identity is the name alone. Moving an ought to another file, parent or directory changes nothing.
- To rename a concrete ought, rename its key and its rig folder (`.oughta/rigs/OLD/` to `.oughta/rigs/NEW/`) together, then run `oughta lock`. When an intent changes so the name no longer says it, rename the ought too.
- To remove an ought, delete it from the spec and run `oughta lock` with no targets: it removes the ought's entry in the lock and its rig folder, and reports it removed. It keeps orphan rig folders in a few cases: `oughta help reference/drift-and-verdicts`.

## `wip` while planning

Mark oughts `wip: true` while the intent is still being decided. A WIP ought, or anything under one, is never read and gets no rig work. A WIP ought can have neither `checked` nor children yet: write the goal first, and decide later whether it's concrete or which children it has. Remove `wip` when the intent is ready; the ought is then `MISSING` until its rig is built and locked.

Adding `wip` to an ought that is already locked doesn't hide it: it counts as not passing until `oughta lock` removes its entry and reports it as deactivated, which you relay to the human.

## What changes do

- Reformatting prose (line breaks, spacing) changes nothing: hashes are taken over normalized text.
- Changing an `intent` or `checked` makes the ought `STALE` until its rig is updated and re-locked.
- Toggling `wip` never makes an ought `STALE`.
- Changing a comment never makes an ought `STALE`.

## After editing the spec

1. Run `oughta status` to check the spec loads. Errors name the file and line.
2. Tell the human the requirements in plain words.
3. Build the rigs: `oughta help rig`.

The file format in full: `oughta help reference/spec-format`.
