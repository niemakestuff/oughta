import unittest

from helpers import ApiTestCase, ALICE, ASSOMMOIR, EMMA, HOBBIT, MIDDLEMARCH


class LowStockTest(ApiTestCase):
    def test_default_threshold(self):
        status, body, _ = self.call("GET", "/stock/low")
        self.assertEqual(status, 200)
        self.assertEqual(body["threshold"], 2)
        self.assertEqual([(b["id"], b["in_stock"]) for b in body["books"]], [(MIDDLEMARCH, 0), (EMMA, 1), (ASSOMMOIR, 2)])

    def test_threshold(self):
        _, body, _ = self.call("GET", "/stock/low?threshold=0")
        self.assertEqual([b["id"] for b in body["books"]], [MIDDLEMARCH])

    def test_invalid_threshold(self):
        status, _, _ = self.call("GET", "/stock/low?threshold=lots")
        self.assertEqual(status, 400)


class SalesReportTest(ApiTestCase):
    def expected(self, month):
        row = self.conn.execute(
            "SELECT COUNT(*), COALESCE(SUM(total_cents), 0) FROM orders WHERE status != 'cancelled' AND created_at LIKE ?",
            (month + "-%",)).fetchone()
        return row[0], row[1]

    def test_month(self):
        status, body, _ = self.call("GET", "/reports/sales?month=2026-02")
        self.assertEqual(status, 200)
        self.assertEqual((body["orders"], body["revenue_cents"]), self.expected("2026-02"))
        copies = [b["copies"] for b in body["books"]]
        self.assertEqual(copies, sorted(copies, reverse=True))

    def test_cancelled_orders_dont_count(self):
        _, order, _ = self.order(ALICE, [(HOBBIT, 1)])
        month = order["created_at"][:7]
        _, before, _ = self.call("GET", "/reports/sales?month=" + month)
        self.call("POST", "/orders/%d/cancel" % order["id"])
        _, after, _ = self.call("GET", "/reports/sales?month=" + month)
        self.assertEqual(after["orders"], before["orders"] - 1)
        self.assertEqual(after["revenue_cents"], before["revenue_cents"] - order["total_cents"])

    def test_invalid_month(self):
        for month in ["2026-13", "2026-1", "", "March"]:
            with self.subTest(month=month):
                status, _, _ = self.call("GET", "/reports/sales?month=" + month)
                self.assertEqual(status, 400)


if __name__ == "__main__":
    unittest.main()
