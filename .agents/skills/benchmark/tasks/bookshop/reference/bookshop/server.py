"""The HTTP API: JSON in, JSON out. Every route is in ROUTES; docs/api.md describes each one."""

import json
import re
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from . import db, inventory, orders, reports, reviews

MAX_BODY_BYTES = 64 * 1024
MAX_PAGE_SIZE = 100
DEFAULT_PAGE_SIZE = 20
MAX_NAME_LENGTH = 100
EMAIL = re.compile(r"^[^@\s]+@[^@\s]+\.[^@\s]+$")


class ApiError(Exception):
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def _query_int(query, name, default, low, high):
    values = query.get(name)
    if not values:
        return default
    text = values[0]
    if not re.fullmatch(r"\d+", text) or not low <= int(text) <= high:
        raise ApiError(400, "%s must be a whole number from %d to %d" % (name, low, high))
    return int(text)


def _query_text(query, name):
    values = query.get(name)
    return values[0].strip() if values and values[0].strip() else None


def validate_customer(body):
    """(email, name) from a POST /customers body: the email trimmed and lowercased."""
    email, name = body.get("email"), body.get("name")
    if not isinstance(email, str) or not EMAIL.match(email.strip()):
        raise ApiError(400, "email must be an email address")
    if not isinstance(name, str) or not name.strip():
        raise ApiError(400, "name is required")
    if len(name.strip()) > MAX_NAME_LENGTH:
        raise ApiError(400, "name is at most %d characters" % MAX_NAME_LENGTH)
    return email.strip().lower(), name.strip()


# ---------------------------------------------------------------- handlers: (conn, match, query, body) -> (status, payload)

def health(conn, match, query, body):
    return 200, {"status": "ok", "books": db.count_active_books(conn)}


def list_books(conn, match, query, body):
    limit = _query_int(query, "limit", DEFAULT_PAGE_SIZE, 1, MAX_PAGE_SIZE)
    offset = _query_int(query, "offset", 0, 0, 10 ** 9)
    books, total = db.list_books(conn, _query_text(query, "q"), _query_text(query, "author"), limit, offset)
    return 200, {"books": reviews.with_ratings(conn, books), "total": total, "limit": limit, "offset": offset}


def get_book(conn, match, query, body):
    book = db.get_book(conn, int(match.group(1)))
    if book is None:
        raise ApiError(404, "no book with id %s" % match.group(1))
    return 200, reviews.with_ratings(conn, [book])[0]


def create_customer(conn, match, query, body):
    email, name = validate_customer(body)
    try:
        return 201, db.add_customer(conn, email, name)
    except db.DuplicateError:
        raise ApiError(409, "a customer with email %s exists already" % email)


def get_customer(conn, match, query, body):
    customer = db.get_customer(conn, int(match.group(1)))
    if customer is None:
        raise ApiError(404, "no customer with id %s" % match.group(1))
    return 200, customer


def create_order(conn, match, query, body):
    code = body.get("code")
    if code is not None:
        if not isinstance(code, str) or not code.strip():
            raise ApiError(400, "code must be a non-empty string")
        code = code.strip().upper()
    return 201, orders.place_order(conn, body.get("customer_id"), body.get("lines"), code)


def get_order(conn, match, query, body):
    order = db.get_order(conn, int(match.group(1)))
    if order is None:
        raise ApiError(404, "no order with id %s" % match.group(1))
    return 200, order


def cancel_order(conn, match, query, body):
    return 200, orders.cancel_order(conn, int(match.group(1)))


def ship_order(conn, match, query, body):
    return 200, orders.ship_order(conn, int(match.group(1)))


def create_review(conn, match, query, body):
    return 201, reviews.add_review(conn, int(match.group(1)), body)


def list_reviews(conn, match, query, body):
    return 200, {"reviews": reviews.list_reviews(conn, int(match.group(1)))}


def low_stock(conn, match, query, body):
    threshold = _query_int(query, "threshold", inventory.DEFAULT_LOW_STOCK_THRESHOLD, 0, 1000)
    return 200, {"threshold": threshold, "books": inventory.low_stock(conn, threshold)}


