"""All of linkcheck's file system access: nothing else opens, reads, lists or checks for files."""

import os

IGNORE_FILE = ".linkcheckignore"


def is_folder(path):
    return os.path.isdir(path)


def exists(path):
    return os.path.exists(path)


def markdown_files(root):
    """The .md files under root, as paths relative to it with "/", sorted; folders whose name
    starts with a dot are skipped."""
    found = []
    for folder, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if not d.startswith(".")]
        for name in names:
            if name.endswith(".md") and os.path.isfile(os.path.join(folder, name)):
                found.append(os.path.relpath(os.path.join(folder, name), root).replace(os.sep, "/"))
    return sorted(found)


def read_text(path):
    """A UTF-8 file's text (a byte order mark dropped), or None if it can't be read."""
    try:
        with open(path, encoding="utf-8-sig", errors="replace") as f:
            return f.read()
    except OSError:
        return None


def ignore_patterns(root):
    """The patterns in root's ignore file: blank lines and # comments skipped."""
    path = os.path.join(root, IGNORE_FILE)
    if not os.path.isfile(path):
        return []
    text = read_text(path) or ""
    return [line.strip() for line in text.splitlines() if line.strip() and not line.strip().startswith("#")]
