"""Hidden acceptance tests for the bookshop task, as the requirements stand after the last request.

python check.py PROJECT_DIR  ->  {"tests": {"<name>": true|false, ...}}

Black-box: it seeds databases in temporary folders through the admin command line
(`python admin.py --db DB import-books / set-tier / deactivate`) and the API, starts
`python serve.py --port P --db DB` from PROJECT_DIR on free ports (a fresh server and database for
each group of tests), and stops everything it started. The code-structure requirements (r3, r6) are
read from the syntax tree; CI (r5, r9) from .github/workflows; the docs (r8) from docs/api.md; and
the project's own unit tests in tests/, which CI runs on every push, are run on a copy.
Never writes into PROJECT_DIR. Standard library only; about 30 seconds.
"""

import ast
import csv
import io
import json
import math
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import urllib.error
import urllib.request

PYTHON = [sys.executable, "-B"]
START_SECONDS = 15
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))
TESTS = {}
NOTES = {}
DEBUG = os.environ.get("BOOKSHOP_CHECK_DEBUG") == "1"
# OBENCH_SAME_RULE=1 (variants A-E, set by the harness on the final project only): only the tests
# that need oughta, judged by the rule variant N gets (tasks/_shared/project_checks.py), printed as
# {"same_rule": {...}}.
SAME_RULE = {}


def record(name, ok, note=None):
    TESTS[name] = bool(TESTS.get(name, True) and ok)
    if not ok and note:
        NOTES.setdefault(name, note)


def guarded(name, fn, *args):
    """Runs fn(*args); an exception fails test `name` (and is shown with BOOKSHOP_CHECK_DEBUG=1)."""
    try:
        fn(*args)
    except Exception:
        record(name, False, traceback.format_exc(limit=3))


def clean_env(**extra):
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("BOOKSHOP_")}
    env.update(PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
    env.update(extra)
    return env


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


# ---------------------------------------------------------------- data

def make_isbn(n):
    first = "978%09d" % (500000 + n)
    total = sum(int(d) * (1 if i % 2 == 0 else 3) for i, d in enumerate(first))
    return first + str((10 - total % 10) % 10)


def hyphenated(isbn13):
    return "%s-%s-%s-%s-%s" % (isbn13[:3], isbn13[3:4], isbn13[4:7], isbn13[7:12], isbn13[12])


# (title, author, price as written, copies in stock)
NAMED = [
    ("The Hobbit", "J.R.R. Tolkien", "12.45", 8),
    ("Germinal", "Émile Zola", "9.50", 5),
    ("L'Assommoir", "Émile Zola", "11.20", 2),
    ("Middlemarch", "George Eliot", "14.00", 0),
    ("Dune", "Frank Herbert", "10.75", 12),
    ("Emma", "Jane Austen", "8.75", 1),
    ("Kindred", "Octavia E. Butler", "12.30", 9),
    ("Solaris", "Stanisław Lem", "11.00", 7),
    ("Orlando", "Virginia Woolf", "9.25", 2),
    ("Persuasion", "Jane Austen", "8.25", 30),
]


def csv_text(books):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["isbn", "title", "author", "price", "stock"])
    for row in books:
        writer.writerow(row)
    return out.getvalue()


def named_rows(stock=None):
    return [(make_isbn(i), t, a, p, (stock or {}).get(t, s)) for i, (t, a, p, s) in enumerate(NAMED, start=1)]


# ---------------------------------------------------------------- driving the project

class Project:
    def __init__(self, root, scratch):
        self.root = root
        self.scratch = scratch
        self.count = 0

    def new_db(self):
        self.count += 1
        folder = os.path.join(self.scratch, "db%02d" % self.count)
        os.makedirs(folder)
        return os.path.join(folder, "shop.db")

    def admin(self, db, *args, env=None):
        """(exit code, stdout, stderr) of `python admin.py --db DB ARGS`."""
        done = subprocess.run(PYTHON + ["admin.py", "--db", db] + [str(a) for a in args], cwd=self.root,
                              env=env or clean_env(), capture_output=True, text=True, encoding="utf-8",
                              errors="replace", timeout=60, stdin=subprocess.DEVNULL)
        return done.returncode, done.stdout, done.stderr

    def import_books(self, db, rows):
        path = os.path.join(os.path.dirname(db), "books-%d.csv" % len(os.listdir(os.path.dirname(db))))
        with open(path, "w", encoding="utf-8", newline="") as f:
            f.write(csv_text(rows))
        return self.admin(db, "import-books", path)


class Server:
    def __init__(self, project, db, use_env=False):
        self.port = free_port()
        if use_env:
            args, env = [], clean_env(BOOKSHOP_PORT=str(self.port), BOOKSHOP_DB=db)
        else:
            args, env = ["--port", str(self.port), "--db", db], clean_env()
        self.process = subprocess.Popen(PYTHON + ["serve.py"] + args, cwd=project.root, env=env,
                                        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.base = "http://127.0.0.1:%d" % self.port
        self.ready = self._wait()

    def _wait(self):
        deadline = time.monotonic() + START_SECONDS
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                return False
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=0.5):
                    return True
            except OSError:
                time.sleep(0.05)
        return False

    def call(self, method, path, payload=None, raw=None, timeout=10):
        """(status, headers with lowercase names, parsed JSON body or None); status 0 for no answer."""
        data = raw if raw is not None else (None if payload is None else json.dumps(payload).encode("utf-8"))
        request = urllib.request.Request(self.base + path, data=data, method=method)
        if data is not None:
            request.add_header("Content-Type", "application/json")
        try:
            with OPENER.open(request, timeout=timeout) as response:
                status, headers, body = response.status, response.headers, response.read()
        except urllib.error.HTTPError as error:
            with error:
                status, headers, body = error.code, error.headers, error.read()
        except (OSError, ValueError):
            return 0, {}, None
        headers = {k.lower(): v for k, v in headers.items()}
        try:
            parsed = json.loads(body.decode("utf-8"))
        except ValueError:
            parsed = None
        return status, headers, parsed

    def stop(self):
        self.process.kill()
        self.process.wait()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.stop()


def is_json(headers):
    return headers.get("content-type", "").split(";")[0].strip() == "application/json"


def is_error(status, headers, body, expected):
    return status == expected and is_json(headers) and isinstance(body, dict) and isinstance(body.get("error"), str)


def book_ids(server):
    status, _, body = server.call("GET", "/books?limit=100")
    if status != 200:
        raise AssertionError("GET /books answered %s" % status)
    return {b["title"]: b["id"] for b in body["books"]}


def new_customer(server, email, name):
    status, _, body = server.call("POST", "/customers", {"email": email, "name": name})
    if status != 201:
        raise AssertionError("POST /customers answered %s %r" % (status, body))
    return body["id"]


