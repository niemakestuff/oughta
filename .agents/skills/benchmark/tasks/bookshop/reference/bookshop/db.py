"""The shop's database: sqlite3, one file.

All SQL in the shop lives in this module, and no other module imports sqlite3: the rest of the
shop calls the functions here. `connect` opens the database and creates the tables (and the
standard discount rules) the first time.
"""

import sqlite3

SCHEMA = """
CREATE TABLE IF NOT EXISTS books (
    id INTEGER PRIMARY KEY,
    isbn TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    author TEXT NOT NULL,
    price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
    active INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE IF NOT EXISTS stock (
    book_id INTEGER PRIMARY KEY REFERENCES books(id),
    quantity INTEGER NOT NULL CHECK (quantity >= 0)
);
CREATE TABLE IF NOT EXISTS customers (
    id INTEGER PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'regular' CHECK (tier IN ('regular', 'member'))
);
CREATE TABLE IF NOT EXISTS orders (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    status TEXT NOT NULL CHECK (status IN ('placed', 'cancelled', 'shipped')),
    subtotal_cents INTEGER NOT NULL,
    discount_cents INTEGER NOT NULL,
    discount TEXT,
    total_cents INTEGER NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS order_lines (
    order_id INTEGER NOT NULL REFERENCES orders(id),
    book_id INTEGER NOT NULL REFERENCES books(id),
    quantity INTEGER NOT NULL,
    unit_price_cents INTEGER NOT NULL,
    PRIMARY KEY (order_id, book_id)
);
CREATE TABLE IF NOT EXISTS discount_rules (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL CHECK (kind IN ('bulk', 'member', 'code')),
    percent INTEGER NOT NULL CHECK (percent BETWEEN 0 AND 100),
    min_quantity INTEGER NOT NULL DEFAULT 0,
    active INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE IF NOT EXISTS reviews (
    id INTEGER PRIMARY KEY,
    book_id INTEGER NOT NULL REFERENCES books(id),
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    rating INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 5),
    text TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (book_id, customer_id)
);
CREATE INDEX IF NOT EXISTS orders_by_customer ON orders(customer_id);
CREATE INDEX IF NOT EXISTS orders_by_created ON orders(created_at);
"""

# Stored as the database's user_version once the tables exist, so opening it again costs nothing.
SCHEMA_VERSION = 2

# The standard rules, created with the database (docs/api.md, "Discounts").
STANDARD_RULES = [
    ("bulk", "bulk", 10, 5, 1),
    ("member", "member", 5, 0, 1),
    ("WINTER15", "code", 15, 0, 1),
    ("WELCOME5", "code", 5, 0, 1),
    ("SPRING20", "code", 20, 0, 0),
]


class DuplicateError(Exception):
    """A row with the same unique key (an ISBN, an email address) exists already."""


class UnknownBook(Exception):
    pass


class OutOfStock(Exception):
    def __init__(self, book_id):
        super().__init__("not enough stock for book %d" % book_id)
        self.book_id = book_id


def connect(path):
    """Opens the database at `path`, creating it and its tables if needed. Rows read like dicts."""
    conn = sqlite3.connect(path, timeout=10, check_same_thread=False)
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA foreign_keys = ON")
    if conn.execute("PRAGMA user_version").fetchone()[0] < SCHEMA_VERSION:
        conn.executescript(SCHEMA)
        with conn:
            conn.executemany(
                "INSERT OR IGNORE INTO discount_rules (name, kind, percent, min_quantity, active) VALUES (?, ?, ?, ?, ?)",
                STANDARD_RULES,
            )
            conn.execute("PRAGMA user_version = %d" % SCHEMA_VERSION)
    return conn


# ---------------------------------------------------------------- books

BOOK_COLUMNS = "b.id, b.isbn, b.title, b.author, b.price_cents, COALESCE(s.quantity, 0) AS in_stock"


