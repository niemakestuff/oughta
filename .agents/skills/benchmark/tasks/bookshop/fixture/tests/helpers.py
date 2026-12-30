"""The shared test fixture: a seeded shop database, and a server over a copy of it.

Building the seeded database takes a while (hundreds of books, customers and past orders, each
order in its own transaction, as the shop writes them), so it is built once per test run, as a
template, and every test works on a fresh copy of it.

Known data every test can rely on:

- books 1-12 are the NAMED books below, with the stock given there; book 12 (Orlando) is inactive;
- books 13-312 are catalog books with plenty of stock;
- customer 1 is alice@example.com (regular), 2 bob@example.com (member), 3 carol@example.com
  (regular); customers 4-43 are generated;
- 200 past orders from January to June 2026, by customers 4-43, of catalog books only; every 7th
  one is cancelled.
"""

import atexit
import json
import os
import shutil
import sys
import tempfile
import threading
import unittest
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if ROOT not in sys.path:
    sys.path.insert(0, ROOT)

from bookshop import db, isbn, orders  # noqa: E402
from bookshop.server import make_server  # noqa: E402

# (title, author, price in cents, copies in stock)
NAMED = [
    ("The Hobbit", "J.R.R. Tolkien", 1245, 8),
    ("Germinal", "Émile Zola", 950, 5),
    ("L'Assommoir", "Émile Zola", 1120, 2),
    ("Middlemarch", "George Eliot", 1400, 0),
    ("Dune", "Frank Herbert", 1075, 12),
    ("Emma", "Jane Austen", 875, 1),
    ("Persuasion", "Jane Austen", 825, 3),
    ("Ulysses", "James Joyce", 1800, 4),
    ("Beloved", "Toni Morrison", 1350, 6),
    ("Kindred", "Octavia E. Butler", 1230, 9),
    ("Solaris", "Stanisław Lem", 1100, 7),
    ("Orlando", "Virginia Woolf", 925, 2),
]
HOBBIT, GERMINAL, ASSOMMOIR, MIDDLEMARCH, DUNE, EMMA, PERSUASION, ULYSSES, BELOVED, KINDRED, SOLARIS, ORLANDO = range(1, 13)
CATALOG_BOOKS = 300
GENERATED_CUSTOMERS = 40
PAST_ORDERS = 200
ALICE, BOB, CAROL = 1, 2, 3


def make_isbn(n):
    first = "978%09d" % (100000 + n)
    return first + str(isbn.check_digit(first))


def _seed(conn):
    books = [{"isbn": make_isbn(i), "title": t, "author": a, "price_cents": p, "stock": s}
             for i, (t, a, p, s) in enumerate(NAMED, start=1)]
    for n in range(1, CATALOG_BOOKS + 1):
        books.append({"isbn": make_isbn(100 + n), "title": "Catalog Title %03d" % n,
                      "author": "Catalog Author %02d" % (n % 37), "price_cents": 500 + (n % 20) * 50, "stock": 60})
    db.add_books(conn, books)
    db.deactivate_book(conn, ORLANDO)
    db.add_customer(conn, "alice@example.com", "Alice")
    db.add_customer(conn, "bob@example.com", "Bob")
    db.add_customer(conn, "carol@example.com", "Carol")
    with conn:
        conn.execute("UPDATE customers SET tier = 'member' WHERE id = ?", (BOB,))
    for n in range(1, GENERATED_CUSTOMERS + 1):
        db.add_customer(conn, "customer%02d@example.com" % n, "Customer %02d" % n)
    for n in range(PAST_ORDERS):
        customer = 4 + n % GENERATED_CUSTOMERS
        first = 13 + (n * 7) % CATALOG_BOOKS
        lines = [{"book_id": first, "quantity": 1 + n % 3}]
        if n % 2:
            lines.append({"book_id": 13 + (first + 50) % CATALOG_BOOKS, "quantity": 1})
        when = "2026-%02d-%02dT%02d:00:00Z" % (1 + n % 6, 1 + n % 28, n % 24)
        order = orders.place_order(conn, customer, lines, None, now=when)
        if n % 7 == 0:
            orders.cancel_order(conn, order["id"])


_template = {}


def _template_path():
    if "path" not in _template:
        folder = tempfile.mkdtemp(prefix="bookshop-template-")
        atexit.register(shutil.rmtree, folder, True)
        path = os.path.join(folder, "shop.db")
        conn = db.connect(path)
        try:
            _seed(conn)
        finally:
            conn.close()
        _template["path"] = path
    return _template["path"]


def fresh_database(folder):
    """A copy of the seeded database in `folder`; returns its path."""
    path = os.path.join(folder, "shop.db")
    shutil.copyfile(_template_path(), path)
    return path


class ShopTestCase(unittest.TestCase):
    """Each test gets its own copy of the seeded database, open as self.conn."""

    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="bookshop-test-")
        self.db_path = fresh_database(self.folder)
        self.conn = db.connect(self.db_path)

    def tearDown(self):
        self.conn.close()
        shutil.rmtree(self.folder, ignore_errors=True)

    def stock_of(self, book_id):
        return self.conn.execute("SELECT quantity FROM stock WHERE book_id = ?", (book_id,)).fetchone()[0]


class ApiTestCase(ShopTestCase):
    """Also runs the API over the test's database, on a free port, as self.base."""

    def setUp(self):
        super().setUp()
        self.server = make_server(self.db_path, 0)
        self.thread = threading.Thread(target=self.server.serve_forever, args=(0.05,), daemon=True)
        self.thread.start()
        self.base = "http://127.0.0.1:%d" % self.server.server_address[1]

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        super().tearDown()

    def call(self, method, path, body=None, raw=None):
        """(status, parsed JSON body, headers)."""
        data = raw if raw is not None else (None if body is None else json.dumps(body).encode("utf-8"))
        request = urllib.request.Request(self.base + path, data=data, method=method)
        if data is not None:
            request.add_header("Content-Type", "application/json")
        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        try:
            with opener.open(request, timeout=10) as response:
                return response.status, json.loads(response.read().decode("utf-8")), response.headers
        except urllib.error.HTTPError as error:
            with error:
                text = error.read().decode("utf-8")
                return error.code, json.loads(text) if text else None, error.headers

    def order(self, customer_id, lines, code=None):
        body = {"customer_id": customer_id, "lines": [{"book_id": b, "quantity": q} for b, q in lines]}
        if code is not None:
            body["code"] = code
        return self.call("POST", "/orders", body)
