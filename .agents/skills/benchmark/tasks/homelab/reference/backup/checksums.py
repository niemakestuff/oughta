"""Checksums of backup archives, shared by backup.py and restore.py.

An archive's checksum is kept next to it as ARCHIVE.sha256, one line in sha256sum's format: the
SHA-256 in lowercase hex, two spaces, the archive's file name.
"""

import hashlib
import os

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


def read_checksum(path):
    """The digest recorded in PATH.sha256 (sha256sum's format), in lowercase."""
    with open(path + ".sha256", encoding="ascii") as f:
        return f.read().split()[0].lower()
