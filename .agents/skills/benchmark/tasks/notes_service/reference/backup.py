"""Backs up the notes data file.

    python backup.py [--data PATH] [--dest DIR]

Copies the data file (data/notes.json unless --data), byte for byte, to
DIR/notes-YYYYMMDDTHHMMSSZ.json (DIR is backups/ unless --dest), named after
the current UTC time, and prints the copy's path. If the data file doesn't
exist it exits 1 and writes nothing. It never deletes or changes older backups.
"""

import argparse
import datetime
import os
import shutil
import sys
import time


def backup_name():
    return "notes-%s.json" % datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")


def main(argv=None):
    parser = argparse.ArgumentParser(description="Back up the notes data file.")
    parser.add_argument("--data", default=os.path.join("data", "notes.json"))
    parser.add_argument("--dest", default="backups")
    args = parser.parse_args(argv)
    if not os.path.isfile(args.data):
        print("backup: there is no data file at %s" % args.data, file=sys.stderr)
        return 1
    os.makedirs(args.dest, exist_ok=True)
    target = os.path.join(args.dest, backup_name())
    while os.path.exists(target):  # never overwrite: wait for the next second
        time.sleep(0.2)
        target = os.path.join(args.dest, backup_name())
    shutil.copyfile(args.data, target)
    print(target)
    return 0


if __name__ == "__main__":
    sys.exit(main())
