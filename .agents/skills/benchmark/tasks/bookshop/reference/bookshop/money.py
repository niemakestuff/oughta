"""Money. Every amount in the shop is an integer number of cents, never a float.

Every rounding of money goes through `round_half_up_div`, so halves always round up (a discount of
62.5 cents is 63 cents), the same way everywhere.
"""

import re

_PRICE = re.compile(r"^(\d{1,7})(?:\.(\d{1,2}))?$")


def parse_price(text):
    """'12.50', '12.5' and '12' -> 1250, 1250, 1200. At most two decimals, never negative.

    Raises ValueError for anything else ('12.505', '-1', '1,50', '').
    """
    text = text.strip()
    if not _PRICE.match(text):
        raise ValueError("invalid price %r: use a number like 12.50" % text)
    whole, _, frac = text.partition(".")
    return int(whole) * 100 + int(frac.ljust(2, "0"))


def format_price(cents):
    """1250 -> '12.50', 5 -> '0.05', -1250 -> '-12.50'."""
    sign = "-" if cents < 0 else ""
    cents = abs(cents)
    return "%s%d.%02d" % (sign, cents // 100, cents % 100)


def round_half_up_div(numerator, denominator):
    """numerator / denominator for non-negative integers, rounded to the nearest integer, halves up."""
    if numerator < 0 or denominator <= 0:
        raise ValueError("round_half_up_div takes a non-negative numerator and a positive denominator")
    return (2 * numerator + denominator) // (2 * denominator)


def percent_of(cents, percent):
    """`percent` percent of `cents`, rounded half up to the cent: percent_of(6225, 10) == 623."""
    return round_half_up_div(cents * percent, 100)
