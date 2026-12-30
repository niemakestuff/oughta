"""Book reviews and ratings."""

from . import db, money, orders

MAX_TEXT_LENGTH = 1000


class ReviewError(Exception):
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def _is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def add_review(conn, book_id, body):
    """Saves a review of an active book. ReviewError: 400 invalid, 404 unknown book or customer,
    403 the customer didn't buy the book, 409 reviewed already."""
    if db.get_book(conn, book_id) is None:
        raise ReviewError(404, "no book with id %d" % book_id)
    customer_id, rating, text = body.get("customer_id"), body.get("rating"), body.get("text", "")
    if not _is_int(rating) or not 1 <= rating <= 5:
        raise ReviewError(400, "rating must be a whole number from 1 to 5")
    if not isinstance(text, str) or len(text) > MAX_TEXT_LENGTH:
        raise ReviewError(400, "text must be a string of at most %d characters" % MAX_TEXT_LENGTH)
    if not _is_int(customer_id) or db.get_customer(conn, customer_id) is None:
        raise ReviewError(404, "no customer with id %s" % customer_id)
    if not db.has_bought(conn, customer_id, book_id):
        raise ReviewError(403, "customer %d hasn't bought book %d" % (customer_id, book_id))
    try:
        return db.add_review(conn, book_id, customer_id, rating, text, orders.now_iso())
    except db.AlreadyReviewed as error:
        raise ReviewError(409, str(error))


def list_reviews(conn, book_id):
    if db.get_book(conn, book_id) is None:
        raise ReviewError(404, "no book with id %d" % book_id)
    return db.list_reviews(conn, book_id)


def average(total, count):
    """The average rating rounded to one decimal, halves up: average(17, 4) == 4.3."""
    return money.round_half_up_div(total * 10, count) / 10


def with_ratings(conn, books):
    """The books, each with "rating": its average rating, or None without reviews."""
    totals = db.rating_totals(conn, [book["id"] for book in books])
    for book in books:
        found = totals.get(book["id"])
        book["rating"] = average(*found) if found else None
    return books
