import unittest

from helpers import ApiTestCase, ALICE, BOB, CAROL, DUNE, HOBBIT


class ReviewsTest(ApiTestCase):
    def test_review_after_buying(self):
        self.order(ALICE, [(DUNE, 1)])
        status, body, _ = self.call("POST", "/books/%d/reviews" % DUNE, {"customer_id": ALICE, "rating": 4, "text": "Spice."})
        self.assertEqual(status, 201)
        self.assertEqual((body["rating"], body["text"]), (4, "Spice."))
        _, book, _ = self.call("GET", "/books/%d" % DUNE)
        self.assertEqual(book["rating"], 4.0)

    def test_must_have_bought(self):
        status, _, _ = self.call("POST", "/books/%d/reviews" % HOBBIT, {"customer_id": CAROL, "rating": 5})
        self.assertEqual(status, 403)

    def test_once_per_book(self):
        self.order(BOB, [(DUNE, 1)])
        self.call("POST", "/books/%d/reviews" % DUNE, {"customer_id": BOB, "rating": 5})
        status, _, _ = self.call("POST", "/books/%d/reviews" % DUNE, {"customer_id": BOB, "rating": 3})
        self.assertEqual(status, 409)


if __name__ == "__main__":
    unittest.main()