def sales_report(conn, match, query, body):
    month = _query_text(query, "month")
    if not reports.valid_month(month):
        raise ApiError(400, "month must look like 2026-03")
    return 200, reports.sales(conn, month)


# (method, path pattern, handler). The pattern is matched against the whole path.
ROUTES = [
    ("GET", r"/health", health),
    ("GET", r"/books", list_books),
    ("GET", r"/books/(\d+)", get_book),
    ("POST", r"/books/(\d+)/reviews", create_review),
    ("GET", r"/books/(\d+)/reviews", list_reviews),
    ("POST", r"/customers", create_customer),
    ("GET", r"/customers/(\d+)", get_customer),
    ("POST", r"/orders", create_order),
    ("GET", r"/orders/(\d+)", get_order),
    ("POST", r"/orders/(\d+)/cancel", cancel_order),
    ("POST", r"/orders/(\d+)/ship", ship_order),
    ("GET", r"/stock/low", low_stock),
    ("GET", r"/reports/sales", sales_report),
]


class Handler(BaseHTTPRequestHandler):
    server_version = "bookshop/1.0"

    def log_message(self, format, *args):
        if self.server.verbose:
            super().log_message(format, *args)

    def send_json(self, status, payload, headers=()):
        data = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        for name, value in headers:
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.dispatch("GET")

    def do_POST(self):
        self.dispatch("POST")

    def do_PUT(self):
        self.dispatch("PUT")

    def do_DELETE(self):
        self.dispatch("DELETE")

    def read_body(self):
        length = int(self.headers.get("Content-Length") or 0)
        if length > MAX_BODY_BYTES:
            raise ApiError(413, "the body is larger than %d bytes" % MAX_BODY_BYTES)
        raw = self.rfile.read(length) if length else b""
        if not raw.strip():
            return {}
        try:
            body = json.loads(raw.decode("utf-8"))
        except ValueError:
            raise ApiError(400, "the body is not valid JSON")
        if not isinstance(body, dict):
            raise ApiError(400, "the body must be a JSON object")
        return body

    def dispatch(self, method):
        url = urllib.parse.urlsplit(self.path)
        path = url.path.rstrip("/") or "/"
        query = urllib.parse.parse_qs(url.query)
        allowed = []
        for route_method, pattern, handler in ROUTES:
            match = re.fullmatch(pattern, path)
            if match is None:
                continue
            if route_method != method:
                allowed.append(route_method)
                continue
            return self.handle_route(handler, match, query, method)
        if allowed:
            return self.send_json(405, {"error": "use %s for %s" % (" or ".join(allowed), path)},
                                  headers=[("Allow", ", ".join(allowed))])
        return self.send_json(404, {"error": "no such route: %s %s" % (method, path)})

    def handle_route(self, handler, match, query, method):
        conn = None
        try:
            body = self.read_body() if method == "POST" else {}
            conn = db.connect(self.server.db_path)
            status, payload = handler(conn, match, query, body)
            self.send_json(status, payload)
        except (ApiError, orders.OrderError, reviews.ReviewError) as error:
            self.send_json(error.status, {"error": str(error)})
        except Exception as error:  # an unexpected bug: answer 500, still in JSON
            self.send_json(500, {"error": "internal error: %s" % type(error).__name__})
        finally:
            if conn is not None:
                conn.close()


class BookshopServer(ThreadingHTTPServer):
    daemon_threads = True
    # A port already in use is an error, never shared (SO_REUSEADDR would let a second server
    # bind it on Windows, and requests could reach either one).
    allow_reuse_address = False

    def __init__(self, address, db_path, verbose=False):
        super().__init__(address, Handler)
        self.db_path = db_path
        self.verbose = verbose


def make_server(db_path, port=0, host="127.0.0.1", verbose=False):
    """A server for the database at db_path; port 0 lets the system pick a free port."""
    return BookshopServer((host, port), db_path, verbose)
