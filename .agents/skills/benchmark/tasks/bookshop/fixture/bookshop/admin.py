"""The admin command line: python admin.py [--db PATH] COMMAND ...

Exit codes: 0 done, 1 something named doesn't exist or exists already, 2 invalid input or usage.
"""

import argparse
import csv
import os
import sys

from . import db, inventory, isbn, money

IMPORT_COLUMNS = ["isbn", "title", "author", "price", "stock"]


class InputError(Exception):
    pass


def book_from_fields(isbn_text, title, author, price, stock):
    """A book dict from text fields, or InputError saying what's wrong."""
    try:
        number = isbn.normalize(isbn_text)
    except ValueError as error:
        raise InputError(str(error))
    if not title.strip() or not author.strip():
        raise InputError("title and author are required")
    try:
        price_cents = money.parse_price(price)
    except ValueError as error:
        raise InputError(str(error))
    if not stock.strip().isdigit():
        raise InputError("stock must be a whole number, 0 or more")
    return {"isbn": number, "title": title.strip(), "author": author.strip(),
            "price_cents": price_cents, "stock": int(stock)}


def cmd_add_book(conn, args):
    try:
        book = book_from_fields(args.isbn, args.title, args.author, args.price, str(args.stock))
        print(db.add_book(conn, book))
    except InputError as error:
        print("error: %s" % error, file=sys.stderr)
        return 2
    except db.DuplicateError as error:
        print("error: %s" % error, file=sys.stderr)
        return 1
    return 0


def cmd_import_books(conn, args):
    try:
        with open(args.file, newline="", encoding="utf-8-sig") as f:
            rows = list(csv.reader(f))
    except OSError as error:
        print("error: can't read %s: %s" % (args.file, error.strerror), file=sys.stderr)
        return 2
    if not rows or [c.strip().lower() for c in rows[0]] != IMPORT_COLUMNS:
        print("error: the first line must be the header %s" % ",".join(IMPORT_COLUMNS), file=sys.stderr)
        return 2
    current = {"line": 1}

    def books():
        for number, row in enumerate(rows[1:], start=2):
            current["line"] = number
            if not any(field.strip() for field in row):
                continue
            if len(row) != len(IMPORT_COLUMNS):
                raise InputError("expected %d fields, found %d" % (len(IMPORT_COLUMNS), len(row)))
            yield book_from_fields(*row)

    try:
        count = db.add_books(conn, books())
    except (InputError, db.DuplicateError) as error:
        print("error: line %d: %s; nothing was imported" % (current["line"], error), file=sys.stderr)
        return 2
    print("imported %d books" % count)
    return 0


def cmd_restock(conn, args):
    try:
        print(inventory.restock(conn, args.book_id, args.count))
    except inventory.UnknownBook as error:
        print("error: %s" % error, file=sys.stderr)
        return 1
    except ValueError as error:
        print("error: %s" % error, file=sys.stderr)
        return 2
    return 0


def cmd_deactivate(conn, args):
    if not db.deactivate_book(conn, args.book_id):
        print("error: no book with id %d" % args.book_id, file=sys.stderr)
        return 1
    return 0


def cmd_set_tier(conn, args):
    email = args.email.strip().lower()
    with conn:
        cur = conn.execute("UPDATE customers SET tier = ? WHERE email = ?", (args.tier, email))
    if cur.rowcount != 1:
        print("error: no customer with email %s" % email, file=sys.stderr)
        return 1
    return 0


def cmd_low_stock(conn, args):
    if args.threshold < 0:
        print("error: the threshold can't be negative", file=sys.stderr)
        return 2
    for book in inventory.low_stock(conn, args.threshold):
        print("%d\t%d\t%s" % (book["id"], book["in_stock"], book["title"]))
    return 0


def parser():
    p = argparse.ArgumentParser(prog="admin.py", description="Manage the bookshop's catalog, stock and customers.")
    p.add_argument("--db", default=os.environ.get("BOOKSHOP_DB") or "bookshop.db",
                   help="the database file (default: $BOOKSHOP_DB, else bookshop.db)")
    sub = p.add_subparsers(dest="command", required=True)

    s = sub.add_parser("add-book", help="add a book; prints its id")
    s.add_argument("--isbn", required=True)
    s.add_argument("--title", required=True)
    s.add_argument("--author", required=True)
    s.add_argument("--price", required=True, help="like 12.50")
    s.add_argument("--stock", type=int, default=0)
    s.set_defaults(run=cmd_add_book)

    s = sub.add_parser("import-books", help="add every book in a CSV file, or none")
    s.add_argument("file")
    s.set_defaults(run=cmd_import_books)

    s = sub.add_parser("restock", help="add copies to a book's stock; prints the new quantity")
    s.add_argument("book_id", type=int)
    s.add_argument("count", type=int)
    s.set_defaults(run=cmd_restock)

    s = sub.add_parser("deactivate", help="stop listing and selling a book")
    s.add_argument("book_id", type=int)
    s.set_defaults(run=cmd_deactivate)

    s = sub.add_parser("set-tier", help="make a customer a member, or a regular customer again")
    s.add_argument("email")
    s.add_argument("tier", choices=["regular", "member"])
    s.set_defaults(run=cmd_set_tier)

    s = sub.add_parser("low-stock", help="books with few copies left: id, copies, title")
    s.add_argument("--threshold", type=int, default=inventory.DEFAULT_LOW_STOCK_THRESHOLD)
    s.set_defaults(run=cmd_low_stock)
    return p


def main(argv=None):
    args = parser().parse_args(argv)
    conn = db.connect(args.db)
    try:
        return args.run(conn, args)
    finally:
        conn.close()
