import unittest

from helpers import ApiTestCase, ALICE


class CreateCustomerTest(ApiTestCase):
    def test_create(self):
        status, body, _ = self.call("POST", "/customers", {"email": " dora@example.com ", "name": " Dora "})
        self.assertEqual(status, 201)
        self.assertEqual(body["email"], "dora@example.com")
        self.assertEqual(body["name"], "Dora")
        self.assertEqual(body["tier"], "regular")
        self.assertIsInstance(body["id"], int)

    def test_invalid_email(self):
        for email in ["", "nobody", "a@b", "a b@example.com", 42]:
            with self.subTest(email=email):
                status, _, _ = self.call("POST", "/customers", {"email": email, "name": "X"})
                self.assertEqual(status, 400)

    def test_name_required(self):
        status, _, _ = self.call("POST", "/customers", {"email": "fay@example.com", "name": "  "})
        self.assertEqual(status, 400)

    def test_duplicate_email(self):
        status, body, _ = self.call("POST", "/customers", {"email": "alice@example.com", "name": "Alice 2"})
        self.assertEqual(status, 409)
        self.assertIn("error", body)

    def test_invalid_json(self):
        status, body, _ = self.call("POST", "/customers", raw=b"{not json")
        self.assertEqual(status, 400)
        self.assertIn("error", body)

    def test_body_must_be_object(self):
        status, _, _ = self.call("POST", "/customers", [1, 2])
        self.assertEqual(status, 400)


class GetCustomerTest(ApiTestCase):
    def test_get(self):
        status, body, _ = self.call("GET", "/customers/%d" % ALICE)
        self.assertEqual(status, 200)
        self.assertEqual(body["email"], "alice@example.com")

    def test_unknown(self):
        status, _, _ = self.call("GET", "/customers/9999")
        self.assertEqual(status, 404)


if __name__ == "__main__":
    unittest.main()
