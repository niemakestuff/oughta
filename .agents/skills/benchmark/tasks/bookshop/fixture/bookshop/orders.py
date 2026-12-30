"""Orders: validating, pricing (with the discount rules), placing, cancelling and shipping."""

import datetime

from . import db, money

MAX_LINES = 20
MAX_QUANTITY_PER_LINE = 10

# When two discounts take off the same amount, the first kind here wins.
PRECEDENCE = ("code", "bulk", "member")


class OrderError(Exception):
    """A request the shop refuses; `status` is the HTTP status to answer with."""

    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def now_iso():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def _is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def validate_lines(raw):
    """[{"book_id", "quantity"}] from the request body, or OrderError(400)."""
    if not isinstance(raw, list) or not raw:
        raise OrderError(400, "lines must be a non-empty list")
    if len(raw) > MAX_LINES:
        raise OrderError(400, "an order has at most %d lines" % MAX_LINES)
    lines, seen = [], set()
    for line in raw:
        if not isinstance(line, dict) or not _is_int(line.get("book_id")) or not _is_int(line.get("quantity")):
            raise OrderError(400, "each line needs an integer book_id and quantity")
        if not 1 <= line["quantity"] <= MAX_QUANTITY_PER_LINE:
            raise OrderError(400, "quantity must be from 1 to %d" % MAX_QUANTITY_PER_LINE)
        if line["book_id"] in seen:
            raise OrderError(400, "book %d appears twice; use one line with the total quantity" % line["book_id"])
        seen.add(line["book_id"])
        lines.append({"book_id": line["book_id"], "quantity": line["quantity"]})
    return lines


def _discount_amount(subtotal_cents, rule):
    return money.percent_of(subtotal_cents, rule["percent"])


def _choose_discount(conn, customer, quantity, code):
    """The discount rule the order gets, or None: the single largest one it qualifies for."""
    candidates = []
    if code is not None:
        rule = db.get_rule(conn, code)
        if rule is None or rule["kind"] != "code":
            raise OrderError(400, "unknown discount code %s" % code)
        candidates.append(rule)
    bulk = db.get_rule(conn, "bulk")
    if bulk is not None and quantity >= bulk["min_quantity"]:
        candidates.append(bulk)
    member = db.get_rule(conn, "member")
    if member is not None and customer["tier"] == "member":
        candidates.append(member)
    if not candidates:
        return None
    return max(candidates, key=lambda rule: (rule["percent"], -PRECEDENCE.index(rule["kind"])))


def price_order(conn, customer, lines, code=None):
    """Prices validated lines for a customer: each line at the book's current price, then the
    discount. Raises OrderError(404) for a book that doesn't exist or isn't sold any more."""
    priced, subtotal, quantity = [], 0, 0
    for line in lines:
        book = db.get_book(conn, line["book_id"])
        if book is None:
            raise OrderError(404, "no book with id %d" % line["book_id"])
        priced.append({**line, "unit_price_cents": book["price_cents"]})
        subtotal += book["price_cents"] * line["quantity"]
        quantity += line["quantity"]
    rule = _choose_discount(conn, customer, quantity, code)
    discount_cents = _discount_amount(subtotal, rule) if rule else 0
    return priced, {
        "subtotal_cents": subtotal,
        "discount_cents": discount_cents,
        "discount": rule["name"] if rule else None,
        "total_cents": subtotal - discount_cents,
    }


def place_order(conn, customer_id, raw_lines, code=None, now=None):
    """Places an order and returns it. OrderError: 400 invalid, 404 unknown customer or book,
    409 not enough stock (and then nothing changes)."""
    lines = validate_lines(raw_lines)
    customer = db.get_customer(conn, customer_id) if _is_int(customer_id) else None
    if customer is None:
        raise OrderError(404, "no customer with id %s" % customer_id)
    priced_lines, totals = price_order(conn, customer, lines, code)
    try:
        order_id = db.create_order(conn, customer_id, priced_lines, totals, now or now_iso())
    except db.OutOfStock as error:
        raise OrderError(409, str(error))
    return db.get_order(conn, order_id)


def cancel_order(conn, order_id):
    """Cancels a placed order and puts its books back in stock. 404 unknown; 409 unless placed."""
    order = db.get_order(conn, order_id)
    if order is None:
        raise OrderError(404, "no order with id %d" % order_id)
    if order["status"] != "placed":
        raise OrderError(409, "order %d is %s and can't be cancelled" % (order_id, order["status"]))
    db.set_order_status(conn, order_id, "cancelled", restock=True)
    return db.get_order(conn, order_id)


def ship_order(conn, order_id):
    """Marks a placed order shipped. 404 unknown; 409 unless placed."""
    order = db.get_order(conn, order_id)
    if order is None:
        raise OrderError(404, "no order with id %d" % order_id)
    if order["status"] != "placed":
        raise OrderError(409, "order %d is %s and can't be shipped" % (order_id, order["status"]))
    db.set_order_status(conn, order_id, "shipped")
    return db.get_order(conn, order_id)