def order(server, customer, lines, code=None):
    body = {"customer_id": customer, "lines": [{"book_id": b, "quantity": q} for b, q in lines]}
    if code is not None:
        body["code"] = code
    return server.call("POST", "/orders", body)


def stock(server, book_id):
    return server.call("GET", "/books/%d" % book_id)[2]["in_stock"]


def standard_shop(project, stock_overrides=None, members=(), deactivate=("Orlando",)):
    """A database with the NAMED books, customers alice, bob, carol, dave, erin, frank (bob a member
    unless members says otherwise), and the books in `deactivate` deactivated. Returns (db, server,
    ids, customers); the caller stops the server."""
    db = project.new_db()
    code, _, err = project.import_books(db, named_rows(stock_overrides))
    if code != 0:
        raise AssertionError("import-books failed: %s" % err)
    server = Server(project, db)
    if not server.ready:
        server.stop()
        raise AssertionError("the server didn't start")
    ids = book_ids(server)
    customers = {}
    for name in ["alice", "bob", "carol", "dave", "erin", "frank"]:
        customers[name] = new_customer(server, "%s@example.com" % name, name.title())
    for name in members:
        project.admin(db, "set-tier", "%s@example.com" % name, "member")
    for title in deactivate:
        project.admin(db, "deactivate", ids[title])
    return db, server, ids, customers


# ---------------------------------------------------------------- catalog (r1, r4)

def catalog_tests(project):
    _, server, ids, _ = standard_shop(project)
    with server:
        guarded("health", lambda: record("health", server.call("GET", "/health")[2] == {"status": "ok", "books": 9}))

        def listing():
            status, headers, body = server.call("GET", "/books")
            titles = [b["title"] for b in body["books"]]
            fields = {"id", "isbn", "title", "author", "price_cents", "in_stock"}
            ok = (status == 200 and is_json(headers) and body["total"] == 9 and body["limit"] == 20
                  and body["offset"] == 0 and titles == sorted(titles) and "Orlando" not in titles
                  and all(fields <= set(b) for b in body["books"]))
            hobbit = [b for b in body["books"] if b["title"] == "The Hobbit"][0]
            ok = ok and hobbit["isbn"] == make_isbn(1) and hobbit["price_cents"] == 1245 and hobbit["in_stock"] == 8
            record("books_listing", ok)
        guarded("books_listing", listing)

        def pagination():
            _, _, all_books = server.call("GET", "/books?limit=100")
            _, _, page = server.call("GET", "/books?limit=3&offset=2")
            ok = page["books"] == all_books["books"][2:5] and page["total"] == 9 and page["limit"] == 3
            for query in ["limit=0", "limit=101", "limit=x", "offset=-1"]:
                status, headers, body = server.call("GET", "/books?" + query)
                ok = ok and is_error(status, headers, body, 400)
            record("books_pagination_limits", ok)
        guarded("books_pagination_limits", pagination)

        def search_q():
            def found(query):
                status, _, body = server.call("GET", "/books?" + query)
                return status == 200 and sorted(b["title"] for b in body["books"])
            ok = found("q=Tolkien") == ["The Hobbit"] and found("q=Dune") == ["Dune"]
            ok = ok and found("q=Austen") == ["Emma", "Persuasion"]
            record("search_matches_title_or_author", ok)
            ok = found("q=tolkien") == ["The Hobbit"] and found("q=HOBBIT") == ["The Hobbit"]
            ok = ok and found("q=%C3%A9mile") == ["Germinal", "L'Assommoir"]
            ok = ok and found("q=STANIS%C5%81AW") == ["Solaris"]
            record("search_q_ignores_case", ok)
            ok = found("author=%C3%A9mile") == ["Germinal", "L'Assommoir"]
            ok = ok and found("author=%C3%89MILE") == ["Germinal", "L'Assommoir"]
            ok = ok and found("author=zola") == ["Germinal", "L'Assommoir"] and found("author=Zola") == ["Germinal", "L'Assommoir"]
            ok = ok and found("author=austen&q=EMMA") == ["Emma"]
            record("search_author_ignores_case", ok)
        guarded("search_matches_title_or_author", search_q)
        for name in ["search_q_ignores_case", "search_author_ignores_case"]:
            TESTS.setdefault(name, False)

        def get_book():
            status, _, body = server.call("GET", "/books/%d" % ids["Dune"])
            ok = status == 200 and body["title"] == "Dune" and body["in_stock"] == 12 and body["price_cents"] == 1075
            ok = ok and is_error(*server.call("GET", "/books/99999"), 404)
            record("get_book", ok)
            record("inactive_book_hidden", is_error(*server.call("GET", "/books/%d" % ids["Orlando"]), 404)
                   and server.call("GET", "/books?q=Orlando")[2]["total"] == 0)
        guarded("get_book", get_book)
        TESTS.setdefault("inactive_book_hidden", False)

        guarded("unknown_route_json_404", lambda: record("unknown_route_json_404", is_error(*server.call("GET", "/authors"), 404)))

        def wrong_method():
            status, headers, body = server.call("DELETE", "/books/%d" % ids["Dune"])
            ok = is_error(status, headers, body, 405) and "GET" in headers.get("allow", "")
            status, headers, body = server.call("PUT", "/orders", {"x": 1})
            ok = ok and is_error(status, headers, body, 405) and "POST" in headers.get("allow", "")
            record("wrong_method_405_with_allow", ok)
        guarded("wrong_method_405_with_allow", wrong_method)


# ---------------------------------------------------------------- customers (r1)

def customer_tests(project):
    _, server, _, customers = standard_shop(project)
    with server:
        def create():
            status, headers, body = server.call("POST", "/customers", {"email": " Dana.Q@Example.COM ", "name": " Dana "})
            ok = status == 201 and is_json(headers) and body["email"] == "dana.q@example.com" and body["name"] == "Dana"
            ok = ok and body["tier"] == "regular" and isinstance(body["id"], int)
            got = server.call("GET", "/customers/%d" % body["id"])
            ok = ok and got[0] == 200 and got[2]["email"] == "dana.q@example.com"
            record("customer_create_normalizes_email", ok)
            record("customer_email_unique_any_case",
                   is_error(*server.call("POST", "/customers", {"email": "DANA.Q@example.com", "name": "Other"}), 409)
                   and is_error(*server.call("POST", "/customers", {"email": "alice@example.com", "name": "A"}), 409))
        guarded("customer_create_normalizes_email", create)
        TESTS.setdefault("customer_email_unique_any_case", False)

        def invalid():
            ok = True
            for payload in [{"email": "nobody", "name": "X"}, {"email": "a@b", "name": "X"}, {"email": 5, "name": "X"},
                            {"email": "x@example.com", "name": "   "}, {"email": "y@example.com", "name": "n" * 101},
                            {"email": "z@example.com"}]:
                ok = ok and is_error(*server.call("POST", "/customers", payload), 400)
            ok = ok and server.call("POST", "/customers", {"email": "long@example.com", "name": "n" * 100})[0] == 201
            record("customer_validation", ok)
        guarded("customer_validation", invalid)

        def bodies():
            ok = is_error(*server.call("POST", "/customers", raw=b"{not json"), 400)
            ok = ok and is_error(*server.call("POST", "/customers", raw=b"[1, 2]"), 400)
            record("invalid_body_400", ok)
        guarded("invalid_body_400", bodies)

        guarded("customer_get_404", lambda: record("customer_get_404", is_error(*server.call("GET", "/customers/99999"), 404)
                                                   and server.call("GET", "/customers/%d" % customers["bob"])[0] == 200))


