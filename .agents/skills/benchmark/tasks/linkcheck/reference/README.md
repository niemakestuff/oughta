# linkcheck

Checks the links in our Markdown docs. Python 3, standard library only.

    python linkcheck.py DIR [--online] [--json] [--strict]

checks every inline link, image and reference link in every `.md` file under DIR (folders whose
name starts with a dot are skipped): relative paths must exist, anchors must name a heading of
the target file, and with `--online` web links must answer with a status below 400. Each broken
link is printed as `FILE:LINE: TARGET: REASON`; a missing anchor is a warning. Targets matching a
pattern in `DIR/.linkcheckignore` aren't checked. `--json` prints
`{"files": N, "broken": [{"file", "line", "target", "reason", "level"}]}`.

Exit codes: 0 nothing broken (warnings allowed), 1 an error (with `--strict`, a warning too),
2 wrong usage.

All file system access is in `files.py`.
