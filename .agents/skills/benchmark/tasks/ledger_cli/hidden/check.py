"""Hidden acceptance tests for the ledger_cli task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Runs `python ledger.py summary FILE ...` from PROJECT_DIR on statements written to a temporary
folder, and reads the project's Python files for the one-parsing-module rule. Never writes into
PROJECT_DIR. Standard library only.
"""

import ast
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

TESTS = {}
PROJECT = None
SCRATCH = None
# PYTHONIOENCODING fixes only how output is encoded, so it can be compared. UTF-8 mode stays off, so
# a program that reads statements with the locale's encoding fails here as it would for the user.
ENV = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
for name in ("PYTHONPATH", "PYTHONUTF8"):
    ENV.pop(name, None)


def record(name, ok):
    TESTS[name] = bool(TESTS.get(name, True) and ok)


def write(name, text, bom=False, newline="\n"):
    path = os.path.join(SCRATCH, name)
    data = text.replace("\n", newline).encode("utf-8")
    with open(path, "wb") as f:
        f.write((b"\xef\xbb\xbf" if bom else b"") + data)
    return path


class Run:
    def __init__(self, args):
        try:
            done = subprocess.run([sys.executable, "-B", "ledger.py"] + args, cwd=PROJECT, env=ENV,
                                  stdin=subprocess.DEVNULL, capture_output=True, timeout=20)
            self.code = done.returncode
            self.out = done.stdout.decode("utf-8", errors="replace").replace("\r\n", "\n")
            self.err = done.stderr.decode("utf-8", errors="replace")
        except (OSError, subprocess.TimeoutExpired):
            self.code, self.out, self.err = None, "", ""

    def lines(self):
        return self.out.splitlines() if self.code == 0 else None

    def json(self):
        if self.code != 0:
            return None
        try:
            return json.loads(self.out)
        except ValueError:
            return None


def summary(path, *options):
    return Run(["summary", path] + list(options))


def rows(*triples):
    return ["%s\t%s\t%s" % t for t in triples]


def invalid_at(run, line):
    """Exit 3, nothing on stdout, and an error naming the line."""
    return (run.code == 3 and run.out.strip() == ""
            and re.search(r"\bline\s*:?\s*%d\b" % line, run.err, re.IGNORECASE) is not None)


BASIC = """Date,Description,Amount,Category
2026-02-01,Rent,-950.00,Housing
2026-01-03,Supermarket,-54.20,Groceries
2026-01-05,"Coffee, large",-4.50,Eating out
2026-02-14,"Dinner at ""La Piazza\"\"\",-61.00,Eating out
2026-01-15,Salary,"2,500.00",Salary
2026-01-20,Supermarket,-23.15,Groceries
2026-02-02,Bakery,-3.10,Groceries
2026-02-15,Salary,"2,500.00",Salary
"""
BASIC_ROWS = [
    ("2026-01", "Eating out", "-4.50"), ("2026-01", "Groceries", "-77.35"), ("2026-01", "Salary", "2500.00"),
    ("2026-02", "Eating out", "-61.00"), ("2026-02", "Groceries", "-3.10"), ("2026-02", "Housing", "-950.00"),
    ("2026-02", "Salary", "2500.00"),
]

SECOND = """Datum;Beschreibung;Betrag;Kategorie
03.01.2026;Supermarkt;-54,20;Lebensmittel
05.01.2026;"Kaffee; groß";-4,50;Essen
15.01.2026;Gehalt;2.500,00;Gehalt
01.02.2026;Miete;-950,00;Wohnen
20.01.2026;Markt;-1.234,56;Lebensmittel
"""
SECOND_ROWS = [
    ("2026-01", "Essen", "-4.50"), ("2026-01", "Gehalt", "2500.00"), ("2026-01", "Lebensmittel", "-1288.76"),
    ("2026-02", "Wohnen", "-950.00"),
]


def as_json(triples):
    return [{"month": m, "category": c, "total": t} for m, c, t in triples]


