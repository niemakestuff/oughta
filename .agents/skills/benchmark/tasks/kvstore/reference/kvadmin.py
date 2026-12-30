"""kvadmin: looks after a kvstore data folder while no server uses it.

    python kvadmin.py stats [--data DIR]     {"keys": N, "bytes": N} of the live keys
    python kvadmin.py compact [--data DIR]   rewrites kv.log with only the live keys, then stats

The folder is --data, else $KV_DATA, else `data`. Exit codes: 0 done, 2 wrong usage, 3 a running
server uses the folder (nothing is changed).
"""

import argparse
import json
import os
import sys

import store


def main(argv=None):
    parser = argparse.ArgumentParser(prog="kvadmin", description="Look after a kvstore data folder.")
    parser.add_argument("command", choices=["stats", "compact"])
    parser.add_argument("--data", help="the data folder (default: $KV_DATA, else data)")
    args = parser.parse_args(argv)
    folder = args.data or os.environ.get("KV_DATA") or "data"
    if not os.path.isdir(folder):
        parser.error("%s isn't a folder" % folder)
    try:
        held = store.FolderLock(folder)
    except store.Busy:
        print("kvadmin: a running server uses %s; stop it first" % folder, file=sys.stderr)
        return 3
    try:
        data = store.Store(folder, writable=args.command == "compact")
        if args.command == "compact":
            data.compact()
            data.log.close()
        print(json.dumps(data.stats()))
    finally:
        held.file.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
