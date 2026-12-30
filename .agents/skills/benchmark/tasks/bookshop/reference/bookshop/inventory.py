"""Stock: restocking and the low-stock list."""

from . import db

MAX_RESTOCK = 10000
DEFAULT_LOW_STOCK_THRESHOLD = 2

UnknownBook = db.UnknownBook


def restock(conn, book_id, count):
    """Adds `count` copies (1 to 10000) of an active book; returns the new quantity."""
    if not 1 <= count <= MAX_RESTOCK:
        raise ValueError("restock between 1 and %d copies" % MAX_RESTOCK)
    return db.restock(conn, book_id, count)


def low_stock(conn, threshold=DEFAULT_LOW_STOCK_THRESHOLD):
    """Active books with at most `threshold` copies left, fewest first, then by title."""
    return db.low_stock(conn, threshold)
