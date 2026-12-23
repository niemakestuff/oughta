# JSON output

`oughta run`, `oughta drill`, `oughta status` and `oughta history` take `--format json`: they print one indented JSON object on standard output instead of their human output, with the same exit code. A field is always there unless its row says when. Times are RFC 3339 in UTC, ending in `Z`; durations are whole milliseconds. Text keeps every character the project or a rig gave it, control characters included.

## run and drill

One row per ought, in the order human output shows them.

| Field | Value |
|---|---|
| `oughts` | The rows. |
| `summary` | The summary line, as human output ends with it. |
| `oughts[].name` | The ought's name. |
| `oughts[].drift` | `OK`, `WIP`, `MISSING`, `STALE`, `MODIFIED`, `BROKEN` or `ORPHAN`. |
| `oughts[].passing` | Whether the row counts as verified. |
| `oughts[].result` | `not_run`, `read`, `skipped` (the cue said not now), `busy` (another run was reading it) or `drilled`. |
| `oughts[].code` | `not_run` rows: the error code of the reason it wasn't run. Left out for a `WIP` ought with no lock entry. |
| `oughts[].message` | With `code`: the message, without its code. |
| `oughts[].verdict` | `read` rows: `PASS`, `FAIL`, `UNKNOWN` or `ERROR`. `skipped` and `busy` rows: the last verdict that counts, or `null`. |
| `oughts[].reason` | `read` rows: the verdict's reason, `""` for `PASS`. `drilled` rows: why the drill probe couldn't run, instead of `mismatches`. |
| `oughts[].cue_ms` | `read`, `skipped` and `busy` rows: how long the cue took, or `null` when no cue ran. |
| `oughts[].probe_ms` | `read` rows: how long the probe took. |
| `oughts[].output` | `read` and `drilled` rows: what the rig printed with `print()`. |
| `oughts[].outside_tests` | `read` rows: the tests outside the hashing boundary the probe ran, as the line human output adds under the ought names them; `[]` when none. |
| `oughts[].read_at` | `skipped` and `busy` rows: when the last verdict that counts was read, or `null`. |
| `oughts[].mismatches` | `drilled` rows whose drill probe ran: the cases that didn't get their expected kind, `[]` when every case did (`DRILL PASS`). |
| `oughts[].mismatches[].case` | The case's number, counting from 1. |
| `oughts[].mismatches[].expected` | The kind the case expects. |
| `oughts[].mismatches[].expected_reason_contains` | The text the case expects in the reason, or `null`. |
| `oughts[].mismatches[].got` | The kind the drill probe returned. |
| `oughts[].mismatches[].reason` | The reason it returned. |
| `oughts[].detail` | Last, when human output adds a detail to the row: a `not_run` row's drift detail, such as a `BROKEN` rig's error with its location, or a `skipped` or `busy` row's last reason unless `PASS`. |

A `drilled` row is `DRILL PASS` when `mismatches` is empty, `DRILL FAIL` when it isn't, and `ERROR` when it has `reason` instead.

## status

| Field | Value |
|---|---|
| `oughts` | Every ought shown, once, as a flat list in tree order. |
| `orphans` | The names of orphans: lock entries and rig folders with no concrete ought. `[]` when targets are given. |
| `oughts[].name` | The ought's name. |
| `oughts[].kind` | `concrete` or `abstract`. |
| `oughts[].parent` | The parent's name, or `null` at the top. |
| `oughts[].drift` | Concrete entries: the drift. |
| `oughts[].verdict` | Concrete entries: the last verdict that counts, or `null`. Abstract entries: the derived verdict. |
| `oughts[].intent` | The intent, whitespace collapsed; `""` for a directory. |
| `oughts[].checked` | Concrete entries: the `checked` text, or `null` without one. |
| `oughts[].needs` | `MISSING` and `STALE` entries: what to build, `probe` (the intent is new or changed) and `cue` (`checked` is new or changed). |
| `oughts[].rig_exists` | Concrete entries with any drift but `OK` and `WIP`: whether the rig folder exists. |
| `oughts[].detail` | Last, when the entry's human line has a detail: why it drifts, `not read yet`, or for an abstract ought why it's `UNKNOWN`. |

## history

| Field | Value |
|---|---|
| `history` | One entry per selected ought. |
| `history[].name` | The ought's name. |
| `history[].readings` | Its last readings, oldest first, `[]` when there are none. |
| `history[].readings[].verdict` | `PASS`, `FAIL`, `UNKNOWN` or `ERROR`. |
| `history[].readings[].reason` | The verdict's reason, `""` for `PASS`. |
| `history[].readings[].cue_ms` | How long the cue took, or `null` when no cue ran. |
| `history[].readings[].probe_ms` | How long the probe took, or `null` when the cue skipped it. |
| `history[].readings[].read_at` | When it was read. |
| `history[].readings[].intent_hash` | The intent's hash it was read under. |
| `history[].readings[].checked_hash` | The `checked` hash it was read under. |
| `history[].readings[].rig_hash` | The rig's hash it was read under. |

With `--stats`:

| Field | Value |
|---|---|
| `stats` | One entry per selected ought. |
| `stats[].name` | The ought's name. |
| `stats[].stats` | One entry per rig version among its last readings with a probe time, `[]` when there are none. |
| `stats[].stats[].rig_hash` | The rig's hash. |
| `stats[].stats[].readings` | How many readings with a probe time it has. |
| `stats[].stats[].last_probe_ms` | The last probe time. |
| `stats[].stats[].median_probe_ms` | The median probe time. |
| `stats[].stats[].maximum_probe_ms` | The longest probe time. |

## Errors

When one of these commands stops with an error, standard output gets this object on one line, and standard error the whole message.

| Field | Value |
|---|---|
| `error` | The error. |
| `error.code` | Its code, such as `E0301`; `oughta help CODE` explains it. |
| `error.message` | The message, without its code. |