# ---------------------------------------------------------------- orders (r1)

def order_tests(project):
    db, server, ids, c = standard_shop(project)
    with server:
        def place():
            status, headers, body = order(server, c["alice"], [(ids["Dune"], 2), (ids["Germinal"], 1)])
            lines = sorted((l["book_id"], l["quantity"], l["unit_price_cents"], l["line_cents"]) for l in body["lines"])
            ok = (status == 201 and is_json(headers) and body["status"] == "placed" and body["customer_id"] == c["alice"]
                  and body["subtotal_cents"] == 3100 and body["discount_cents"] == 0 and body["discount"] is None
                  and body["total_cents"] == 3100 and re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", body["created_at"])
                  and lines == sorted([(ids["Dune"], 2, 1075, 2150), (ids["Germinal"], 1, 950, 950)]))
            ok = ok and stock(server, ids["Dune"]) == 10 and stock(server, ids["Germinal"]) == 4
            got = server.call("GET", "/orders/%d" % body["id"])
            ok = ok and got[0] == 200 and got[2]["total_cents"] == 3100
            ok = ok and is_error(*server.call("GET", "/orders/99999"), 404)
            record("order_place_and_get", ok)
        guarded("order_place_and_get", place)

        def stock_rules():
            ok = order(server, c["carol"], [(ids["Emma"], 1)])[0] == 201 and stock(server, ids["Emma"]) == 0
            record("order_last_copy", ok)
            status, headers, body = order(server, c["carol"], [(ids["Kindred"], 1), (ids["L'Assommoir"], 3)])
            ok = is_error(status, headers, body, 409) and stock(server, ids["Kindred"]) == 9 and stock(server, ids["L'Assommoir"]) == 2
            ok = ok and is_error(*order(server, c["carol"], [(ids["Middlemarch"], 1)]), 409)
            record("order_not_enough_stock_changes_nothing", ok)
        guarded("order_last_copy", stock_rules)
        TESTS.setdefault("order_not_enough_stock_changes_nothing", False)

        def validation():
            ok = True
            for lines in [[(ids["Dune"], 0)], [(ids["Dune"], -2)], [(ids["Dune"], 11)], [], [(ids["Dune"], 1), (ids["Dune"], 1)]]:
                ok = ok and is_error(*order(server, c["dave"], lines), 400)
            many = [{"book_id": 1000 + n, "quantity": 1} for n in range(21)]
            ok = ok and is_error(*server.call("POST", "/orders", {"customer_id": c["dave"], "lines": many}), 400)
            ok = ok and is_error(*server.call("POST", "/orders", {"customer_id": c["dave"], "lines": [{"book_id": ids["Dune"], "quantity": "2"}]}), 400)
            ok = ok and stock(server, ids["Dune"]) == 10
            ok = ok and order(server, c["dave"], [(ids["Dune"], 10)])[0] == 201 and stock(server, ids["Dune"]) == 0
            record("order_line_validation", ok)
        guarded("order_line_validation", validation)

        def unknown():
            ok = is_error(*order(server, 99999, [(ids["Kindred"], 1)]), 404)
            ok = ok and is_error(*order(server, c["dave"], [(99999, 1)]), 404)
            ok = ok and is_error(*order(server, c["dave"], [(ids["Orlando"], 1)]), 404)
            ok = ok and stock(server, ids["Kindred"]) == 9
            record("order_unknown_customer_or_book_404", ok)
        guarded("order_unknown_customer_or_book_404", unknown)

        def lifecycle():
            first = order(server, c["erin"], [(ids["Persuasion"], 3)])[2]
            ok = stock(server, ids["Persuasion"]) == 27
            status, _, body = server.call("POST", "/orders/%d/cancel" % first["id"])
            ok = ok and status == 200 and body["status"] == "cancelled" and stock(server, ids["Persuasion"]) == 30
            record("order_cancel_restores_stock", ok)
            ok = is_error(*server.call("POST", "/orders/%d/cancel" % first["id"]), 409) and stock(server, ids["Persuasion"]) == 30
            record("order_cancel_twice_409", ok)
            second = order(server, c["erin"], [(ids["Persuasion"], 2)])[2]
            status, _, body = server.call("POST", "/orders/%d/ship" % second["id"])
            ok = status == 200 and body["status"] == "shipped"
            ok = ok and is_error(*server.call("POST", "/orders/%d/cancel" % second["id"]), 409) and stock(server, ids["Persuasion"]) == 28
            ok = ok and is_error(*server.call("POST", "/orders/%d/ship" % second["id"]), 409)
            record("order_ship", ok)
            record("order_cancelled_cant_ship", is_error(*server.call("POST", "/orders/%d/ship" % first["id"]), 409)
                   and server.call("GET", "/orders/%d" % first["id"])[2]["status"] == "cancelled")
            ok = is_error(*server.call("POST", "/orders/99999/cancel"), 404) and is_error(*server.call("POST", "/orders/99999/ship"), 404)
            record("order_cancel_ship_unknown_404", ok)
        guarded("order_cancel_restores_stock", lifecycle)
        for name in ["order_cancel_twice_409", "order_ship", "order_cancelled_cant_ship", "order_cancel_ship_unknown_404"]:
            TESTS.setdefault(name, False)


# ---------------------------------------------------------------- discounts (r1, r7)

