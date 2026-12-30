"""Sales tax."""

from .money import round_half_up


def tax_cents(amount: int, rate_bp: int) -> int:
    """Tax on `amount` cents at `rate_bp` basis points (800 is 8%), rounded half up."""
    return round_half_up(amount * rate_bp, 10000)
