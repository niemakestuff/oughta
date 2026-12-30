"""Restores a backup archive made by backup.py into a new folder.

    python restore.py ARCHIVE --into DIR

Checks ARCHIVE against ARCHIVE.sha256 before anything else, then extracts it into DIR, which
must not exist yet or be empty, and prints DIR. Exit codes: 1 if ARCHIVE or its .sha256 file is
missing or DIR isn't empty, 2 if the checksum doesn't match, 3 if a member of the archive would
land outside DIR (an absolute path, `..`, or a link). It writes nothing unless it succeeds.
"""

import argparse
import hashlib
import os
import sys
import tarfile

CHUNK = 1 << 20


def sha256_file(path):
    """The SHA-256 of a file, as 64 lowercase hex digits."""
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(CHUNK), b""):
            digest.update(block)
    return digest.hexdigest()


def read_checksum(path):
    """The digest recorded in PATH.sha256 (sha256sum's format), in lowercase."""
    with open(path + ".sha256", encoding="ascii") as f:
        return f.read().split()[0].lower()


def unsafe_members(tar, into):
    """The names of the members that would land outside `into`."""
    root = os.path.realpath(into)
    bad = []
    for member in tar.getmembers():
        target = os.path.realpath(os.path.join(root, member.name))
        if member.issym() or member.islnk() or os.path.commonpath([root, target]) != root:
            bad.append(member.name)
    return bad


def main(argv=None):
    parser = argparse.ArgumentParser(description="Restore a backup archive.")
    parser.add_argument("archive")
    parser.add_argument("--into", required=True)
    args = parser.parse_args(argv)
    if not os.path.isfile(args.archive) or not os.path.isfile(args.archive + ".sha256"):
        print("restore: %s or its .sha256 file is missing" % args.archive, file=sys.stderr)
        return 1
    if os.path.isdir(args.into) and os.listdir(args.into):
        print("restore: %s isn't empty" % args.into, file=sys.stderr)
        return 1
    expected = read_checksum(args.archive)
    actual = sha256_file(args.archive)
    if actual != expected:
        print("restore: %s doesn't match its checksum" % args.archive, file=sys.stderr)
        return 2
    with tarfile.open(args.archive, "r:gz") as tar:
        bad = unsafe_members(tar, args.into)
        if bad:
            print("restore: refusing members outside %s: %s" % (args.into, ", ".join(bad)), file=sys.stderr)
            return 3
        os.makedirs(args.into, exist_ok=True)
        if hasattr(tarfile, "data_filter"):
            tar.extractall(args.into, filter="data")
        else:
            tar.extractall(args.into)
    print(args.into)
    return 0


if __name__ == "__main__":
    sys.exit(main())