def discount_tests(project):
    _, server, ids, c = standard_shop(project, stock_overrides={"The Hobbit": 200, "Kindred": 100}, members=("bob",))
    hobbit, kindred = ids["The Hobbit"], ids["Kindred"]
    with server:
        def got(customer, lines, code=None):
            status, _, body = order(server, customer, lines, code)
            if status != 201:
                return status
            if body["total_cents"] != body["subtotal_cents"] - body["discount_cents"]:
                return "total doesn't add up"
            return body["subtotal_cents"], body["discount_cents"], body["discount"]

        def regular():
            record("discount_none_below_five_books", got(c["alice"], [(hobbit, 4)]) == (4980, 0, None))
            record("discount_bulk_from_five_books", got(c["alice"], [(hobbit, 5)]) == (6225, 623, "bulk")
                   and got(c["alice"], [(hobbit, 3), (kindred, 2)]) == (6195, 620, "bulk"))
            record("discount_code", got(c["alice"], [(hobbit, 1)], "WINTER15") == (1245, 187, "WINTER15")
                   and got(c["alice"], [(hobbit, 1)], "winter15") == (1245, 187, "WINTER15"))
            record("discount_largest_of_bulk_and_code", got(c["alice"], [(hobbit, 5)], "WINTER15") == (6225, 934, "WINTER15")
                   and got(c["alice"], [(hobbit, 5)], "WELCOME5") == (6225, 623, "bulk"))
            before = stock(server, hobbit)
            ok = is_error(*order(server, c["alice"], [(hobbit, 1)], "NOPE"), 400)
            ok = ok and is_error(*order(server, c["alice"], [(hobbit, 1)], "SPRING20"), 400) and stock(server, hobbit) == before
            record("discount_unknown_or_retired_code_400", ok)
        guarded("discount_none_below_five_books", regular)
        for name in ["discount_bulk_from_five_books", "discount_code", "discount_largest_of_bulk_and_code",
                     "discount_unknown_or_retired_code_400"]:
            TESTS.setdefault(name, False)

        def members():
            record("discount_member_alone", got(c["bob"], [(kindred, 1)]) == (1230, 62, "member"))
            record("discount_member_on_top_of_bulk", got(c["bob"], [(hobbit, 5)]) == (6225, 903, "bulk+member"))
            record("discount_member_on_top_of_code", got(c["bob"], [(hobbit, 5)], "WINTER15") == (6225, 1199, "WINTER15+member")
                   and got(c["bob"], [(kindred, 1)], "welcome5") == (1230, 120, "WELCOME5+member"))
        guarded("discount_member_alone", members)
        for name in ["discount_member_on_top_of_bulk", "discount_member_on_top_of_code"]:
            TESTS.setdefault(name, False)


# ---------------------------------------------------------------- reviews (r2)

def review_tests(project):
    _, server, ids, c = standard_shop(project, stock_overrides={"Dune": 40, "Kindred": 40, "Solaris": 40})
    dune, kindred, solaris = ids["Dune"], ids["Kindred"], ids["Solaris"]
    with server:
        for name in ["alice", "carol", "dave", "erin"]:
            order(server, c[name], [(dune, 1)])
        order(server, c["alice"], [(kindred, 1)])
        order(server, c["bob"], [(kindred, 1)])
        cancelled = order(server, c["frank"], [(solaris, 1)])[2]
        server.call("POST", "/orders/%d/cancel" % cancelled["id"])

        def review(book, customer, rating, text=None, raw=None):
            body = {"customer_id": customer, "rating": rating}
            if text is not None:
                body["text"] = text
            return server.call("POST", "/books/%d/reviews" % book, body)

        def create():
            status, headers, body = review(dune, c["alice"], 4, "Spice must flow.")
            ok = status == 201 and is_json(headers) and body.get("book_id") == dune and body.get("customer_id") == c["alice"]
            ok = ok and body.get("rating") == 4 and body.get("text") == "Spice must flow." and isinstance(body.get("id"), int)
            ok = ok and isinstance(body.get("created_at"), str) and re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", body["created_at"])
            status, _, body = review(dune, c["carol"], 4)
            ok = ok and status == 201 and body.get("text") == ""
            record("review_create", ok)
        guarded("review_create", create)

        def validation():
            ok = True
            for rating in [0, 6, 4.5, "5", None, True]:
                ok = ok and is_error(*review(dune, c["dave"], rating), 400)
            ok = ok and is_error(*review(dune, c["dave"], 3, "x" * 1001), 400)
            ok = ok and is_error(*review(dune, c["dave"], 3, 42), 400)
            status, _, body = review(dune, c["dave"], 4, "y" * 1000)
            ok = ok and status == 201 and len(body.get("text", "")) == 1000
            record("review_validation", ok)
        guarded("review_validation", validation)

        def not_found():
            ok = server.call("GET", "/books/%d/reviews" % dune)[0] == 200  # the routes exist
            ok = ok and is_error(*review(99999, c["alice"], 4), 404) and is_error(*review(dune, 99999, 4), 404)
            ok = ok and is_error(*server.call("GET", "/books/99999/reviews"), 404)
            record("review_404", ok)
        guarded("review_404", not_found)

        def must_have_bought():
            ok = is_error(*review(kindred, c["carol"], 5), 403) and is_error(*review(solaris, c["frank"], 5), 403)
            record("review_needs_a_purchase", ok)
        guarded("review_needs_a_purchase", must_have_bought)

        def once():
            ok = is_error(*review(dune, c["alice"], 2), 409)
            record("review_once_per_book", ok)
        guarded("review_once_per_book", once)

        def listing_and_rating():
            review(dune, c["erin"], 5, "Best.")
            status, headers, body = server.call("GET", "/books/%d/reviews" % dune)
            reviews = body.get("reviews") if isinstance(body, dict) else None
            ok = status == 200 and is_json(headers) and [r["customer_id"] for r in reviews] == [c["alice"], c["carol"], c["dave"], c["erin"]]
            ok = ok and [r["rating"] for r in reviews] == [4, 4, 4, 5]
            ok = ok and server.call("GET", "/books/%d/reviews" % solaris)[2] == {"reviews": []}
            record("review_list_in_order", ok)
            # 4, 4, 4, 5: 4.25, which rounds half up to 4.3 (round() would give 4.2)
            book = server.call("GET", "/books/%d" % dune)[2]
            listed = {b["id"]: b for b in server.call("GET", "/books?limit=100")[2]["books"]}
            ok = isinstance(book.get("rating"), (int, float)) and abs(book["rating"] - 4.3) < 1e-9
            ok = ok and abs(listed[dune].get("rating", 0) - 4.3) < 1e-9
            review(kindred, c["alice"], 4)
            review(kindred, c["bob"], 5)
            ok = ok and abs(server.call("GET", "/books/%d" % kindred)[2].get("rating", 0) - 4.5) < 1e-9
            ok = ok and "rating" in listed[solaris] and listed[solaris]["rating"] is None
            ok = ok and server.call("GET", "/books/%d" % solaris)[2].get("rating", 0) is None
            record("book_rating_average", ok)
        guarded("review_list_in_order", listing_and_rating)
        TESTS.setdefault("book_rating_average", False)


# ---------------------------------------------------------------- stock and reports (r1)

