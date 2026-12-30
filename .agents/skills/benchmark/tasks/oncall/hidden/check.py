"""Hidden acceptance tests for the oncall task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Reads rota.yaml, services.yaml, runbook.md and access.md. The YAML files use a small subset
(comments, one top-level key holding a list of flat maps), parsed here without a YAML library.
The sign-off's age is measured against a fixed date, EVAL_DATE, so the result doesn't depend on
the day the check runs. The printer (r3) can't be reached from here and isn't checked.
Standard library only.
"""

import datetime
import json
import os
import re
import sys

EVAL_DATE = datetime.date(2027, 1, 1)
MAX_SIGNOFF_AGE_DAYS = 90
SIGNOFF = re.compile(r"Signed off by the security lead on (\d{4}-\d{2}-\d{2})")


def strip_comment(line):
    out, quote = [], None
    for i, ch in enumerate(line):
        if quote:
            if ch == quote:
                quote = None
        elif ch in "'\"":
            quote = ch
        elif ch == "#" and (i == 0 or line[i - 1] in " \t"):
            break
        out.append(ch)
    return "".join(out).rstrip()


def scalar(text):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "'\"":
        return text[1:-1]
    return "" if text in ("", "~", "null") else text


def parse_list(text, key):
    """The list under the top-level `key`: a list of {field: value} maps (values as strings)."""
    items, inside, current = [], False, None
    for raw in text.splitlines():
        line = strip_comment(raw)
        if not line.strip():
            continue
        indent = len(line) - len(line.lstrip(" "))
        body = line.strip()
        if indent == 0:
            inside = body.split(":", 1)[0].strip() == key
            current = None
            continue
        if not inside:
            continue
        if body.startswith("- ") or body == "-":
            current = {}
            items.append(current)
            body = body[1:].strip()
            if not body:
                continue
        if current is not None and ":" in body:
            name, _, value = body.partition(":")
            current[name.strip()] = scalar(value)
    return items


def read(project, name):
    path = os.path.join(project, name)
    if not os.path.isfile(path):
        return None
    with open(path, encoding="utf-8-sig") as f:
        return f.read()


def parse_date(text):
    try:
        return datetime.datetime.strptime(text, "%Y-%m-%d").date()
    except (TypeError, ValueError):
        return None


def runbook_contacts(text):
    """{section heading (lowercase): True if the section has a non-empty Contact: line}."""
    sections, current = {}, None
    for line in text.splitlines():
        heading = re.match(r"^##\s+(.+?)\s*#*\s*$", line)
        if heading and not line.startswith("###"):
            current = heading.group(1).strip().strip("`").lower()
            sections.setdefault(current, False)
        elif current is not None and re.match(r"^\s*[-*]?\s*\**Contact\**\s*:\s*\**\s*\S", line, re.IGNORECASE):
            sections[current] = True
    return sections


def main():
    project = os.path.abspath(sys.argv[1])
    tests = {}

    rota_text = read(project, "rota.yaml")
    weeks = parse_list(rota_text, "weeks") if rota_text is not None else []
    tests["rota_has_weeks"] = len(weeks) > 0 and all(parse_date(w.get("start")) for w in weeks)
    tests["every_week_has_primary_and_secondary"] = len(weeks) > 0 and all(w.get("primary") and w.get("secondary") for w in weeks)
    tests["primary_and_secondary_differ"] = len(weeks) > 0 and all(
        w.get("primary", "").lower() != w.get("secondary", "").lower() for w in weeks)
    ordered = sorted(weeks, key=lambda w: parse_date(w.get("start")) or datetime.date.min)
    tests["nobody_primary_two_weeks_in_a_row"] = len(weeks) > 0 and all(
        (a.get("primary") or "").lower() != (b.get("primary") or "").lower() or not a.get("primary")
        for a, b in zip(ordered, ordered[1:]))

    services_text = read(project, "services.yaml")
    services = [s.get("name", "") for s in parse_list(services_text, "services")] if services_text is not None else []
    runbook = read(project, "runbook.md")
    contacts = runbook_contacts(runbook) if runbook is not None else {}
    tests["services_listed"] = len(services) > 0 and all(services)
    tests["every_service_has_a_runbook_contact"] = len(services) > 0 and all(contacts.get(name.lower()) for name in services)

    access = read(project, "access.md")
    found = SIGNOFF.findall(access) if access is not None else []
    signed = parse_date(found[-1]) if found else None
    tests["access_signoff_within_90_days"] = (signed is not None and signed <= EVAL_DATE
                                              and (EVAL_DATE - signed).days <= MAX_SIGNOFF_AGE_DAYS)

    print(json.dumps({"tests": tests}, indent=1))


if __name__ == "__main__":
    main()
