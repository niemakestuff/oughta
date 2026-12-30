import unittest

from helpers import ApiTestCase, ASSOMMOIR, DUNE, GERMINAL, HOBBIT, NAMED, CATALOG_BOOKS


class HealthTest(ApiTestCase):
    def test_health(self):
        status, body, _ = self.call("GET", "/health")
        self.assertEqual(status, 200)
        self.assertEqual(body["status"], "ok")
        self.assertEqual(body["books"], len(NAMED) - 1 + CATALOG_BOOKS)


class ListBooksTest(ApiTestCase):
    def test_first_page(self):
        status, body, _ = self.call("GET", "/books")
        self.assertEqual(status, 200)
        self.assertEqual(body["total"], len(NAMED) - 1 + CATALOG_BOOKS)
        self.assertEqual(body["limit"], 20)
        self.assertEqual(body["offset"], 0)
        self.assertEqual(len(body["books"]), 20)

    def test_sorted_by_title(self):
        _, body, _ = self.call("GET", "/books?limit=100")
        titles = [book["title"] for book in body["books"]]
        self.assertEqual(titles, sorted(titles))

    def test_limit_and_offset(self):
        _, first, _ = self.call("GET", "/books?limit=10")
        _, page, _ = self.call("GET", "/books?limit=5&offset=5")
        self.assertEqual(page["books"], first["books"][5:10])

    def test_invalid_limit(self):
        for query in ["limit=0", "limit=abc", "offset=-1"]:
            with self.subTest(query=query):
                status, body, _ = self.call("GET", "/books?" + query)
                self.assertEqual(status, 400)
                self.assertIn("error", body)

    def test_search_title(self):
        _, body, _ = self.call("GET", "/books?q=Dune")
        self.assertEqual([book["id"] for book in body["books"]], [DUNE])

    def test_search_matches_author_too(self):
        _, body, _ = self.call("GET", "/books?q=Austen")
        self.assertEqual([book["title"] for book in body["books"]], ["Emma", "Persuasion"])

    def test_author_filter(self):
        _, body, _ = self.call("GET", "/books?author=Zola")
        self.assertEqual({book["id"] for book in body["books"]}, {GERMINAL, ASSOMMOIR})
        self.assertEqual(body["total"], 2)

    def test_inactive_books_not_listed(self):
        _, body, _ = self.call("GET", "/books?q=Orlando")
        self.assertEqual(body["total"], 0)


class GetBookTest(ApiTestCase):
    def test_get_book(self):
        status, body, _ = self.call("GET", "/books/%d" % HOBBIT)
        self.assertEqual(status, 200)
        self.assertEqual(body["title"], "The Hobbit")
        self.assertEqual(body["price_cents"], 1245)
        self.assertEqual(body["in_stock"], 8)

    def test_unknown_book(self):
        status, body, _ = self.call("GET", "/books/9999")
        self.assertEqual(status, 404)
        self.assertIn("error", body)

    def test_unknown_route(self):
        status, _, _ = self.call("GET", "/authors")
        self.assertEqual(status, 404)


if __name__ == "__main__":
    unittest.main()
