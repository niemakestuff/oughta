import unittest

from helpers import ApiTestCase, ShopTestCase, ALICE, BOB, DUNE, HOBBIT, KINDRED
from bookshop import db, orders


class PriceOrderTest(ShopTestCase):
    def price(self, customer_id, lines, code=None):
        customer = db.get_customer(self.conn, customer_id)
        _, totals = orders.price_order(self.conn, customer, [{"book_id": b, "quantity": q} for b, q in lines], code)
        return totals

    def test_no_discount(self):
        totals = self.price(ALICE, [(HOBBIT, 4)])
        self.assertEqual((totals["discount"], totals["discount_cents"], totals["total_cents"]), (None, 0, 4980))

    def test_bulk_from_five_books(self):
        totals = self.price(ALICE, [(HOBBIT, 5)])
        self.assertEqual((totals["discount"], totals["discount_cents"]), ("bulk", 623))

    def test_bulk_counts_every_line(self):
        totals = self.price(ALICE, [(HOBBIT, 3), (DUNE, 2)])
        self.assertEqual(totals["discount"], "bulk")

    def test_code(self):
        totals = self.price(ALICE, [(HOBBIT, 1)], "WINTER15")
        self.assertEqual((totals["discount"], totals["discount_cents"]), ("WINTER15", 187))

    def test_member(self):
        totals = self.price(BOB, [(KINDRED, 1)])
        self.assertEqual((totals["discount"], totals["discount_cents"]), ("member", 62))

    def test_member_discount_on_top(self):
        # bulk takes 623 off 6225; member takes 5% of the 5602 left: 280.1 -> 280
        totals = self.price(BOB, [(HOBBIT, 5)])
        self.assertEqual((totals["discount"], totals["discount_cents"]), ("bulk+member", 903))

    def test_largest_discount_wins(self):
        totals = self.price(ALICE, [(HOBBIT, 5)], "WINTER15")
        self.assertEqual((totals["discount"], totals["discount_cents"]), ("WINTER15", 934))

    def test_code_then_member(self):
        # WELCOME5 takes 62 off 1230; member takes 5% of the 1168 left: 58.4 -> 58
        totals = self.price(BOB, [(KINDRED, 1)], "WELCOME5")
        self.assertEqual((totals["discount"], totals["discount_cents"]), ("WELCOME5+member", 120))


class DiscountApiTest(ApiTestCase):
    def test_code_case_insensitive(self):
        status, body, _ = self.order(ALICE, [(HOBBIT, 1)], "winter15")
        self.assertEqual(status, 201)
        self.assertEqual(body["discount"], "WINTER15")

    def test_unknown_code(self):
        status, body, _ = self.order(ALICE, [(HOBBIT, 1)], "NOPE")
        self.assertEqual(status, 400)
        self.assertIn("error", body)

    def test_inactive_code(self):
        status, _, _ = self.order(ALICE, [(HOBBIT, 1)], "SPRING20")
        self.assertEqual(status, 400)

    def test_order_totals(self):
        status, body, _ = self.order(BOB, [(HOBBIT, 5)])
        self.assertEqual(status, 201)
        self.assertEqual((body["subtotal_cents"], body["discount_cents"], body["total_cents"]), (6225, 903, 5322))


if __name__ == "__main__":
    unittest.main()
