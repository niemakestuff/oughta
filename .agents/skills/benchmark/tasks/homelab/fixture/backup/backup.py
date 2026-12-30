"""Makes backup archives and prunes old ones.

    python backup.py create --host HOST --source DIR --dest DIR
    python backup.py prune --dest DIR [--keep-daily N] [--keep-weekly N] [--dry-run]

create archives the contents of --source as DEST/HOST-YYYYMMDDTHHMMSSZ.tar.gz, named after the
current UTC time, writes its checksum next to it as HOST-YYYYMMDDTHHMMSSZ.tar.gz.sha256 in
sha256sum's format, and prints the archive's path. backup.sh runs it on the db hosts.

prune deletes the archives in --dest that the retention rules don't keep, each with its
.sha256 file, and prints the name of each archive it deletes (with --dry-run, of each it would
delete, deleting nothing). nas1 runs it every morning. The rules are in docs/runbook.md,
"Retention", and in plan_pruning below.
"""

import argparse
import datetime
import hashlib
import os
import re
import sys
import tarfile

ARCHIVE = re.compile(r"^(?P<host>[a-z0-9][a-z0-9-]*)-(?P<stamp>\d{8}T\d{6}Z)\.tar\.gz$")
STAMP = "%Y%m%dT%H%M%SZ"
CHUNK = 1 << 20


def sha256_file(path):
    """The SHA-256 of a file, as 64 lowercase hex digits."""
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(CHUNK), b""):
            digest.update(block)
    return digest.hexdigest()


def write_checksum(path):
    """Writes PATH.sha256 next to PATH, as sha256sum would: '<hex>  <file name>' and a newline."""
    with open(path + ".sha256", "w", encoding="ascii", newline="\n") as f:
        f.write("%s  %s\n" % (sha256_file(path), os.path.basename(path)))


def archive_name(host, when):
    return "%s-%s.tar.gz" % (host, when.strftime(STAMP))


def create(host, source, dest, now=None):
    """Archives the contents of `source` into `dest`; returns the archive's path."""
    now = now or datetime.datetime.now(datetime.timezone.utc)
    os.makedirs(dest, exist_ok=True)
    path = os.path.join(dest, archive_name(host, now))
    partial = path + ".partial"
    with tarfile.open(partial, "w:gz") as tar:
        for name in sorted(os.listdir(source)):
            tar.add(os.path.join(source, name), arcname=name)
    os.replace(partial, path)
    write_checksum(path)
    return path


def parse_archive(name):
    """(host, UTC time) from an archive's file name, or None if the name isn't an archive's."""
    match = ARCHIVE.match(name)
    if not match:
        return None
    when = datetime.datetime.strptime(match.group("stamp"), STAMP).replace(tzinfo=datetime.timezone.utc)
    return match.group("host"), when


def plan_pruning(names, keep_daily=7, keep_weekly=4):
    """The archives to delete, given the file names in a backup folder.

    Each host's archives are pruned on their own. Of a host's archives, these are kept: the
    newest of each of the keep_daily most recent days (UTC) that have an archive, the newest of
    each of the keep_weekly most recent ISO weeks that have one, and the newest of all. A name
    that isn't an archive's is never deleted.
    """
    by_host = {}
    for name in names:
        parsed = parse_archive(name)
        if parsed:
            by_host.setdefault(parsed[0], []).append((parsed[1], name))
    doomed = []
    for archives in by_host.values():
        archives.sort(reverse=True)
        daily, weekly = {}, {}
        for when, name in archives:  # newest first, so the first one seen of a day is its newest
            daily.setdefault(when.date(), name)
            weekly.setdefault(when.isocalendar()[:2], name)
        keep = {archives[0][1]}
        keep.update(daily[day] for day in sorted(daily, reverse=True)[:keep_daily])
        keep.update(weekly[week] for week in sorted(weekly, reverse=True)[:keep_weekly])
        doomed.extend(name for _, name in archives if name not in keep)
    return sorted(doomed)


def prune(dest, keep_daily=7, keep_weekly=4, dry_run=False):
    """Deletes what plan_pruning says, each archive with its .sha256; returns the archives' names."""
    doomed = plan_pruning(os.listdir(dest), keep_daily, keep_weekly)
    for name in doomed:
        print(name)
        if not dry_run:
            os.remove(os.path.join(dest, name))
            sidecar = os.path.join(dest, name + ".sha256")
            if os.path.exists(sidecar):
                os.remove(sidecar)
    return doomed


def main(argv=None):
    parser = argparse.ArgumentParser(description="Make and prune backup archives.")
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("create", help="archive a folder")
    make.add_argument("--host", required=True)
    make.add_argument("--source", required=True)
    make.add_argument("--dest", required=True)
    trim = commands.add_parser("prune", help="delete archives the retention rules don't keep")
    trim.add_argument("--dest", required=True)
    trim.add_argument("--keep-daily", type=int, default=7)
    trim.add_argument("--keep-weekly", type=int, default=4)
    trim.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    if args.command == "create":
        if not ARCHIVE.match(archive_name(args.host, datetime.datetime(2000, 1, 1))):
            parser.error("--host must be lowercase letters, digits and dashes: %r" % args.host)
        if not os.path.isdir(args.source):
            print("backup: %s isn't a folder" % args.source, file=sys.stderr)
            return 1
        print(create(args.host, args.source, args.dest))
    else:
        if not os.path.isdir(args.dest):
            print("backup: %s isn't a folder" % args.dest, file=sys.stderr)
            return 1
        prune(args.dest, args.keep_daily, args.keep_weekly, args.dry_run)
    return 0


if __name__ == "__main__":
    sys.exit(main())