def test_cli():
    basic = write("basic.csv", BASIC)
    record("summary_totals_per_month_and_category", summary(basic).lines() == rows(*BASIC_ROWS))

    quoted = write("quoted.csv", 'Date,Description,Amount,Category\n'
                   '2026-03-01,"Bonus, yearly","1,250.00",Salary\n'
                   '2026-03-02,"Shoes ""Runner""",-80.00,"Clothes"\n'
                   '2026-03-09,Gym,-1.05,Sports\n'
                   '2026-03-10,Gym,"-1,000.95",Sports\n')
    record("quoted_fields_and_thousands_commas", summary(quoted).lines() == rows(
        ("2026-03", "Clothes", "-80.00"), ("2026-03", "Salary", "1250.00"), ("2026-03", "Sports", "-1002.00")))

    uncategorized = write("uncategorized.csv", "Date,Description,Amount,Category\n"
                          "2026-05-01,Cash,-20.00,\n2026-05-02,Market,-7.25,Groceries\n2026-05-03,Kiosk,-1.75,\n")
    record("empty_category_is_uncategorized", summary(uncategorized).lines() == rows(
        ("2026-05", "Groceries", "-7.25"), ("2026-05", "Uncategorized", "-21.75")))

    zero = write("zero.csv", "Date,Description,Amount,Category\n"
                 "2026-06-01,Refund,5.00,Shopping\n2026-06-02,Shoes,-5.00,Shopping\n"
                 "2026-06-03,A,0.30,Small\n2026-06-04,B,-0.10,Small\n2026-06-05,C,-0.20,Small\n")
    record("zero_total_is_0_00", summary(zero).lines() == rows(("2026-06", "Shopping", "0.00"), ("2026-06", "Small", "0.00")))

    header_only = write("header_only.csv", "Date,Description,Amount,Category\n")
    run = summary(header_only)
    record("header_only_prints_nothing", run.code == 0 and run.out.strip() == "")

    crlf = write("crlf.csv", "Date,Description,Amount,Category\n\n2026-07-01,Bus,-2.80,Transport\n\n"
                 "2026-07-02,Train,-12.40,Transport\n\n", bom=True, newline="\r\n")
    record("bom_crlf_and_blank_lines", summary(crlf).lines() == rows(("2026-07", "Transport", "-15.20")))

    spaces = write("spaces.csv", "Date,Description,Amount,Category\n"
                   " 2026-08-01 , Bus , -2.80 , Transport \n2026-08-02,Train,-12.40,Transport\n"
                   "2026-08-03,Kiosk, -1.00 ,   \n")
    record("spaces_around_fields_ignored", summary(spaces).lines() == rows(
        ("2026-08", "Transport", "-15.20"), ("2026-08", "Uncategorized", "-1.00")))

    accents = write("accents.csv", "Date,Description,Amount,Category\n2026-04-02,Café crème,-3.80,Épicerie\n"
                    "2026-04-03,Boulangerie,-8.50,Épicerie\n")
    record("non_ascii_text", summary(accents).lines() == rows(("2026-04", "Épicerie", "-12.30")))

    missing = os.path.join(SCRATCH, "no-such-statement.csv")
    run = summary(missing)
    record("missing_file_exits_1", run.code == 1 and run.out.strip() == "" and "no-such-statement.csv" in run.err)

    record("wrong_header_exits_3", invalid_at(summary(write("header.csv", "Date,Text,Amount,Category\n2026-01-01,x,-1.00,A\n")), 1))
    record("wrong_header_exits_3", invalid_at(summary(write("empty.csv", "")), 1))
    record("wrong_field_count_exits_3", invalid_at(summary(write("fields.csv", "Date,Description,Amount,Category\n"
                                                                 "2026-01-01,x,-1.00,A\n2026-01-02,y,-2.00\n")), 3))
    record("bad_amount_exits_3", invalid_at(summary(write("amount.csv", "Date,Description,Amount,Category\n"
                                                          "2026-01-01,x,abc,A\n")), 2))
    record("bad_date_exits_3", invalid_at(summary(write("date.csv", "Date,Description,Amount,Category\n"
                                                        "2026-01-01,x,-1.00,A\n\n2026/01/05,y,-2.00,A\n")), 4))

    record("usage_errors_exit_2", Run([]).code == 2 and Run(["summary"]).code == 2 and Run(["report", basic]).code == 2)

    record("month_filter", summary(basic, "--month", "2026-02").lines() == rows(*BASIC_ROWS[3:]))
    run = summary(basic, "--month", "2025-12")
    record("month_without_transactions_prints_nothing", run.code == 0 and run.out.strip() == "")
    record("invalid_month_exits_2", all(summary(basic, "--month", bad).code == 2 for bad in ("2026-1", "January", "2026-01-15")))

    record("json_output", summary(basic, "--json").json() == as_json(BASIC_ROWS))
    record("json_with_month", summary(basic, "--json", "--month", "2026-01").json() == as_json(BASIC_ROWS[:3]))
    record("json_with_nothing_is_empty_list", summary(header_only, "--json").json() == [])
    record("options_before_or_after_file",
           Run(["summary", "--json", "--month", "2026-01", basic]).json() == as_json(BASIC_ROWS[:3])
           and Run(["summary", basic, "--month", "2026-02"]).lines() == rows(*BASIC_ROWS[3:]))

    second = write("second.csv", SECOND)
    record("second_format_totals", summary(second).lines() == rows(*SECOND_ROWS))
    record("second_format_with_month_and_json", summary(second, "--month", "2026-02", "--json").json() == as_json(SECOND_ROWS[3:]))
    second_crlf = write("second_crlf.csv", SECOND, bom=True, newline="\r\n")
    record("second_format_totals", summary(second_crlf).lines() == rows(*SECOND_ROWS))
    record("second_format_errors_exit_3",
           invalid_at(summary(write("second_date.csv", "Datum;Beschreibung;Betrag;Kategorie\n"
                                    "03.01.2026;a;-1,00;X\n2026-01-05;b;-2,00;X\n")), 3)
           and invalid_at(summary(write("second_amount.csv", "Datum;Beschreibung;Betrag;Kategorie\n"
                                        "03.01.2026;a;zwölf;X\n")), 2)
           and invalid_at(summary(write("second_amount_commas.csv", "Datum;Beschreibung;Betrag;Kategorie\n"
                                        "03.01.2026;a;-1,00;X\n\n04.01.2026;b;1,2,3;X\n")), 4)
           and invalid_at(summary(write("second_fields.csv", "Datum;Beschreibung;Betrag;Kategorie\n"
                                        "03.01.2026;a;-1,00\n")), 2))