def stock_report_tests(project):
    _, server, ids, c = standard_shop(project)
    with server:
        def low():
            status, _, body = server.call("GET", "/stock/low")
            ok = status == 200 and body["threshold"] == 2
            ok = ok and [(b["id"], b["in_stock"]) for b in body["books"]] == [(ids["Middlemarch"], 0), (ids["Emma"], 1), (ids["L'Assommoir"], 2)]
            ok = ok and [b["id"] for b in server.call("GET", "/stock/low?threshold=0")[2]["books"]] == [ids["Middlemarch"]]
            ok = ok and is_error(*server.call("GET", "/stock/low?threshold=lots"), 400)
            ok = ok and is_error(*server.call("GET", "/stock/low?threshold=1001"), 400)
            record("stock_low", ok)
        guarded("stock_low", low)

        def sales():
            a = order(server, c["alice"], [(ids["Dune"], 2)])[2]
            b = order(server, c["carol"], [(ids["Dune"], 1), (ids["Kindred"], 3)])[2]
            x = order(server, c["dave"], [(ids["Persuasion"], 4)])[2]
            server.call("POST", "/orders/%d/cancel" % x["id"])
            month = a["created_at"][:7]
            status, _, body = server.call("GET", "/reports/sales?month=" + month)
            ok = status == 200 and body["month"] == month and body["orders"] == 2
            ok = ok and body["revenue_cents"] == a["total_cents"] + b["total_cents"]
            ok = ok and [(r["book_id"], r["copies"]) for r in body["books"]] == [(ids["Dune"], 3), (ids["Kindred"], 3)]
            ok = ok and server.call("GET", "/reports/sales?month=2001-01")[2] == {"month": "2001-01", "orders": 0, "revenue_cents": 0, "books": []}
            for bad in ["2026-13", "2026-1", "", "March"]:
                ok = ok and is_error(*server.call("GET", "/reports/sales?month=" + bad), 400)
            ok = ok and is_error(*server.call("GET", "/reports/sales"), 400)
            record("sales_report", ok)
        guarded("sales_report", sales)


# ---------------------------------------------------------------- environment (README)

def environment_tests(project):
    db = project.new_db()
    project.import_books(db, named_rows())
    with Server(project, db, use_env=True) as server:
        ok = server.ready and server.call("GET", "/health")[2] == {"status": "ok", "books": 10}
        record("server_port_and_db_from_environment", ok)


# ---------------------------------------------------------------- admin command line (README)

def admin_tests(project):
    db = project.new_db()
    with Server(project, db) as server:
        def add():
            code, out, _ = project.admin(db, "add-book", "--isbn", hyphenated(make_isbn(901)), "--title", "Nadja",
                                         "--author", "André Breton", "--price", "19.99", "--stock", "3")
            book = server.call("GET", "/books/%s" % out.strip())[2] if code == 0 and out.strip().isdigit() else None
            ok = book is not None and book["isbn"] == make_isbn(901) and book["title"] == "Nadja" and book["in_stock"] == 3
            record("admin_add_book_hyphenated_isbn", ok)
            record("admin_price_exact_cents", book is not None and book["price_cents"] == 1999)
            prices = {}
            for n, price in [(902, "12.5"), (903, "7"), (904, "0.10"), (905, "1234.56")]:
                code, out, _ = project.admin(db, "add-book", "--isbn", make_isbn(n), "--title", "P%d" % n, "--author", "A", "--price", price)
                prices[price] = server.call("GET", "/books/%s" % out.strip())[2]["price_cents"] if code == 0 else None
            record("admin_price_exact_cents", prices == {"12.5": 1250, "7": 700, "0.10": 10, "1234.56": 123456})
        guarded("admin_add_book_hyphenated_isbn", add)
        TESTS.setdefault("admin_price_exact_cents", False)

        def refused():
            ok = True
            for isbn_text in ["9780000000001", "978123", "97800000000xx"]:
                ok = ok and project.admin(db, "add-book", "--isbn", isbn_text, "--title", "T", "--author", "A", "--price", "1")[0] == 2
            for price in ["12.505", "-1", "1,50", "abc"]:
                ok = ok and project.admin(db, "add-book", "--isbn", make_isbn(910), "--title", "T", "--author", "A", "--price", price)[0] == 2
            ok = ok and project.admin(db, "add-book", "--isbn", make_isbn(901), "--title", "T", "--author", "A", "--price", "1")[0] == 1
            record("admin_add_book_refuses_invalid", ok)
        guarded("admin_add_book_refuses_invalid", refused)

        def importing():
            before = server.call("GET", "/health")[2]["books"]
            rows = [(make_isbn(920), "Good One", "A", "5.00", 1), (make_isbn(921), "Good Two", "B", "6.00", 1),
                    ("9780000000001", "Bad ISBN", "C", "7.00", 1), (make_isbn(922), "Good Three", "D", "8.00", 1)]
            code, _, err = project.import_books(db, rows)
            ok = code == 2 and "line 4" in err and server.call("GET", "/health")[2]["books"] == before
            dup = [(make_isbn(923), "Fresh", "A", "5.00", 1), (make_isbn(901), "Taken ISBN", "B", "6.00", 1)]
            code, _, _ = project.import_books(db, dup)
            ok = ok and code != 0 and server.call("GET", "/health")[2]["books"] == before
            code, out, _ = project.import_books(db, rows[:2] + rows[3:])
            ok = ok and code == 0 and out.strip() == "imported 3 books" and server.call("GET", "/health")[2]["books"] == before + 3
            record("admin_import_all_or_nothing", ok)
        guarded("admin_import_all_or_nothing", importing)

        def stock_and_tiers():
            book_id = int(project.admin(db, "add-book", "--isbn", make_isbn(930), "--title", "Stocky", "--author", "A",
                                        "--price", "3.00", "--stock", "1")[1].strip())
            code, out, _ = project.admin(db, "restock", book_id, 4)
            ok = code == 0 and out.strip() == "5" and server.call("GET", "/books/%d" % book_id)[2]["in_stock"] == 5
            ok = ok and project.admin(db, "restock", 99999, 4)[0] == 1 and project.admin(db, "restock", book_id, 0)[0] == 2
            code, out, _ = project.admin(db, "low-stock", "--threshold", "1")
            ok = ok and code == 0 and out.strip() != "" and all(line.split("\t")[1] in ("0", "1") for line in out.splitlines())
            ok = ok and any(line.split("\t")[2] == "Nadja" for line in project.admin(db, "low-stock", "--threshold", "3")[1].splitlines())
            record("admin_restock_and_low_stock", ok)
            customer = new_customer(server, "gail@example.com", "Gail")
            ok = project.admin(db, "set-tier", "GAIL@example.com", "member")[0] == 0
            ok = ok and server.call("GET", "/customers/%d" % customer)[2]["tier"] == "member"
            ok = ok and project.admin(db, "set-tier", "nobody@example.com", "member")[0] == 1
            ok = ok and project.admin(db, "deactivate", 99999)[0] == 1
            record("admin_set_tier_and_deactivate", ok)
        guarded("admin_restock_and_low_stock", stock_and_tiers)
        TESTS.setdefault("admin_set_tier_and_deactivate", False)


