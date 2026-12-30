# Restore drills

Once a quarter one of us restores the newest db1 backup on a spare machine, checks that Gitea,
Grafana and the wiki start against it, and signs it off here: the date, who did it, the result
(`ok` or `failed`) and notes. Newest first. Only a drill whose result is `ok` counts as a sign-off;
a failed drill is redone once it's fixed.

| Date | Who | Result | Notes |
|---|---|---|---|
| 2026-12-11 | marta | ok | db1-20261211T021500Z, restored in 14 minutes |
| 2026-09-04 | jonas | ok | db1-20260904T021500Z, restored in 12 minutes |
| 2026-06-15 | marta | ok | redone after fixing the checksum step in backup.sh |
| 2026-06-12 | marta | failed | db1-20260612T021500Z didn't match its checksum: backup.sh wrote it before the archive was complete |
| 2026-03-06 | jonas | ok | db1-20260306T021500Z, restored in 11 minutes |