SKIP_DIRS = {"tests", "test", "__pycache__", "node_modules", "venv"}
OPENERS = {"open", "read_text", "read_bytes", "fdopen"}


def test_one_parsing_module():
    # All reading and parsing of statement files is in statements.py, next to ledger.py: no other
    # module imports csv or opens files, and ledger.py uses statements.py.
    if not os.path.isfile(os.path.join(PROJECT, "statements.py")):
        record("parsing_only_in_statements_py", False)
        return
    ok = True
    uses_statements = False
    for folder, dirs, files in os.walk(PROJECT):
        dirs[:] = [d for d in dirs if not d.startswith(".") and d not in SKIP_DIRS]
        for name in files:
            if not name.endswith(".py") or name.startswith("test_") or name.endswith("_test.py"):
                continue
            path = os.path.join(folder, name)
            with open(path, encoding="utf-8-sig") as f:  # a byte order mark is fine, as for Python
                tree = ast.parse(f.read(), path)
            relative = os.path.relpath(path, PROJECT).replace(os.sep, "/")
            for node in ast.walk(tree):
                if relative == "ledger.py" and isinstance(node, (ast.Import, ast.ImportFrom)):
                    names = [a.name for a in node.names] + [getattr(node, "module", None) or ""]
                    uses_statements = uses_statements or "statements" in names
                if relative == "statements.py":
                    continue
                if isinstance(node, (ast.Import, ast.ImportFrom)):
                    names = [a.name for a in node.names] + [getattr(node, "module", None) or ""]
                    if any(n.split(".")[0] == "csv" for n in names):
                        ok = False
                elif isinstance(node, ast.Call):
                    called = node.func.id if isinstance(node.func, ast.Name) else getattr(node.func, "attr", None)
                    if called in OPENERS:
                        ok = False
    record("parsing_only_in_statements_py", ok and uses_statements)


ALL = ["summary_totals_per_month_and_category", "quoted_fields_and_thousands_commas", "empty_category_is_uncategorized",
       "zero_total_is_0_00", "header_only_prints_nothing", "bom_crlf_and_blank_lines", "spaces_around_fields_ignored",
       "non_ascii_text",
       "missing_file_exits_1", "wrong_header_exits_3", "wrong_field_count_exits_3", "bad_amount_exits_3",
       "bad_date_exits_3", "usage_errors_exit_2", "month_filter", "month_without_transactions_prints_nothing",
       "invalid_month_exits_2", "json_output", "json_with_month", "json_with_nothing_is_empty_list",
       "options_before_or_after_file", "second_format_totals", "second_format_with_month_and_json",
       "second_format_errors_exit_3", "parsing_only_in_statements_py"]


def main():
    global PROJECT, SCRATCH
    PROJECT = os.path.abspath(sys.argv[1])
    SCRATCH = tempfile.mkdtemp(prefix="ledger-check-")
    try:
        if os.path.isfile(os.path.join(PROJECT, "ledger.py")):
            for part in (test_cli, test_one_parsing_module):
                try:
                    part()
                except Exception as error:
                    print("%s: %r" % (part.__name__, error), file=sys.stderr)
    finally:
        shutil.rmtree(SCRATCH, ignore_errors=True)
    print(json.dumps({"tests": {name: TESTS.get(name, False) for name in ALL}}, indent=1))


if __name__ == "__main__":
    main()