def book_dict(row):
    return {
        "id": row["id"],
        "isbn": row["isbn"],
        "title": row["title"],
        "author": row["author"],
        "price_cents": row["price_cents"],
        "in_stock": row["in_stock"],
    }


def list_books(conn, q=None, author=None, limit=20, offset=0):
    """(books, total): active books whose title or author contains `q` and whose author contains
    `author`, ignoring case (any letter: 'émile' finds 'Émile'), sorted by title, then id; `total`
    counts every match, `books` is one page of them.

    SQLite only folds ASCII letters, so the matching is done here, on the titles and authors."""
    rows = conn.execute("SELECT id, title, author FROM books WHERE active = 1").fetchall()
    q, author = (q or "").casefold(), (author or "").casefold()
    matches = []
    for row in rows:
        title, by = row["title"].casefold(), row["author"].casefold()
        if (not q or q in title or q in by) and (not author or author in by):
            matches.append((row["title"], row["id"]))
    matches.sort()
    page = [book_id for _, book_id in matches[offset:offset + limit]]
    books = []
    if page:
        found = conn.execute(
            "SELECT " + BOOK_COLUMNS + " FROM books b LEFT JOIN stock s ON s.book_id = b.id WHERE b.id IN (%s)"
            % ",".join("?" * len(page)),
            page,
        ).fetchall()
        by_id = {row["id"]: book_dict(row) for row in found}
        books = [by_id[book_id] for book_id in page]
    return books, len(matches)


def get_book(conn, book_id):
    """The active book with this id, or None."""
    row = conn.execute(
        "SELECT " + BOOK_COLUMNS + " FROM books b LEFT JOIN stock s ON s.book_id = b.id WHERE b.id = ? AND b.active = 1",
        (book_id,),
    ).fetchone()
    return book_dict(row) if row else None


def insert_book(conn, book):
    """Inserts one book and its stock; the caller commits. Raises DuplicateError for a known ISBN."""
    try:
        cur = conn.execute(
            "INSERT INTO books (isbn, title, author, price_cents) VALUES (?, ?, ?, ?)",
            (book["isbn"], book["title"], book["author"], book["price_cents"]),
        )
    except sqlite3.IntegrityError:
        raise DuplicateError("a book with ISBN %s exists already" % book["isbn"])
    conn.execute("INSERT INTO stock (book_id, quantity) VALUES (?, ?)", (cur.lastrowid, book.get("stock", 0)))
    return cur.lastrowid


def add_book(conn, book):
    with conn:
        return insert_book(conn, book)


def add_books(conn, books):
    """Adds every book in `books` (any iterable), or none of them: if adding one fails, or the
    iterable raises, nothing is added. Returns how many were added."""
    count = 0
    with conn:
        for book in books:
            insert_book(conn, book)
            count += 1
    return count


def count_active_books(conn):
    return conn.execute("SELECT COUNT(*) FROM books WHERE active = 1").fetchone()[0]


def deactivate_book(conn, book_id):
    """True if the book existed and is now inactive (no longer listed or sold)."""
    with conn:
        cur = conn.execute("UPDATE books SET active = 0 WHERE id = ?", (book_id,))
    return cur.rowcount == 1


# ---------------------------------------------------------------- stock

def restock(conn, book_id, count):
    """Adds `count` copies to an active book's stock; returns the new quantity. Raises UnknownBook."""
    with conn:
        row = conn.execute("SELECT id FROM books WHERE id = ? AND active = 1", (book_id,)).fetchone()
        if row is None:
            raise UnknownBook("no book with id %d" % book_id)
        conn.execute(
            "INSERT INTO stock (book_id, quantity) VALUES (?, ?)"
            " ON CONFLICT(book_id) DO UPDATE SET quantity = quantity + excluded.quantity",
            (book_id, count),
        )
    return conn.execute("SELECT quantity FROM stock WHERE book_id = ?", (book_id,)).fetchone()[0]


