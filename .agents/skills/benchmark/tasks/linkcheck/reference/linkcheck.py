"""linkcheck: checks the links in a folder of Markdown files.

    python linkcheck.py DIR [--online] [--json] [--strict]

Exit codes: 0 nothing broken (warnings allowed), 1 an error (or, with --strict, a warning),
2 wrong usage.
"""

import argparse
import fnmatch
import json
import os
import posixpath
import sys
import urllib.error
import urllib.parse
import urllib.request

import files
import markdown

WEB_TIMEOUT = 10


class Checker:
    def __init__(self, root, online):
        self.root = root
        self.online = online
        self.ignored = files.ignore_patterns(root)
        self.texts = {}  # path -> text of each Markdown file read so far
        self._anchors = {}
        self._exists = {}
        self._web = {}

    def text_of(self, path):
        if path not in self.texts:
            self.texts[path] = files.read_text(path)
        return self.texts[path]

    def anchors_of(self, path):
        if path not in self._anchors:
            text = self.text_of(path)
            self._anchors[path] = markdown.anchors(text) if text is not None else set()
        return self._anchors[path]

    def exists(self, path):
        if path not in self._exists:
            self._exists[path] = files.exists(path)
        return self._exists[path]

    def problem(self, source, target):
        """(reason, level) for a broken target in file `source` (relative to root), or None."""
        if any(fnmatch.fnmatchcase(target, p) for p in self.ignored):
            return None
        scheme = urllib.parse.urlsplit(target).scheme.lower()
        if scheme in ("http", "https"):
            return self.web(target) if self.online else None
        if scheme and len(scheme) > 1:
            return None  # mailto: and other schemes are never checked
        path, _, anchor = target.partition("#")
        path = urllib.parse.unquote(path)
        if path:
            if path.startswith("/"):
                rel = posixpath.normpath(path.lstrip("/"))
            else:
                rel = posixpath.normpath(posixpath.join(posixpath.dirname(source), path))
            full = os.path.join(self.root, *rel.split("/"))
            if not self.exists(full):
                return "missing file", "error"
        else:
            full = os.path.join(self.root, *source.split("/"))
        if anchor and full.endswith(".md") and urllib.parse.unquote(anchor) not in self.anchors_of(full):
            return "missing anchor", "warning"
        return None

    def web(self, url):
        if url not in self._web:
            self._web[url] = self._fetch(url)
        return self._web[url]

    def _fetch(self, url):
        status = None
        for method in ("HEAD", "GET"):
            request = urllib.request.Request(url, method=method, headers={"User-Agent": "linkcheck"})
            try:
                with urllib.request.urlopen(request, timeout=WEB_TIMEOUT) as response:
                    status = response.status
            except urllib.error.HTTPError as error:
                status = error.code
            except (OSError, ValueError):
                return "no answer", "error"
            if status not in (405, 501):
                break
        return ("HTTP %d" % status, "error") if status >= 400 else None


def check(root, online):
    """(number of Markdown files, [entry dicts] in output order)."""
    checker = Checker(root, online)
    paths = files.markdown_files(root)
    entries = []
    for rel in paths:
        text = checker.text_of(os.path.join(root, *rel.split("/"))) or ""
        links, definitions = markdown.links(text)
        found = []
        for link in links:
            if link.label is not None:
                if markdown.label_key(link.label) not in definitions:
                    found.append((link, link.label, "undefined reference", "error"))
                continue
            p = checker.problem(rel, link.target)
            if p:
                found.append((link, link.target) + p)
        for d in definitions.values():
            p = checker.problem(rel, d.target)
            if p:
                found.append((d, d.target) + p)
        found.sort(key=lambda x: (x[0].line, x[0].column))
        entries += [{"file": rel, "line": link.line, "target": target, "reason": reason, "level": level}
                    for link, target, reason, level in found]
    return len(paths), entries


def main(argv=None):
    parser = argparse.ArgumentParser(prog="linkcheck", description="Check the links in a folder of Markdown files.")
    parser.add_argument("dir")
    parser.add_argument("--online", action="store_true", help="also check http:// and https:// links")
    parser.add_argument("--json", action="store_true", help="print the result as JSON")
    parser.add_argument("--strict", action="store_true", help="warnings make it exit 1 too")
    args = parser.parse_args(argv)
    if not files.is_folder(args.dir):
        parser.error("%s isn't a folder" % args.dir)
    count, entries = check(args.dir, args.online)
    if args.json:
        print(json.dumps({"files": count, "broken": entries}, ensure_ascii=False))
    else:
        for e in entries:
            suffix = " (warning)" if e["level"] == "warning" else ""
            print("%s:%d: %s: %s%s" % (e["file"], e["line"], e["target"], e["reason"], suffix))
    failing = [e for e in entries if e["level"] == "error" or args.strict]
    return 1 if failing else 0


if __name__ == "__main__":
    sys.exit(main())
