"""Sales reports."""

import re

MONTH = re.compile(r"^(\d{4})-(0[1-9]|1[0-2])$")


def valid_month(text):
    return bool(text) and bool(MONTH.match(text))


def sales(conn, month):
    """Sales in `month` ('YYYY-MM', UTC): orders that weren't cancelled, their revenue, and copies
    sold per book, most copies first, then by title."""
    if not valid_month(month):
        raise ValueError("month must look like 2026-03")
    prefix = month + "-"
    totals = conn.execute(
        "SELECT COUNT(*) AS orders, COALESCE(SUM(total_cents), 0) AS revenue FROM orders"
        " WHERE status != 'cancelled' AND substr(created_at, 1, 8) = ?",
        (prefix,),
    ).fetchone()
    rows = conn.execute(
        "SELECT l.book_id, b.title, SUM(l.quantity) AS copies FROM order_lines l"
        " JOIN orders o ON o.id = l.order_id JOIN books b ON b.id = l.book_id"
        " WHERE o.status != 'cancelled' AND substr(o.created_at, 1, 8) = ?"
        " GROUP BY l.book_id ORDER BY copies DESC, b.title, l.book_id",
        (prefix,),
    ).fetchall()
    return {
        "month": month,
        "orders": totals["orders"],
        "revenue_cents": totals["revenue"],
        "books": [{"book_id": r["book_id"], "title": r["title"], "copies": r["copies"]} for r in rows],
    }
