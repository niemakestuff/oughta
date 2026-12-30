import os
import subprocess
import sys
import unittest

from helpers import ROOT, ShopTestCase, BOB, CAROL, DUNE, EMMA, MIDDLEMARCH, ASSOMMOIR, make_isbn
from bookshop import db


class AdminTestCase(ShopTestCase):
    def admin(self, *args):
        """(exit code, stdout, stderr) of admin.py on this test's database."""
        self.conn.commit()
        env = dict(os.environ, PYTHONIOENCODING="utf-8")
        done = subprocess.run([sys.executable, "-B", os.path.join(ROOT, "admin.py"), "--db", self.db_path] + list(args),
                              capture_output=True, text=True, encoding="utf-8", env=env, timeout=60)
        return done.returncode, done.stdout, done.stderr


class AddBookTest(AdminTestCase):
    def test_add_book(self):
        code, out, _ = self.admin("add-book", "--isbn", make_isbn(9001), "--title", "Nadja", "--author", "André Breton",
                                  "--price", "9.40", "--stock", "3")
        self.assertEqual(code, 0)
        book = db.get_book(self.conn, int(out.strip()))
        self.assertEqual((book["title"], book["price_cents"], book["in_stock"]), ("Nadja", 940, 3))

    def test_price_with_one_decimal(self):
        _, out, _ = self.admin("add-book", "--isbn", make_isbn(9002), "--title", "T", "--author", "A", "--price", "12.5")
        self.assertEqual(db.get_book(self.conn, int(out.strip()))["price_cents"], 1250)

    def test_invalid_isbn(self):
        code, _, err = self.admin("add-book", "--isbn", "9780000000000", "--title", "T", "--author", "A", "--price", "1")
        self.assertEqual(code, 2)
        self.assertIn("ISBN", err)

    def test_invalid_price(self):
        code, _, _ = self.admin("add-book", "--isbn", make_isbn(9003), "--title", "T", "--author", "A", "--price", "1.999")
        self.assertEqual(code, 2)

    def test_duplicate_isbn(self):
        code, _, _ = self.admin("add-book", "--isbn", make_isbn(1), "--title", "T", "--author", "A", "--price", "1")
        self.assertEqual(code, 1)


class ImportBooksTest(AdminTestCase):
    def write(self, text):
        path = os.path.join(self.folder, "books.csv")
        with open(path, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        return path

    def test_import(self):
        path = self.write("isbn,title,author,price,stock\n%s,Nadja,André Breton,9.40,3\n%s,\"Paris, Texas\",Sam Shepard,7,0\n"
                          % (make_isbn(9101), make_isbn(9102)))
        code, out, _ = self.admin("import-books", path)
        self.assertEqual(code, 0)
        self.assertEqual(out.strip(), "imported 2 books")

    def test_header_required(self):
        path = self.write("%s,Nadja,André Breton,9.40,3\n" % make_isbn(9103))
        code, _, _ = self.admin("import-books", path)
        self.assertEqual(code, 2)


class StockCommandsTest(AdminTestCase):
    def test_restock(self):
        code, out, _ = self.admin("restock", str(DUNE), "5")
        self.assertEqual((code, out.strip()), (0, "17"))

    def test_restock_unknown_book(self):
        code, _, _ = self.admin("restock", "9999", "5")
        self.assertEqual(code, 1)

    def test_low_stock(self):
        code, out, _ = self.admin("low-stock")
        self.assertEqual(code, 0)
        ids = [int(line.split("\t")[0]) for line in out.splitlines()]
        self.assertEqual(ids, [MIDDLEMARCH, EMMA, ASSOMMOIR])



class SetTierTest(AdminTestCase):
    def test_make_member(self):
        code, _, _ = self.admin("set-tier", "carol@example.com", "member")
        self.assertEqual(code, 0)
        self.assertEqual(db.get_customer(self.conn, CAROL)["tier"], "member")

    def test_unknown_customer(self):
        code, _, _ = self.admin("set-tier", "nobody@example.com", "member")
        self.assertEqual(code, 1)

    def test_unknown_tier(self):
        code, _, _ = self.admin("set-tier", "carol@example.com", "gold")
        self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()
