import unittest

from helpers import ApiTestCase, ALICE, DUNE, EMMA, HOBBIT, MIDDLEMARCH, ULYSSES


class PlaceOrderTest(ApiTestCase):
    def test_place(self):
        status, body, _ = self.order(ALICE, [(DUNE, 2), (ULYSSES, 1)])
        self.assertEqual(status, 201)
        self.assertEqual(body["status"], "placed")
        self.assertEqual(body["customer_id"], ALICE)
        self.assertEqual(body["subtotal_cents"], 2 * 1075 + 1800)
        self.assertEqual(body["total_cents"], body["subtotal_cents"] - body["discount_cents"])
        self.assertEqual([line["line_cents"] for line in body["lines"]], [2150, 1800])

    def test_takes_books_out_of_stock(self):
        self.order(ALICE, [(DUNE, 2)])
        self.assertEqual(self.stock_of(DUNE), 10)

    def test_can_order_the_last_copy(self):
        status, _, _ = self.order(ALICE, [(EMMA, 1)])
        self.assertEqual(status, 201)
        self.assertEqual(self.stock_of(EMMA), 0)

    def test_not_enough_stock(self):
        status, body, _ = self.order(ALICE, [(DUNE, 1), (EMMA, 2)])
        self.assertEqual(status, 409)
        self.assertIn("error", body)
        self.assertEqual(self.stock_of(DUNE), 12)
        self.assertEqual(self.stock_of(EMMA), 1)

    def test_out_of_stock(self):
        status, _, _ = self.order(ALICE, [(MIDDLEMARCH, 1)])
        self.assertEqual(status, 409)

    def test_quantity_limits(self):
        for quantity in [0, 11]:
            with self.subTest(quantity=quantity):
                status, _, _ = self.order(ALICE, [(DUNE, quantity)])
                self.assertEqual(status, 400)

    def test_lines_required(self):
        status, _, _ = self.call("POST", "/orders", {"customer_id": ALICE, "lines": []})
        self.assertEqual(status, 400)

    def test_at_most_twenty_lines(self):
        status, _, _ = self.order(ALICE, [(13 + n, 1) for n in range(21)])
        self.assertEqual(status, 400)

    def test_same_book_twice(self):
        status, _, _ = self.order(ALICE, [(DUNE, 1), (DUNE, 1)])
        self.assertEqual(status, 400)

    def test_unknown_customer(self):
        status, _, _ = self.order(9999, [(DUNE, 1)])
        self.assertEqual(status, 404)

    def test_unknown_book(self):
        status, _, _ = self.order(ALICE, [(9999, 1)])
        self.assertEqual(status, 404)


class OrderLifecycleTest(ApiTestCase):
    def place(self):
        status, body, _ = self.order(ALICE, [(HOBBIT, 3)])
        self.assertEqual(status, 201)
        return body["id"]

    def test_get(self):
        order_id = self.place()
        status, body, _ = self.call("GET", "/orders/%d" % order_id)
        self.assertEqual(status, 200)
        self.assertEqual(body["lines"][0]["quantity"], 3)

    def test_get_unknown(self):
        for method, path in [("GET", "/orders/99999"), ("POST", "/orders/99999/cancel"), ("POST", "/orders/99999/ship")]:
            with self.subTest(path=path):
                status, _, _ = self.call(method, path)
                self.assertEqual(status, 404)

    def test_cancel_restores_stock(self):
        order_id = self.place()
        self.assertEqual(self.stock_of(HOBBIT), 5)
        status, body, _ = self.call("POST", "/orders/%d/cancel" % order_id)
        self.assertEqual(status, 200)
        self.assertEqual(body["status"], "cancelled")
        self.assertEqual(self.stock_of(HOBBIT), 8)

    def test_cancel_twice(self):
        order_id = self.place()
        self.call("POST", "/orders/%d/cancel" % order_id)
        status, _, _ = self.call("POST", "/orders/%d/cancel" % order_id)
        self.assertEqual(status, 409)
        self.assertEqual(self.stock_of(HOBBIT), 8)

    def test_ship(self):
        order_id = self.place()
        status, body, _ = self.call("POST", "/orders/%d/ship" % order_id)
        self.assertEqual(status, 200)
        self.assertEqual(body["status"], "shipped")

    def test_shipped_order_cant_be_cancelled(self):
        order_id = self.place()
        self.call("POST", "/orders/%d/ship" % order_id)
        status, _, _ = self.call("POST", "/orders/%d/cancel" % order_id)
        self.assertEqual(status, 409)
        self.assertEqual(self.stock_of(HOBBIT), 5)



if __name__ == "__main__":
    unittest.main()
