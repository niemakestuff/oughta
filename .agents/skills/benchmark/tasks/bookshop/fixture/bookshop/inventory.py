"""Stock: restocking and the low-stock list."""

import sqlite3

MAX_RESTOCK = 10000
DEFAULT_LOW_STOCK_THRESHOLD = 2


class UnknownBook(Exception):
    pass


def restock(conn, book_id, count):
    """Adds `count` copies (1 to 10000) of an active book; returns the new quantity."""
    if not 1 <= count <= MAX_RESTOCK:
        raise ValueError("restock between 1 and %d copies" % MAX_RESTOCK)
    try:
        with conn:
            row = conn.execute("SELECT id FROM books WHERE id = ? AND active = 1", (book_id,)).fetchone()
            if row is None:
                raise UnknownBook("no book with id %d" % book_id)
            conn.execute(
                "INSERT INTO stock (book_id, quantity) VALUES (?, ?)"
                " ON CONFLICT(book_id) DO UPDATE SET quantity = quantity + excluded.quantity",
                (book_id, count),
            )
    except sqlite3.OperationalError as error:
        raise RuntimeError("restock failed: %s" % error)
    return conn.execute("SELECT quantity FROM stock WHERE book_id = ?", (book_id,)).fetchone()[0]


def low_stock(conn, threshold=DEFAULT_LOW_STOCK_THRESHOLD):
    """Active books with at most `threshold` copies left, fewest first, then by title."""
    rows = conn.execute(
        "SELECT b.id, b.title, COALESCE(s.quantity, 0) AS in_stock FROM books b"
        " LEFT JOIN stock s ON s.book_id = b.id"
        " WHERE b.active = 1 AND COALESCE(s.quantity, 0) <= ?"
        " ORDER BY in_stock, b.title, b.id",
        (threshold,),
    ).fetchall()
    return [{"id": r["id"], "title": r["title"], "in_stock": r["in_stock"]} for r in rows]
