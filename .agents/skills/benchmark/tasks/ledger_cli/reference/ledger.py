"""ledger: totals from bank statements.

    python ledger.py summary STATEMENT [--month YYYY-MM] [--json]

Exit codes: 0 done, 1 the file can't be read, 2 wrong usage, 3 not a valid statement.
"""

import argparse
import json
import re
import sys
from decimal import Decimal

import statements


def month(value):
    if not re.fullmatch(r"\d{4}-(0[1-9]|1[0-2])", value):
        raise argparse.ArgumentTypeError("a month is YYYY-MM, not %r" % value)
    return value


def money(amount):
    amount = amount.quantize(Decimal("0.01"))
    if amount == 0:
        amount = Decimal("0.00")
    return str(amount)


def summary(transactions, only_month=None):
    """[(month, category, total)] sorted by month, then category."""
    totals = {}
    for t in transactions:
        key = (t.date.strftime("%Y-%m"), t.category)
        if only_month is None or key[0] == only_month:
            totals[key] = totals.get(key, Decimal("0")) + t.amount
    return [(m, c, money(total)) for (m, c), total in sorted(totals.items())]


def main(argv=None):
    parser = argparse.ArgumentParser(prog="ledger", description="Totals from bank statements.")
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("summary", help="total per category for each month")
    command.add_argument("statement")
    command.add_argument("--month", type=month)
    command.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    try:
        transactions = statements.read_statement(args.statement)
    except statements.UnreadableStatement as error:
        print("ledger: %s" % error, file=sys.stderr)
        return 1
    except statements.InvalidStatement as error:
        print("ledger: %s: %s" % (args.statement, error), file=sys.stderr)
        return 3
    rows = summary(transactions, args.month)
    if args.json:
        sys.stdout.write(json.dumps([{"month": m, "category": c, "total": t} for m, c, t in rows], ensure_ascii=False) + "\n")
    else:
        sys.stdout.write("".join("%s\t%s\t%s\n" % row for row in rows))
    return 0


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stderr.reconfigure(encoding="utf-8")
    sys.exit(main())
