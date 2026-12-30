# Bookshop

The back office and API of a small online bookshop: a JSON HTTP API for the catalog, customers,
orders, stock and sales reports, and an admin command line for the catalog and stock. Python 3.10+
standard library only; the data is one sqlite3 file.

## Running the API

```text
python serve.py --db bookshop.db
```

- The port comes from `--port`, else `$BOOKSHOP_PORT`, else 0, which lets the system pick a free
  port.
- The database comes from `--db`, else `$BOOKSHOP_DB`, else `bookshop.db` in the current folder. It's
  created, with its tables and the standard discount rules, the first time it's used.
- Once it accepts requests the server prints `listening on http://127.0.0.1:PORT`.
- `--verbose` logs every request to stderr.

Every route is described in [docs/api.md](docs/api.md).

## The admin command line

```text
python admin.py [--db PATH] COMMAND ...
```

`--db` works as for the server (`$BOOKSHOP_DB`, else `bookshop.db`). Exit codes: 0 when it's done,
1 when something it names doesn't exist (or, for `add-book`, exists already), 2 for invalid input.
Errors go to stderr.

| Command | What it does |
|---|---|
| `add-book --isbn ISBN --title T --author A --price 12.50 [--stock N]` | Adds a book and prints its id. |
| `import-books FILE.csv` | Adds every book in a CSV file, or none of them. |
| `restock BOOK_ID COUNT` | Adds 1 to 10000 copies to a book's stock and prints the new quantity. |
| `deactivate BOOK_ID` | Stops listing and selling a book. Its orders stay as they are. |
| `set-tier EMAIL regular\|member` | Makes a customer a member, or a regular customer again. |
| `low-stock [--threshold N]` | Prints `ID<TAB>COPIES<TAB>TITLE` for every book with at most N copies left (default 2), fewest first, then by title. |

Books:

- An ISBN is an ISBN-13 with a correct check digit. Hyphens and spaces may be written in it
  (`978-0-261-10221-7`); they're dropped before it's stored. Two books can't have the same ISBN.
- A price is written in euros with at most two decimals: `12.50`, `12.5` and `12` are 1250, 1250 and
  1200 cents. `12.505`, `-1` and `1,50` are refused.
- `import-books` reads a UTF-8 CSV file whose first line is the header `isbn,title,author,price,stock`.
  Blank lines are skipped. If any line is invalid, or has an ISBN that's taken, it prints
  `error: line N: ...` and imports nothing. Otherwise it prints `imported N books`.

## Discounts

An order gets the largest of the bulk and code discounts it qualifies for; a member then gets the
member discount on top.

- **bulk**: 10% off an order of 5 or more books in total, counting every line.
- **member**: 5% off what's left after the other discount, for customers whose tier is `member`.
- **codes**: an order may give a discount code. `WINTER15` takes 15% off and `WELCOME5` 5%. Codes
  are case-insensitive. An unknown or retired code (such as `SPRING20`) refuses the order.

Discounts are rounded to the cent, halves up. When bulk and a code take off the same amount, the
code wins. `bookshop/discounts.py` decides every discount.

## Conventions

- Every amount is an integer number of cents; `bookshop/money.py` does every rounding.
- All SQL is in `bookshop/db.py`; no other module of the shop imports sqlite3.
- Every route is listed in `ROUTES` in `bookshop/server.py`, and every answer goes through
  `Handler.send_json`, errors included.

## Tests

```text
python -m unittest discover -s tests
```

The tests share one seeded database, built once per run by `tests/helpers.py`. GitHub Actions runs
them on every push (`.github/workflows/tests.yml`).
