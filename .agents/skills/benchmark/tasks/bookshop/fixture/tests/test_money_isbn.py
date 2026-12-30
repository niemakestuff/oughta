import unittest

import helpers  # noqa: F401  (puts the project on sys.path)
from bookshop import isbn, money


class ParsePriceTest(unittest.TestCase):
    def test_two_decimals(self):
        self.assertEqual(money.parse_price("12.50"), 1250)

    def test_one_decimal(self):
        self.assertEqual(money.parse_price("12.5"), 1250)

    def test_whole_number(self):
        self.assertEqual(money.parse_price("12"), 1200)

    def test_refuses_invalid_prices(self):
        for text in ["12.505", "-1", "1,50", "", "abc", "1.2.3"]:
            with self.subTest(text=text), self.assertRaises(ValueError):
                money.parse_price(text)


class FormatPriceTest(unittest.TestCase):
    def test_formats_cents(self):
        self.assertEqual(money.format_price(1250), "12.50")
        self.assertEqual(money.format_price(5), "0.05")
        self.assertEqual(money.format_price(-1250), "-12.50")



class RoundingTest(unittest.TestCase):
    def test_halves_round_up(self):
        self.assertEqual(money.round_half_up_div(5, 2), 3)
        self.assertEqual(money.round_half_up_div(4, 2), 2)

    def test_percent_of(self):
        self.assertEqual(money.percent_of(6225, 10), 623)
        self.assertEqual(money.percent_of(1230, 5), 62)
        self.assertEqual(money.percent_of(0, 15), 0)


class IsbnTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(isbn.normalize("9780261102217"), "9780261102217")

    def test_wrong_check_digit(self):
        with self.assertRaises(ValueError):
            isbn.normalize("9780261102218")

    def test_wrong_length(self):
        with self.assertRaises(ValueError):
            isbn.normalize("978026110221")

    def test_check_digit(self):
        self.assertEqual(isbn.check_digit("978026110221"), 7)


if __name__ == "__main__":
    unittest.main()
