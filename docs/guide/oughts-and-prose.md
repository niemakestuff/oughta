# Oughts and prose

An ought is something that ought to be true. The spec, `oughts/`, is a tree of them, written as prose in YAML.

- Every YAML file under `oughts/` is an ought, every directory is an ought, and every key whose value is a map is an ought.
- An ought with a `checked` is **concrete**: it has a rig that checks it, and no children.
- An ought without a `checked` is **abstract**: it has children (none yet while it's WIP) and no rig. Its verdict is the worst of its concrete descendants.

```yaml
# oughts/infra/servers.yaml
intent: The production server is healthy and recoverable.

backups_fresh:
  intent: The newest backup in /mnt/backup is under 26 hours old and not empty.
  checked: once a day, in the morning

disk_has_room:
  intent: Every mounted disk on the web server has at least 15% free space.
  checked: every hour
```

Here `infra` (the directory) and `servers` (the file) are abstract; `backups_fresh` and `disk_has_room` are concrete.

Oughts aren't limited to software. A broad goal is an abstract ought, and its children say what shows it holds:

```yaml
# oughts/company/compliance.yaml
intent: The company stays compliant with the GDPR.

processing_records_reviewed:
  intent: The record of processing activities was reviewed and signed off in the last 12 months.
  checked: every Monday

breaches_reported_within_72_hours:
  intent: >
    Every personal data breach in the incident log was reported to the supervisory authority
    within 72 hours of being found.
  checked: whenever the incident log changes

erasure_requests_answered:
  intent: Every request to erase personal data is answered within one month of arriving.
  checked: once a day
```

Their rigs read what the work leaves behind: a sign-off file, the incident log, an export of the privacy inbox.

## Prose only

The spec holds only three fields: `intent` (what ought to be true), `checked` (when to look; `always` means every run) and `wip` (still being planned). Nothing in it says how to check: that's the rig's job. A concrete intent is specific enough to check ("15% free", "26 hours") and says nothing about the method. An abstract intent states the broader goal its children make checkable.

## Names

An ought's name is its key, or its file or directory name without `.yaml`. Names are unique across the whole spec and are the ought's identity: moving an ought to another file or directory changes nothing else.

More: `oughta help spec` (writing oughts), `oughta help reference/spec-format` (the format).
