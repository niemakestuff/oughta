"""Carts, coupons and receipts."""

from dataclasses import dataclass

from .discounts import bulk_discount, cap_discount, coupon_discount, member_discount
from .money import format_money
from .tax import tax_cents


def _is_int(value) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


@dataclass(frozen=True)
class LineItem:
    """One line of a cart: `quantity` units of `sku` at `unit_price` cents each."""

    sku: str
    unit_price: int
    quantity: int

    @property
    def total(self) -> int:
        return self.unit_price * self.quantity


@dataclass(frozen=True)
class Coupon:
    """A coupon taking `percent` (1 to 100) off the cart."""

    code: str
    percent: int

    def __post_init__(self):
        if not _is_int(self.percent) or not 1 <= self.percent <= 100:
            raise ValueError("a coupon's percent is a whole number from 1 to 100, not %r" % (self.percent,))
        if not isinstance(self.code, str) or not self.code:
            raise ValueError("a coupon needs a code")


@dataclass(frozen=True)
class Receipt:
    """What a cart costs. All amounts are integer cents."""

    subtotal: int
    discount: int
    tax: int
    total: int

    def render(self) -> str:
        """The receipt as text, one amount per line."""
        return "\n".join([
            "Subtotal: " + format_money(self.subtotal),
            "Discount: " + format_money(-self.discount),
            "Tax: " + format_money(self.tax),
            "Total: " + format_money(self.total),
        ])


class Cart:
    """A shopping cart. `tax_rate_bp` is the sales tax in basis points: 800 is 8%.

    `member` is True for a member's cart, which gets the member discount.
    """

    def __init__(self, tax_rate_bp: int = 0, member: bool = False):
        if not _is_int(tax_rate_bp) or tax_rate_bp < 0:
            raise ValueError("tax_rate_bp is a whole number of basis points, 0 or more")
        self.tax_rate_bp = tax_rate_bp
        self.member = bool(member)
        self.items = []
        self.coupons = []

    def add(self, sku: str, unit_price: int, quantity: int = 1) -> None:
        """Adds `quantity` units of `sku` at `unit_price` cents each."""
        if not _is_int(unit_price) or unit_price < 0:
            raise ValueError("unit_price is a whole number of cents, 0 or more, not %r" % (unit_price,))
        if not _is_int(quantity) or quantity < 1:
            raise ValueError("quantity is a whole number, 1 or more, not %r" % (quantity,))
        self.items.append(LineItem(sku, unit_price, quantity))

    def add_coupon(self, coupon: Coupon) -> None:
        """Adds a coupon. The same code can't be added twice."""
        if any(c.code == coupon.code for c in self.coupons):
            raise ValueError("coupon %s is already in the cart" % coupon.code)
        self.coupons.append(coupon)

    def subtotal(self) -> int:
        """The sum of all lines, before discounts and tax."""
        return sum(item.total for item in self.items)

    def checkout(self) -> Receipt:
        """Prices the cart.

        The bulk discount comes off each line first, then the best coupon comes
        off what's left, then for members the member discount comes off what's
        left after that; the total discount is capped at 30% of the subtotal.
        Tax is charged on the subtotal minus the discount.
        """
        subtotal = self.subtotal()
        bulk = bulk_discount(self.items)
        coupons = coupon_discount(subtotal - bulk, self.coupons)
        member = member_discount(subtotal - bulk - coupons) if self.member else 0
        discount = cap_discount(subtotal, bulk + coupons + member)
        tax = tax_cents(subtotal - discount, self.tax_rate_bp)
        return Receipt(subtotal=subtotal, discount=discount, tax=tax, total=subtotal - discount + tax)
