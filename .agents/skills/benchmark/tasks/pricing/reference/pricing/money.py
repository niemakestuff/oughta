"""Money helpers.

Every amount in this package is an integer number of cents: never a float.
Every amount that needs rounding goes through round_half_up, so the whole
package rounds the same way; no other module divides money.
"""


def round_half_up(numerator: int, denominator: int) -> int:
    """numerator / denominator, rounded to the nearest integer, halves up.

    round_half_up(5, 10) is 1, round_half_up(14, 10) is 1, round_half_up(15, 10) is 2.
    Both arguments are integers; numerator >= 0 and denominator > 0.
    """
    if not isinstance(numerator, int) or not isinstance(denominator, int):
        raise TypeError("round_half_up takes integers")
    if numerator < 0 or denominator <= 0:
        raise ValueError("round_half_up needs numerator >= 0 and denominator > 0")
    return (numerator * 2 + denominator) // (denominator * 2)


def format_money(cents: int) -> str:
    """Integer cents for display: 123456 is '$1,234.56', -5 is '-$0.05'."""
    if not isinstance(cents, int):
        raise TypeError("format_money takes integer cents")
    sign = "-" if cents < 0 else ""
    dollars, rest = divmod(abs(cents), 100)
    return "%s$%s.%02d" % (sign, "{:,}".format(dollars), rest)
