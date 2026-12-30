"""Reading bank statements.

Every statement format is read and parsed here, and only here: ledger.py gets
a list of Transaction and never opens or splits a statement itself.
"""

import csv
import datetime
import re
from collections import namedtuple
from decimal import Decimal

Transaction = namedtuple("Transaction", "date description amount category")
UNCATEGORIZED = "Uncategorized"


class UnreadableStatement(Exception):
    """The file doesn't exist or can't be read."""


class InvalidStatement(Exception):
    """The file isn't a valid statement; `line` is the 1-based line number."""

    def __init__(self, line, message):
        super().__init__("line %d: %s" % (line, message))
        self.line = line


def _bank_amount(text):
    if not re.fullmatch(r"-?(\d{1,3}(,\d{3})+|\d+)\.\d{2}", text):
        return None
    return Decimal(text.replace(",", ""))


def _bank_date(text):
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", text):
        return None
    return datetime.datetime.strptime(text, "%Y-%m-%d").date()


def _second_bank_amount(text):
    if not re.fullmatch(r"-?(\d{1,3}(\.\d{3})+|\d+),\d{2}", text):
        return None
    return Decimal(text.replace(".", "").replace(",", "."))


def _second_bank_date(text):
    if not re.fullmatch(r"\d{2}\.\d{2}\.\d{4}", text):
        return None
    return datetime.datetime.strptime(text, "%d.%m.%Y").date()


Format = namedtuple("Format", "header delimiter parse_date parse_amount")
FORMATS = [
    Format(["date", "description", "amount", "category"], ",", _bank_date, _bank_amount),
    Format(["datum", "beschreibung", "betrag", "kategorie"], ";", _second_bank_date, _second_bank_amount),
]


def _fields(line, delimiter):
    return [field.strip() for field in next(csv.reader([line], delimiter=delimiter))]


def parse_statement(text):
    """The transactions in a statement's text, in file order."""
    lines = text.splitlines()
    if not lines:
        raise InvalidStatement(1, "the file is empty: expected a header line")
    header = lines[0]
    found = None
    for candidate in FORMATS:
        if [f.lower() for f in _fields(header, candidate.delimiter)] == candidate.header:
            found = candidate
    if found is None:
        raise InvalidStatement(1, "unknown header %r" % header)
    transactions = []
    for number, line in enumerate(lines[1:], start=2):
        if not line.strip():
            continue
        try:
            fields = _fields(line, found.delimiter)
        except csv.Error as error:
            raise InvalidStatement(number, str(error))
        if len(fields) != 4:
            raise InvalidStatement(number, "expected 4 fields, found %d" % len(fields))
        date_text, description, amount_text, category = fields
        try:
            date = found.parse_date(date_text)
        except ValueError:
            date = None
        if date is None:
            raise InvalidStatement(number, "bad date %r" % date_text)
        amount = found.parse_amount(amount_text)
        if amount is None:
            raise InvalidStatement(number, "bad amount %r" % amount_text)
        transactions.append(Transaction(date, description, amount, category or UNCATEGORIZED))
    return transactions


def read_statement(path):
    """The transactions in the statement file at `path`."""
    try:
        with open(path, "rb") as f:
            raw = f.read()
    except OSError as error:
        raise UnreadableStatement("can't read %s: %s" % (path, error.strerror or error))
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError as error:
        line = raw[:error.start].count(b"\n") + 1
        raise InvalidStatement(line, "not UTF-8 text")
    return parse_statement(text)
