# pricing

Prices a shopping cart: line items, percent coupons, a bulk discount, a cap on
the total discount, and sales tax. Every amount is an integer number of cents.

Python 3.9 or later, no dependencies. Run the tests with `python -m unittest`.

## Usage

```python
>>> from pricing import Cart, Coupon, format_money
>>> cart = Cart(tax_rate_bp=800)          # 8% sales tax, in basis points
>>> cart.add("apple", 125, quantity=12)   # 12 apples at $1.25
>>> cart.add("bread", 450)
>>> receipt = cart.checkout()
>>> receipt.subtotal, receipt.discount, receipt.tax, receipt.total
(1950, 75, 150, 2025)
>>> print(receipt.render())
Subtotal: $19.50
Discount: -$0.75
Tax: $1.50
Total: $20.25
```

## Rules

**Bulk discount.** A line of 10 or more units gets 5% off that line, rounded
to the cent. The apples above get it; the bread doesn't.

**Coupons.** A coupon takes a percentage (1 to 100) off what's left after the
bulk discount. Coupons don't stack: with several coupons, only the one with
the highest percentage applies. The same code can't be added twice.

```python
>>> cart = Cart()
>>> cart.add("lamp", 4000)
>>> cart.add_coupon(Coupon("WELCOME10", 10))
>>> cart.add_coupon(Coupon("VIP15", 15))
>>> cart.checkout().discount
600
```

**Members.** A member's cart (`Cart(member=True)`) gets another 5% off what's
left after the bulk discount and the coupon.

```python
>>> cart = Cart(member=True)
>>> cart.add("lamp", 4000)
>>> cart.add_coupon(Coupon("WELCOME10", 10))
>>> cart.checkout().discount
580
```

**Cap.** The total discount, the member discount included, is never more than
30% of the subtotal.

```python
>>> cart = Cart()
>>> cart.add("chair", 2000, quantity=10)
>>> cart.add_coupon(Coupon("HALF", 50))
>>> cart.checkout().discount
6000
```

**Tax.** Tax is charged on the subtotal minus the discount, at a rate in basis
points (1/100 of a percent), rounded to the cent.

```python
>>> cart = Cart(tax_rate_bp=725)
>>> cart.add("pen", 1000)
>>> cart.checkout().tax
73
```

**Rounding.** Every amount is rounded to the cent half up: half a cent or more
rounds up, less rounds down.

```python
>>> from pricing import round_half_up
>>> round_half_up(5, 10), round_half_up(14, 10), round_half_up(15, 10)
(1, 1, 2)
```

**Display.** `format_money` turns cents into text for people.

```python
>>> format_money(123456)
'$1,234.56'
>>> format_money(-5)
'-$0.05'
```