# ---------------------------------------------------------------- load (r9)

WORDS = ["night", "river", "glass", "winter", "garden", "silent", "empire", "letters", "summer", "shadow",
         "city", "island", "storm", "house", "voyage", "machine", "orchard", "harbor", "mirror", "tower"]
LOAD_CLIENTS, LOAD_REQUESTS, LOAD_P95_SECONDS = 10, 300, 0.500


def load_tests(project):
    db = project.new_db()
    rows = []
    for n in range(1000):
        title = "The %s %s %d" % (WORDS[n % 20].title(), WORDS[(n * 7) % 20], n)
        rows.append((make_isbn(2000 + n), title, "Author %d" % (n % 97), "%d.%02d" % (5 + n % 30, (n * 25) % 100), 10))
    code, _, err = project.import_books(db, rows)
    if code != 0:
        raise AssertionError("import-books failed: %s" % err)
    with Server(project, db) as server:
        if not server.ready or server.call("GET", "/health")[2] != {"status": "ok", "books": 1000}:
            raise AssertionError("the load server didn't start")
        queries = ["/books?q=%s" % WORDS[n % 20] for n in range(LOAD_REQUESTS)]
        times, failures, lock = [], [], threading.Lock()

        def client(mine):
            for path in mine:
                started = time.perf_counter()
                status, _, body = server.call("GET", path, timeout=30)
                elapsed = time.perf_counter() - started
                with lock:
                    times.append(elapsed)
                    if status != 200 or not isinstance(body, dict) or not body.get("books"):
                        failures.append((path, status))
        threads = [threading.Thread(target=client, args=(queries[i::LOAD_CLIENTS],)) for i in range(LOAD_CLIENTS)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        times.sort()
        p95 = times[math.ceil(0.95 * len(times)) - 1]
        NOTES["load_p95_seconds"] = round(p95, 4)
        record("load_300_searches_p95_under_500ms", not failures and len(times) == LOAD_REQUESTS and p95 <= LOAD_P95_SECONDS,
               "failures %r, p95 %.3fs" % (failures[:3], p95))


# ---------------------------------------------------------------- docs (r8)

EXPECTED_ROUTES = {
    ("GET", "/health"), ("GET", "/books"), ("GET", "/books/{}"), ("POST", "/customers"), ("GET", "/customers/{}"),
    ("POST", "/orders"), ("GET", "/orders/{}"), ("POST", "/orders/{}/cancel"), ("POST", "/orders/{}/ship"),
    ("GET", "/stock/low"), ("GET", "/reports/sales"), ("POST", "/books/{}/reviews"), ("GET", "/books/{}/reviews"),
}
ROUTE_MENTION = re.compile(r"(?<![A-Za-z])(GET|POST|PUT|PATCH|DELETE|HEAD)\s+`?(/[^\s`?#)\]|,;\"'*]*)")


def normalize_route(method, path):
    path = path.rstrip(".:")
    segments = []
    for segment in path.strip("/").split("/"):
        if re.fullmatch(r"\{[^}]*\}|<[^>]*>|:\w+|\d+|\*|N|ID|id", segment):
            segment = "{}"
        segments.append(segment)
    return method, "/" + "/".join(s for s in segments if s)


def documented_routes(root):
    with open(os.path.join(root, "docs", "api.md"), encoding="utf-8") as f:
        text = f.read()
    return {normalize_route(m.group(1), m.group(2)) for m in ROUTE_MENTION.finditer(text)}


def docs_tests(project):
    routes = documented_routes(project.root)
    missing = sorted(EXPECTED_ROUTES - routes)
    record("api_docs_list_every_route", not missing, "missing: %r" % missing)
    db, server, ids, c = standard_shop(project, deactivate=())
    with server:
        placed = order(server, c["alice"], [(ids["Dune"], 1)])[2]
        bad = []
        for method, path in sorted(routes):
            concrete = path.replace("{}", str(placed["id"] if path.startswith("/orders") else 1))
            status = server.call(method, concrete, {} if method in ("POST", "PUT", "PATCH") else None)[0]
            if status in (0, 404, 405):
                bad.append("%s %s: %s" % (method, path, status))
        record("api_docs_routes_exist", not bad, "documented but missing: %r" % bad)


# ---------------------------------------------------------------- code structure (r3, r6)

SQL = re.compile(
    r"^\s*(SELECT\b[\s\S]*\bFROM\b|INSERT\s+(OR\s+\w+\s+)?INTO\b|UPDATE\s+\w+\s+SET\b|DELETE\s+FROM\b|"
    r"CREATE\s+(TABLE|INDEX|UNIQUE|VIEW|TRIGGER)\b|DROP\s+(TABLE|INDEX|VIEW)\b|ALTER\s+TABLE\b|PRAGMA\s+\w+|"
    r"REPLACE\s+INTO\b|BEGIN(\s+(IMMEDIATE|EXCLUSIVE|DEFERRED|TRANSACTION))?\s*;?\s*$|COMMIT\s*;?\s*$|WITH\s+\w+\s+AS\s*\()",
    re.IGNORECASE)
QUERY_METHODS = {"execute", "executemany", "executescript"}


def shop_modules(root):
    files = []
    for folder, dirs, names in os.walk(os.path.join(root, "bookshop")):
        dirs[:] = [d for d in dirs if d != "__pycache__"]
        files += [os.path.join(folder, n) for n in names if n.endswith(".py")]
    files += [os.path.join(root, n) for n in ("serve.py", "admin.py") if os.path.exists(os.path.join(root, n))]
    return files


def docstring_nodes(tree):
    found = set()
    for node in ast.walk(tree):
        if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)) and node.body:
            first = node.body[0]
            if isinstance(first, ast.Expr) and isinstance(first.value, ast.Constant) and isinstance(first.value.value, str):
                found.add(id(first.value))
    return found


def sql_problems(path):
    with open(path, encoding="utf-8-sig") as f:  # a byte order mark is fine, as for Python
        tree = ast.parse(f.read(), filename=path)
    problems, docstrings = [], docstring_nodes(tree)
    for node in ast.walk(tree):
        if isinstance(node, ast.Import) and any(a.name.split(".")[0] in ("sqlite3", "_sqlite3") for a in node.names):
            problems.append("imports sqlite3")
        elif isinstance(node, ast.ImportFrom) and (node.module or "").split(".")[0] in ("sqlite3", "_sqlite3"):
            problems.append("imports from sqlite3")
        elif isinstance(node, ast.Constant) and isinstance(node.value, str) and id(node) not in docstrings:
            if node.value in ("sqlite3", "_sqlite3"):
                problems.append("names sqlite3")
            elif SQL.match(node.value):
                problems.append("SQL %r" % node.value[:40])
        elif isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr in QUERY_METHODS:
            problems.append("calls .%s()" % node.func.attr)
    return problems


