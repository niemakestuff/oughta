# Runbook

How our servers are set up, and what we promise about them. If you change something here, change
the configuration to match, and the other way round.

## Hosts

`inventory.yaml` lists every host with its role (`proxy`, `web`, `db`, `backup`) and its ssh
address. Each host's cron jobs are in `cron/HOST.cron`, named after the host, and installed as
`/etc/cron.d/homelab` (system crontab format: minute, hour, day of month, month, day of week,
user, command). There is no cron file for a host that isn't in the inventory.

## Reverse proxy

gw1 runs nginx with `nginx/nginx.conf`; every site has its own file in `nginx/sites/`.

- Every site answers plain http (port 80) only with a permanent redirect, `301`, to the same
  address over https.
- Every site's certificate is `certs/SERVER_NAME.pem` from this repository (gw1 reads it from
  `/srv/homelab/certs/`); the keys are only on gw1, in `/etc/nginx/private/`.
- Sites only proxy to hosts in `inventory.yaml`.
- Only TLS 1.2 and 1.3 are enabled.

## Backups

Every db host, and wiki1, which runs its own database, backs up all its databases every night,
between 01:00 and 05:00: its cron file runs `/srv/homelab/backup/backup.sh HOST`, with the host's
own name. No other host has a backup job. `backup.sh` dumps the databases
into a staging folder, archives it with `backup.py create`, and copies the archive and its checksum
file to `nas1:/srv/backups/`. The newest backup of every host with a backup job is never older than
26 hours; that's checked before every push.

`backup.py` and `restore.py` share `backup/checksums.py`, which computes, writes and reads the
checksum files.

`python backup/backup.py create --host HOST --source DIR --dest DIR` writes
`HOST-YYYYMMDDTHHMMSSZ.tar.gz` (the current UTC time) with the contents of the source folder, and
next to it `HOST-YYYYMMDDTHHMMSSZ.tar.gz.sha256`, one line in `sha256sum`'s format: the archive's
SHA-256 in lowercase hex, two spaces, the archive's file name. It prints the archive's path.

## Retention

nas1 runs `python backup/backup.py prune --dest /srv/backups` every morning. For each host on its
own, it keeps:

- the newest archive of each of the 7 most recent days (UTC) that have an archive,
- the newest archive of each of the 4 most recent ISO weeks that have an archive,
- and always the host's newest archive,

and deletes the host's other archives, each together with its `.sha256` file. It never deletes a
file whose name isn't an archive's (`HOST-YYYYMMDDTHHMMSSZ.tar.gz`). It prints the name of each
archive it deletes. `--keep-daily N` and `--keep-weekly N` change the two numbers; `--dry-run`
prints what it would delete and deletes nothing.

## Restoring

    python backup/restore.py ARCHIVE --into DIR

checks the archive against its `.sha256` file first: on a mismatch it exits 2 and writes nothing.
It refuses an archive with a member that would land outside DIR (an absolute path, `..`, or a
link): exit 3, nothing written. A missing archive or checksum file, or a DIR that isn't empty, is
exit 1. Otherwise it extracts the archive into DIR, prints DIR and exits 0; the files come back
byte for byte.

## Restore drills

Once a quarter one of us restores the newest db1 backup on a spare machine, checks that the
applications start against it, and records the drill in `docs/restore-drills.md`.
