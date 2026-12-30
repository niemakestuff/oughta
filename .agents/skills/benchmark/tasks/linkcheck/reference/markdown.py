"""Reading links and headings out of Markdown text. Works on text only; files.py reads the files."""

import re
from collections import namedtuple

Link = namedtuple("Link", "line column target label")  # label set (and target None) for [text][label]

HEADING = re.compile(r"^(#{1,6}) (.*)$")
DEFINITION = re.compile(r"^ {0,3}\[([^\]]+)\]:[ \t]*(.*)$")
CODE_SPAN = re.compile(r"(`+)(.+?)\1")


def lines_outside_code(text):
    """(line number, line) for each line outside fenced code blocks."""
    fenced = False
    for number, line in enumerate(text.splitlines(), start=1):
        if line.startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def slug(heading):
    kept = "".join(c for c in heading.lower() if c.isalnum() or c in " -_")
    return kept.replace(" ", "-")


def anchors(text):
    """The anchors of a Markdown text's headings, with -1, -2, ... for repeated ones."""
    seen = {}
    found = set()
    for _, line in lines_outside_code(text):
        m = HEADING.match(line)
        if not m:
            continue
        title = re.sub(r"(^|\s+)#+\s*$", "", m.group(2)).strip()
        base = slug(title)
        if base in seen:
            seen[base] += 1
            found.add("%s-%d" % (base, seen[base]))
        else:
            seen[base] = 0
            found.add(base)
    return found


def label_key(label):
    return " ".join(label.split()).lower()


def _closing_bracket(line, start):
    """The index of the "]" matching the "[" at start, or -1."""
    depth = 0
    for i in range(start, len(line)):
        if line[i] == "[":
            depth += 1
        elif line[i] == "]":
            depth -= 1
            if depth == 0:
                return i
    return -1


def destination(text, i):
    """Parses `target "title"` from text[i:]: (target, the index after it and its title) or None."""
    n = len(text)
    while i < n and text[i] in " \t":
        i += 1
    if i < n and text[i] == "<":
        end = text.find(">", i + 1)
        if end < 0:
            return None
        target = text[i + 1:end]
        i = end + 1
    else:
        start, depth = i, 0
        while i < n and text[i] not in " \t":
            if text[i] == "(":
                depth += 1
            elif text[i] == ")":
                if depth == 0:
                    break
                depth -= 1
            i += 1
        target = text[start:i]
    while i < n and text[i] in " \t":
        i += 1
    if i < n and text[i] in "\"'(":
        close = ")" if text[i] == "(" else text[i]
        end = text.find(close, i + 1)
        if end < 0:
            return None
        i = end + 1
        while i < n and text[i] in " \t":
            i += 1
    return target, i


def links(text):
    """(links, definitions): every inline link, image and reference link outside code, and
    {label key: Link} for each reference definition (the first one counts)."""
    found, definitions = [], {}
    for number, line in lines_outside_code(text):
        line = CODE_SPAN.sub(lambda m: " " * len(m.group(0)), line)
        d = DEFINITION.match(line)
        if d:
            parsed = destination(d.group(2), 0)
            if parsed and parsed[0]:
                definitions.setdefault(label_key(d.group(1)), Link(number, d.start(1), parsed[0], None))
            continue
        for start in [i for i, c in enumerate(line) if c == "["]:
            end = _closing_bracket(line, start)
            if end < 0:
                continue
            after = line[end + 1:end + 2]
            if after == "(":
                parsed = destination(line, end + 2)
                if parsed and line[parsed[1]:parsed[1] + 1] == ")":
                    found.append(Link(number, start, parsed[0], None))
            elif after == "[":
                close = line.find("]", end + 2)
                if close < 0:
                    continue
                label = line[end + 2:close] or line[start + 1:end]
                found.append(Link(number, start, None, label))
    return found, definitions