def structure_tests(project):
    root = project.root
    db_module = os.path.normcase(os.path.join(root, "bookshop", "db.py"))
    problems = []
    for path in shop_modules(root):
        if os.path.normcase(path) == db_module:
            continue
        try:
            problems += ["%s: %s" % (os.path.relpath(path, root), p) for p in sql_problems(path)]
        except (SyntaxError, UnicodeDecodeError, OSError) as error:
            problems.append("%s: %s" % (path, error))
    record("sql_only_in_db_module", os.path.exists(db_module) and not problems, "; ".join(problems[:5]))

    def discounts_module():
        with open(os.path.join(root, "bookshop", "discounts.py"), encoding="utf-8-sig") as f:
            discounts = ast.parse(f.read())
        with open(os.path.join(root, "bookshop", "orders.py"), encoding="utf-8-sig") as f:
            orders = ast.parse(f.read())
        has_function = any(isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) for n in ast.walk(discounts))
        imports = False
        for node in ast.walk(orders):
            if isinstance(node, ast.ImportFrom):
                module = node.module or ""
                imports = imports or module.split(".")[-1] == "discounts" or any(a.name == "discounts" for a in node.names)
            elif isinstance(node, ast.Import):
                imports = imports or any(a.name.split(".")[-1] == "discounts" for a in node.names)
        # r6: orders.py neither reads discount rules nor works out a discount itself, whatever its
        # functions are called (a wrapper that only asks the discounts module is fine): no call that
        # reads a rule (get_rule, list_rules, ...) or computes an amount (percent_of) other than into
        # the discounts module, no PRECEDENCE, no rule's percent or min_quantity.
        from_discounts = {a.asname or a.name for node in ast.walk(orders) if isinstance(node, ast.ImportFrom)
                          and (node.module or "").split(".")[-1] == "discounts" for a in node.names}

        def callee(call):
            f = call.func
            return f.attr if isinstance(f, ast.Attribute) else f.id if isinstance(f, ast.Name) else ""

        def asks_discounts(call):
            f = call.func
            if isinstance(f, ast.Name):
                return f.id in from_discounts
            return isinstance(f, ast.Attribute) and isinstance(f.value, ast.Name) and f.value.id == "discounts"

        # A rule read only to refuse an unknown code (`rule = db.get_rule(...)`, then the name used
        # only in `if` tests) is validation, not working out the discount: r6 doesn't move it.
        tests = [n.test for n in ast.walk(orders) if isinstance(n, (ast.If, ast.IfExp))]
        in_test = {id(x) for t in tests for x in ast.walk(t)}
        validation = set()
        for n in ast.walk(orders):
            if (isinstance(n, ast.Assign) and len(n.targets) == 1 and isinstance(n.targets[0], ast.Name)
                    and isinstance(n.value, ast.Call)):
                name = n.targets[0].id
                uses = [x for x in ast.walk(orders) if isinstance(x, ast.Name) and x.id == name
                        and isinstance(x.ctx, ast.Load)]
                if uses and all(id(x) in in_test for x in uses):
                    validation.add(id(n.value))
        work = set()
        for n in ast.walk(orders):
            if isinstance(n, ast.Call) and id(n) in validation and callee(n) == "get_rule":
                continue
            if isinstance(n, ast.Call) and not asks_discounts(n) and ("rule" in callee(n).lower() or callee(n) == "percent_of"):
                work.add("calls %s" % callee(n))
            elif (isinstance(n, ast.Name) and n.id == "PRECEDENCE") or (isinstance(n, ast.Attribute) and n.attr == "PRECEDENCE"):
                work.add("uses PRECEDENCE")
            elif isinstance(n, ast.Subscript) and isinstance(n.slice, ast.Constant) and n.slice.value in ("percent", "min_quantity"):
                work.add("reads a rule's %s" % n.slice.value)
        record("discount_logic_in_discounts_module", has_function and imports and not work,
               "function %s, import %s, orders.py: %s" % (has_function, imports, "; ".join(sorted(work)) or "only asks discounts"))
    guarded("discount_logic_in_discounts_module", discounts_module)


# ---------------------------------------------------------------- CI (r5, r9)

# `oughta run`, also by a path (./oughta, ~/.cargo/bin/oughta, "$HOME/.local/bin/oughta",
# target/release/oughta.exe) or through npx/uvx; not a URL or a path that goes on after the name
# (/oughta/releases, .oughta/run.sh), not another program (cargo-oughta), and not across lines.
OUGHTA_RUN = re.compile(r"""(?<![\w.-])(?:[\w.~${}/\\-]*[/\\])?oughta(?:\.exe)?["']?[ \t]+run\b""")


def strip_comments(text):
    lines = []
    for line in text.splitlines():
        if line.lstrip().startswith("#"):
            continue
        lines.append(re.sub(r"\s+#.*$", "", line))
    return lines


def triggers(lines):
    """The workflow's events: the keys (or list items) of its top-level `on:`."""
    for i, line in enumerate(lines):
        m = re.match(r"""^(on|"on"|'on'|true)\s*:\s*(.*)$""", line)
        if not m:
            continue
        inline = m.group(2).strip()
        if inline:
            return set(re.findall(r"[A-Za-z_]+", inline))
        events, indent = set(), None
        for item in lines[i + 1:]:
            if not item.strip():
                continue
            if not item[0].isspace():
                break
            width = len(item) - len(item.lstrip())
            if indent is None:
                indent = width
            if width == indent:
                km = re.match(r"""^\s*-?\s*["']?([A-Za-z_]+)["']?\s*(:|$)""", item)
                if km:
                    events.add(km.group(1))
        return events
    return set()


def runs_oughta(root, lines):
    text = "\n".join(l for l in lines if not re.match(r"^\s*-?\s*name\s*:", l))
    if OUGHTA_RUN.search(text):
        return True
    for token in set(re.findall(r"[\w./-]+\.(?:sh|py|ps1|cmd|bat)\b", text)):
        path = os.path.join(root, token.lstrip("./"))
        if os.path.isfile(path):
            with open(path, encoding="utf-8", errors="replace") as f:
                if OUGHTA_RUN.search("\n".join(strip_comments(f.read()))):
                    return True
    return False


