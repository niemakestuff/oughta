#!/bin/sh
# Copies the database dump to the backup disk.
set -eu
dump="/var/lib/app/db.dump"
target="/mnt/backup/db-$(date +%F).dump"
cp "$dump" "$target"
