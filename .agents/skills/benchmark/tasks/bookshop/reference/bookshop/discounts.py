"""Discounts: which ones an order qualifies for, which it gets and how much they take off.

An order gets the largest of its bulk and code discounts; a member then gets the member discount on
top, taken off what's left. Every amount goes through money.percent_of (cents, halves up).
"""

from . import db, money

# When two discounts take off the same amount, the first kind here wins.
PRECEDENCE = ("code", "bulk")


class UnknownCode(Exception):
    pass


def _best_other(conn, quantity, code):
    """The largest of the bulk and code discounts the order qualifies for, or None."""
    candidates = []
    if code is not None:
        rule = db.get_rule(conn, code)
        if rule is None or rule["kind"] != "code":
            raise UnknownCode("unknown discount code %s" % code)
        candidates.append(rule)
    bulk = db.get_rule(conn, "bulk")
    if bulk is not None and quantity >= bulk["min_quantity"]:
        candidates.append(bulk)
    if not candidates:
        return None
    return max(candidates, key=lambda rule: (rule["percent"], -PRECEDENCE.index(rule["kind"])))


def discount_for(conn, customer, subtotal_cents, quantity, code=None):
    """(discount_cents, name) for an order: name is e.g. "bulk", "WINTER15+member", "member" or None."""
    names, discount_cents = [], 0
    other = _best_other(conn, quantity, code)
    if other is not None:
        discount_cents += money.percent_of(subtotal_cents, other["percent"])
        names.append(other["name"])
    member = db.get_rule(conn, "member")
    if member is not None and customer["tier"] == "member":
        discount_cents += money.percent_of(subtotal_cents - discount_cents, member["percent"])
        names.append(member["name"])
    return discount_cents, "+".join(names) or None