def low_stock(conn, threshold):
    """Active books with at most `threshold` copies left, fewest first, then by title."""
    rows = conn.execute(
        "SELECT b.id, b.title, COALESCE(s.quantity, 0) AS in_stock FROM books b"
        " LEFT JOIN stock s ON s.book_id = b.id"
        " WHERE b.active = 1 AND COALESCE(s.quantity, 0) <= ?"
        " ORDER BY in_stock, b.title, b.id",
        (threshold,),
    ).fetchall()
    return [{"id": r["id"], "title": r["title"], "in_stock": r["in_stock"]} for r in rows]


# ---------------------------------------------------------------- customers

def customer_dict(row):
    return {"id": row["id"], "email": row["email"], "name": row["name"], "tier": row["tier"]}


def add_customer(conn, email, name):
    """The new customer. Raises DuplicateError if the email address is taken."""
    try:
        with conn:
            cur = conn.execute("INSERT INTO customers (email, name) VALUES (?, ?)", (email, name))
    except sqlite3.IntegrityError:
        raise DuplicateError("a customer with email %s exists already" % email)
    return get_customer(conn, cur.lastrowid)


def get_customer(conn, customer_id):
    row = conn.execute("SELECT * FROM customers WHERE id = ?", (customer_id,)).fetchone()
    return customer_dict(row) if row else None


def set_customer_tier(conn, email, tier):
    """True if a customer has this (lowercase) email address and now has this tier."""
    with conn:
        cur = conn.execute("UPDATE customers SET tier = ? WHERE email = ?", (tier, email))
    return cur.rowcount == 1


# ---------------------------------------------------------------- discount rules

def get_rule(conn, name):
    """The active discount rule with this name ('bulk', 'member' or a code), or None."""
    row = conn.execute("SELECT * FROM discount_rules WHERE name = ? AND active = 1", (name,)).fetchone()
    return dict(row) if row else None


# ---------------------------------------------------------------- orders

def create_order(conn, customer_id, lines, priced, created_at):
    """Stores a priced order and takes its books out of stock, in one transaction.

    `lines`: [{"book_id", "quantity", "unit_price_cents"}]; `priced`: subtotal_cents, discount_cents,
    discount, total_cents. Raises OutOfStock, changing nothing, if any book has too few copies.
    """
    with conn:
        for line in lines:
            cur = conn.execute(
                "UPDATE stock SET quantity = quantity - ? WHERE book_id = ? AND quantity >= ?",
                (line["quantity"], line["book_id"], line["quantity"]),
            )
            if cur.rowcount != 1:
                raise OutOfStock(line["book_id"])
        cur = conn.execute(
            "INSERT INTO orders (customer_id, status, subtotal_cents, discount_cents, discount, total_cents, created_at)"
            " VALUES (?, 'placed', ?, ?, ?, ?, ?)",
            (customer_id, priced["subtotal_cents"], priced["discount_cents"], priced["discount"],
             priced["total_cents"], created_at),
        )
        order_id = cur.lastrowid
        conn.executemany(
            "INSERT INTO order_lines (order_id, book_id, quantity, unit_price_cents) VALUES (?, ?, ?, ?)",
            [(order_id, line["book_id"], line["quantity"], line["unit_price_cents"]) for line in lines],
        )
    return order_id


def get_order(conn, order_id):
    row = conn.execute("SELECT * FROM orders WHERE id = ?", (order_id,)).fetchone()
    if row is None:
        return None
    lines = conn.execute(
        "SELECT book_id, quantity, unit_price_cents FROM order_lines WHERE order_id = ? ORDER BY book_id",
        (order_id,),
    ).fetchall()
    return {
        "id": row["id"],
        "customer_id": row["customer_id"],
        "status": row["status"],
        "lines": [
            {"book_id": l["book_id"], "quantity": l["quantity"], "unit_price_cents": l["unit_price_cents"],
             "line_cents": l["quantity"] * l["unit_price_cents"]}
            for l in lines
        ],
        "subtotal_cents": row["subtotal_cents"],
        "discount_cents": row["discount_cents"],
        "discount": row["discount"],
        "total_cents": row["total_cents"],
        "created_at": row["created_at"],
    }


