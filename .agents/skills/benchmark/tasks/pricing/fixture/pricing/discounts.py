"""Discounts: the bulk discount, coupons and the cap on the total discount.

All amounts are integer cents; percentages are whole numbers.
"""

from .money import round_half_up

# A line of at least this many units gets the bulk discount.
BULK_MIN_QUANTITY = 10
# The bulk discount, in percent of the line's total.
BULK_PERCENT = 5
# The total discount never goes above this percentage of the subtotal.
MAX_DISCOUNT_PERCENT = 30


def bulk_discount(items) -> int:
    """5% off every line of 10 or more units, rounded half up for each line."""
    total = 0
    for item in items:
        if item.quantity >= BULK_MIN_QUANTITY:
            total += round_half_up(item.total * BULK_PERCENT, 100)
    return total


def coupon_discount(amount: int, coupons) -> int:
    """What the coupons take off `amount`, the total after the bulk discount.

    Coupons stack, in the order they were added: each one takes its percent off
    what the previous ones left.
    """
    remaining = amount
    for coupon in coupons:
        remaining -= round_half_up(remaining * coupon.percent, 100)
    return amount - remaining


def cap_discount(subtotal: int, discount: int) -> int:
    """The discount, lowered to 30% of the subtotal if it's more than that."""
    cap = round_half_up(subtotal * MAX_DISCOUNT_PERCENT, 100)
    return min(discount, cap)
