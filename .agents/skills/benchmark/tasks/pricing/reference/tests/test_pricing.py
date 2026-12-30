import unittest

from pricing import Cart, Coupon, format_money, round_half_up


class RoundingTest(unittest.TestCase):
    def test_halves_round_up(self):
        self.assertEqual(round_half_up(5, 10), 1)
        self.assertEqual(round_half_up(25, 10), 3)

    def test_below_half_rounds_down(self):
        self.assertEqual(round_half_up(14, 10), 1)

    def test_rejects_floats(self):
        with self.assertRaises(TypeError):
            round_half_up(1.5, 1)


class FormatTest(unittest.TestCase):
    def test_thousands(self):
        self.assertEqual(format_money(123456), "$1,234.56")

    def test_negative(self):
        self.assertEqual(format_money(-5), "-$0.05")

    def test_zero(self):
        self.assertEqual(format_money(0), "$0.00")


class CartTest(unittest.TestCase):
    def test_subtotal(self):
        cart = Cart()
        cart.add("apple", 125, quantity=3)
        cart.add("bread", 450)
        self.assertEqual(cart.subtotal(), 825)

    def test_bulk_discount_from_ten_units(self):
        cart = Cart()
        cart.add("apple", 100, quantity=10)
        self.assertEqual(cart.checkout().discount, 50)

    def test_no_bulk_discount_below_ten(self):
        cart = Cart()
        cart.add("apple", 100, quantity=9)
        self.assertEqual(cart.checkout().discount, 0)

    def test_coupon_after_bulk(self):
        cart = Cart()
        cart.add("apple", 100, quantity=10)
        cart.add_coupon(Coupon("TEN", 10))
        # 1000 - 50 bulk = 950; 10% of 950 = 95
        self.assertEqual(cart.checkout().discount, 145)

    def test_only_best_coupon(self):
        cart = Cart()
        cart.add("lamp", 4000)
        cart.add_coupon(Coupon("WELCOME10", 10))
        cart.add_coupon(Coupon("VIP15", 15))
        self.assertEqual(cart.checkout().discount, 600)

    def test_member_discount_after_coupon(self):
        cart = Cart(member=True)
        cart.add("lamp", 4000)
        cart.add_coupon(Coupon("WELCOME10", 10))
        self.assertEqual(cart.checkout().discount, 580)

    def test_member_discount_under_cap(self):
        cart = Cart(member=True)
        cart.add("desk", 10000)
        cart.add_coupon(Coupon("BIG27", 27))
        self.assertEqual(cart.checkout().discount, 3000)

    def test_same_code_twice(self):
        cart = Cart()
        cart.add_coupon(Coupon("TEN", 10))
        with self.assertRaises(ValueError):
            cart.add_coupon(Coupon("TEN", 20))

    def test_cap(self):
        cart = Cart()
        cart.add("chair", 2000, quantity=10)
        cart.add_coupon(Coupon("HALF", 50))
        self.assertEqual(cart.checkout().discount, 6000)

    def test_tax_after_discount(self):
        cart = Cart(tax_rate_bp=800)
        cart.add("apple", 125, quantity=12)
        receipt = cart.checkout()
        self.assertEqual(receipt.tax, 114)
        self.assertEqual(receipt.total, 1539)

    def test_tax_rounds_half_up(self):
        cart = Cart(tax_rate_bp=725)
        cart.add("pen", 1000)
        self.assertEqual(cart.checkout().tax, 73)

    def test_invalid_quantity(self):
        with self.assertRaises(ValueError):
            Cart().add("apple", 100, quantity=0)

    def test_invalid_coupon(self):
        with self.assertRaises(ValueError):
            Coupon("ZERO", 0)


if __name__ == "__main__":
    unittest.main()