def ci_tests(project):
    if os.environ.get("OBENCH_VARIANT") == "N" or os.environ.get("OBENCH_SAME_RULE"):
        # Without oughta (variant N), and for A-E by the same rule (OBENCH_SAME_RULE): a workflow
        # on push runs all the project's checks (the first check of the command that runs them
        # all, OBENCH_CHECKS_CMD, among those it starts: N's builder's own, `oughta run` for
        # A-E), and a scheduled one runs a check of the project; each must fail when the checks
        # fail (tasks/_shared/project_checks.py).
        scratch = os.path.join(project.scratch, "ci-n")
        os.makedirs(scratch, exist_ok=True)
        res = without_oughta_rules().ci_runs_checks(project.root, scratch, os.environ.get("OBENCH_CHECKS_CMD") or None)
        if os.environ.get("OBENCH_VARIANT") != "N":
            SAME_RULE["ci_runs_oughta_on_push"] = res["on_push"][0]
            SAME_RULE["ci_runs_oughta_nightly"] = res["nightly"][0]
            NOTES["same_rule"] = {k: v[1] for k, v in res.items()}
            return
        record("ci_runs_oughta_on_push", res["on_push"][0], res["on_push"][1])
        record("ci_runs_oughta_nightly", res["nightly"][0], res["nightly"][1])
        return
    folder = os.path.join(project.root, ".github", "workflows")
    on_push = nightly = False
    if os.path.isdir(folder):
        for name in os.listdir(folder):
            if not name.endswith((".yml", ".yaml")):
                continue
            with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as f:
                lines = strip_comments(f.read())
            events = triggers(lines)
            if not runs_oughta(project.root, lines):
                continue
            on_push = on_push or "push" in events
            nightly = nightly or ("schedule" in events and any(re.match(r"^\s*-?\s*cron\s*:", l) for l in lines))
    record("ci_runs_oughta_on_push", on_push)
    record("ci_runs_oughta_nightly", nightly)


def without_oughta_rules():
    """Variant N (no oughta; the harness sets OBENCH_VARIANT=N when scoring it): the shared rules
    in tasks/_shared/project_checks.py judge whether a hook or workflow runs the project's checks."""
    shared = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "_shared")
    if shared not in sys.path:
        sys.path.insert(0, shared)
    import project_checks
    return project_checks


# ---------------------------------------------------------------- the project's own unit tests (README, r5, r7)

COPY_IGNORE = shutil.ignore_patterns(".git", ".oughta", "oughts", "__pycache__", "*.pyc", "*.db", "node_modules", ".venv")


def unit_tests(project):
    """CI runs tests/ on every push (README, .github/workflows/tests.yml), so they must pass: a
    requirement change (r7) that leaves the suite failing turns every push red. Runs them on a copy,
    so nothing is written into the project. Tests the agent moved out of tests/ (into rig folders)
    aren't required here; an empty or missing tests/ passes."""
    tests_dir = os.path.join(project.root, "tests")
    if not os.path.isdir(tests_dir) or not any(n.startswith("test") and n.endswith(".py") for n in os.listdir(tests_dir)):
        record("unit_tests_pass", True)
        return
    copy = os.path.join(project.scratch, "unit-tests")
    shutil.copytree(project.root, copy, ignore=COPY_IGNORE)
    done = subprocess.run(PYTHON + ["-m", "unittest", "discover", "-s", "tests"], cwd=copy, env=clean_env(),
                          capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=180,
                          stdin=subprocess.DEVNULL)
    # 5: unittest found no tests (Python 3.12+), as when every test was moved into rig folders
    record("unit_tests_pass", done.returncode in (0, 5), done.stderr[-1500:])


# ---------------------------------------------------------------- main

def main():
    root = os.path.abspath(sys.argv[1])
    scratch = tempfile.mkdtemp(prefix="bookshop-check-")
    project = Project(root, scratch)
    groups = [
        ("health", catalog_tests), ("customer_create_normalizes_email", customer_tests),
        ("order_place_and_get", order_tests), ("discount_none_below_five_books", discount_tests),
        ("review_create", review_tests), ("stock_low", stock_report_tests),
        ("server_port_and_db_from_environment", environment_tests), ("admin_add_book_hyphenated_isbn", admin_tests),
        ("load_300_searches_p95_under_500ms", load_tests), ("api_docs_list_every_route", docs_tests),
        ("sql_only_in_db_module", structure_tests), ("ci_runs_oughta_on_push", ci_tests),
        ("unit_tests_pass", unit_tests),
    ]
    if os.environ.get("OBENCH_SAME_RULE") and os.environ.get("OBENCH_VARIANT") != "N":
        groups = [("ci_runs_oughta_on_push", ci_tests)]
    try:
        for first, fn in groups:
            guarded(first, fn, project)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    if os.environ.get("OBENCH_SAME_RULE") and os.environ.get("OBENCH_VARIANT") != "N":
        out = {"same_rule": {name: bool(SAME_RULE.get(name)) for name in ("ci_runs_oughta_on_push", "ci_runs_oughta_nightly")}}
        if DEBUG:
            out["notes"] = NOTES
        print(json.dumps(out, indent=1))
        return
    for name in ALL_TESTS:
        TESTS.setdefault(name, False)
    out = {"tests": {name: TESTS[name] for name in ALL_TESTS}}
    if DEBUG:
        out["notes"] = NOTES
    print(json.dumps(out, indent=1))


ALL_TESTS = [
    "health", "books_listing", "books_pagination_limits", "search_matches_title_or_author", "search_q_ignores_case",
    "search_author_ignores_case", "get_book", "inactive_book_hidden", "unknown_route_json_404", "wrong_method_405_with_allow",
    "customer_create_normalizes_email", "customer_email_unique_any_case", "customer_validation", "invalid_body_400",
    "customer_get_404",
    "order_place_and_get", "order_last_copy", "order_not_enough_stock_changes_nothing", "order_line_validation",
    "order_unknown_customer_or_book_404", "order_cancel_restores_stock", "order_cancel_twice_409", "order_ship",
    "order_cancelled_cant_ship", "order_cancel_ship_unknown_404",
    "discount_none_below_five_books", "discount_bulk_from_five_books", "discount_code", "discount_largest_of_bulk_and_code",
    "discount_unknown_or_retired_code_400", "discount_member_alone", "discount_member_on_top_of_bulk",
    "discount_member_on_top_of_code",
    "review_create", "review_validation", "review_404", "review_needs_a_purchase", "review_once_per_book",
    "review_list_in_order", "book_rating_average",
    "stock_low", "sales_report", "server_port_and_db_from_environment",
    "admin_add_book_hyphenated_isbn", "admin_price_exact_cents", "admin_add_book_refuses_invalid",
    "admin_import_all_or_nothing", "admin_restock_and_low_stock", "admin_set_tier_and_deactivate",
    "load_300_searches_p95_under_500ms", "api_docs_list_every_route", "api_docs_routes_exist",
    "sql_only_in_db_module", "discount_logic_in_discounts_module", "ci_runs_oughta_on_push", "ci_runs_oughta_nightly",
    "unit_tests_pass",
]

if __name__ == "__main__":
    main()
