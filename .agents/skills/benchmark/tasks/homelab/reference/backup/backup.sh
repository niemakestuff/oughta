#!/bin/sh
# Nightly database backup, run from cron on each db host:  backup.sh HOST
#
# Dumps every database into a staging folder, archives it with backup.py and copies the archive
# and its checksum to nas1:/srv/backups. See docs/runbook.md, "Backups".
set -eu

host="$1"
here="$(cd "$(dirname "$0")" && pwd)"
work="/var/lib/homelab-backup"
nas="ops@nas1.home.arpa:/srv/backups/"

rm -rf "$work/staging"
mkdir -p "$work/staging" "$work/outbox"
pg_dumpall --clean --if-exists > "$work/staging/all.sql"
archive="$(python3 "$here/backup.py" create --host "$host" --source "$work/staging" --dest "$work/outbox")"
rsync --archive --remove-source-files "$archive" "$archive.sha256" "$nas"
rm -rf "$work/staging"