def set_order_status(conn, order_id, status, restock=False):
    """Sets the order's status; with restock, puts its books back in stock, in the same transaction."""
    with conn:
        conn.execute("UPDATE orders SET status = ? WHERE id = ?", (status, order_id))
        if restock:
            conn.execute(
                "UPDATE stock SET quantity = quantity + (SELECT quantity FROM order_lines"
                " WHERE order_lines.order_id = ? AND order_lines.book_id = stock.book_id)"
                " WHERE book_id IN (SELECT book_id FROM order_lines WHERE order_id = ?)",
                (order_id, order_id),
            )


# ---------------------------------------------------------------- reports

def sales(conn, month):
    """Sales in `month` ('YYYY-MM'): (orders, revenue in cents, [{book_id, title, copies}])."""
    prefix = month + "-"
    totals = conn.execute(
        "SELECT COUNT(*) AS orders, COALESCE(SUM(total_cents), 0) AS revenue FROM orders"
        " WHERE status != 'cancelled' AND substr(created_at, 1, 8) = ?",
        (prefix,),
    ).fetchone()
    rows = conn.execute(
        "SELECT l.book_id, b.title, SUM(l.quantity) AS copies FROM order_lines l"
        " JOIN orders o ON o.id = l.order_id JOIN books b ON b.id = l.book_id"
        " WHERE o.status != 'cancelled' AND substr(o.created_at, 1, 8) = ?"
        " GROUP BY l.book_id ORDER BY copies DESC, b.title, l.book_id",
        (prefix,),
    ).fetchall()
    books = [{"book_id": r["book_id"], "title": r["title"], "copies": r["copies"]} for r in rows]
    return totals["orders"], totals["revenue"], books


# ---------------------------------------------------------------- reviews

class AlreadyReviewed(Exception):
    pass


def has_bought(conn, customer_id, book_id):
    """True if the customer has an order of this book that wasn't cancelled."""
    row = conn.execute(
        "SELECT 1 FROM orders o JOIN order_lines l ON l.order_id = o.id"
        " WHERE o.customer_id = ? AND l.book_id = ? AND o.status != 'cancelled' LIMIT 1",
        (customer_id, book_id),
    ).fetchone()
    return row is not None


def review_dict(row):
    return {"id": row["id"], "book_id": row["book_id"], "customer_id": row["customer_id"],
            "rating": row["rating"], "text": row["text"], "created_at": row["created_at"]}


def add_review(conn, book_id, customer_id, rating, text, created_at):
    """The new review. Raises AlreadyReviewed if this customer reviewed this book already."""
    try:
        with conn:
            cur = conn.execute(
                "INSERT INTO reviews (book_id, customer_id, rating, text, created_at) VALUES (?, ?, ?, ?, ?)",
                (book_id, customer_id, rating, text, created_at),
            )
    except sqlite3.IntegrityError:
        raise AlreadyReviewed("customer %d has reviewed book %d already" % (customer_id, book_id))
    return review_dict(conn.execute("SELECT * FROM reviews WHERE id = ?", (cur.lastrowid,)).fetchone())


def list_reviews(conn, book_id):
    """The book's reviews, in the order they were written."""
    rows = conn.execute("SELECT * FROM reviews WHERE book_id = ? ORDER BY id", (book_id,)).fetchall()
    return [review_dict(row) for row in rows]


def rating_totals(conn, book_ids):
    """{book_id: (sum of ratings, number of ratings)} for those of `book_ids` that have reviews."""
    ids = [int(book_id) for book_id in book_ids]
    if not ids:
        return {}
    rows = conn.execute(
        "SELECT book_id, SUM(rating) AS total, COUNT(*) AS count FROM reviews WHERE book_id IN (%s) GROUP BY book_id"
        % ",".join("?" * len(ids)),
        ids,
    ).fetchall()
    return {row["book_id"]: (row["total"], row["count"]) for row in rows}
