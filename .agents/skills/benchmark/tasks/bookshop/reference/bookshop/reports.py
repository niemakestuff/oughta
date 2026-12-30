"""Sales reports."""

import re

from . import db

MONTH = re.compile(r"^(\d{4})-(0[1-9]|1[0-2])$")


def valid_month(text):
    return bool(text) and bool(MONTH.match(text))


def sales(conn, month):
    """Sales in `month` ('YYYY-MM', UTC): orders that weren't cancelled, their revenue, and copies
    sold per book, most copies first, then by title."""
    if not valid_month(month):
        raise ValueError("month must look like 2026-03")
    orders, revenue, books = db.sales(conn, month)
    return {"month": month, "orders": orders, "revenue_cents": revenue, "books": books}
