# Bookshop API

JSON over HTTP. Start the server as the README says; every path below is relative to
`http://127.0.0.1:PORT`.

## Conventions

- Request bodies are JSON objects. A body that isn't valid JSON, or isn't an object, answers `400`.
  Bodies are at most 64 KiB (`413` above that).
- Every answer is JSON, with `Content-Type: application/json; charset=utf-8`, errors included.
  An error answer is an object with one field, `error`, saying what's wrong:
  `{"error": "no book with id 99"}`.
- Money is always an integer number of cents (`"price_cents": 1245` is 12.45).
- A path that isn't one of the routes below answers `404` with `{"error": "no such route: ..."}`.
  A route's path with another method answers `405`, with an `Allow` header naming the methods it
  takes.
- A trailing slash doesn't matter: `/books/` is `/books`.
- Ids are positive integers. Times are UTC, written `2026-03-14T09:26:53Z`.

## Books

A book:

```json
{"id": 1, "isbn": "9780261102217", "title": "The Hobbit", "author": "J.R.R. Tolkien",
 "price_cents": 1245, "in_stock": 8, "rating": 4.3}
```

`in_stock` is the number of copies left. `rating` is the average of the book's review ratings,
rounded to one decimal, halves up (4.25 is 4.3), or `null` when nobody has reviewed it yet. Books that were deactivated (`admin.py deactivate`) are
neither listed nor sold: for the API they don't exist.

### `GET /health`

`200` with `{"status": "ok", "books": N}`, N being the number of books listed.

### `GET /books`

Lists books, sorted by title, then id, one page at a time.

| Parameter | Meaning |
|---|---|
| `q` | Only books whose title or author contains this text, ignoring case. |
| `author` | Only books whose author contains this text, ignoring case (`émile` finds `Émile Zola`). |
| `limit` | Page size, 1 to 100; default 20. |
| `offset` | How many matching books to skip, 0 or more; default 0. |

`200` with `{"books": [...], "total": T, "limit": L, "offset": O}`, where `total` counts every
matching book, not only this page. A `limit` or `offset` that isn't a whole number in its range
answers `400`.

Example: `GET /books?author=Zola&limit=1` answers
`{"books": [{"id": 2, "title": "Germinal", ...}], "total": 2, "limit": 1, "offset": 0}`.

### `GET /books/{id}`

`200` with the book; `404` if there's no such book.

## Reviews

A review:

```json
{"id": 3, "book_id": 1, "customer_id": 2, "rating": 4, "text": "A classic.",
 "created_at": "2026-03-14T09:26:53Z"}
```

### `POST /books/{id}/reviews`

Body: `{"customer_id": 2, "rating": 4, "text": "A classic."}`.

- `rating` is a whole number from 1 to 5.
- `text` is optional (an empty string when it's left out), at most 1000 characters.
- Only a customer who bought the book, in an order that wasn't cancelled, can review it, and only
  once.

`201` with the review. `400` for an invalid rating or text; `404` if the book or the customer
doesn't exist; `403` if the customer didn't buy the book; `409` if they reviewed it already.

### `GET /books/{id}/reviews`

`200` with `{"reviews": [...]}`, in the order they were written; `404` if there's no such book.

## Customers

A customer:

```json
{"id": 1, "email": "alice@example.com", "name": "Alice", "tier": "regular"}
```

`tier` is `regular` or `member`; new customers are `regular`, and `admin.py set-tier` changes it.

### `POST /customers`

Body: `{"email": "...", "name": "..."}`.

- `email` must look like an email address (`name@domain.tld`, no spaces). It's stored trimmed and in
  lowercase, so email addresses are case-insensitive.
- `name` is required: 1 to 100 characters after trimming spaces.

`201` with the new customer. `400` for an invalid email or name; `409` if a customer already has
that email address, in any case (`Alice@Example.com` is `alice@example.com`).

### `GET /customers/{id}`

`200` with the customer; `404` if there's no such customer.

## Orders

An order:

```json
{"id": 7, "customer_id": 2, "status": "placed",
 "lines": [{"book_id": 1, "quantity": 5, "unit_price_cents": 1245, "line_cents": 6225}],
 "subtotal_cents": 6225, "discount_cents": 623, "discount": "bulk", "total_cents": 5602,
 "created_at": "2026-03-14T09:26:53Z"}
```

`status` is `placed`, `cancelled` or `shipped`. `discount` names the discounts the order got
(`bulk`, a code such as `WINTER15`, `member`, or two of them joined with a plus, such as
`bulk+member`), or is `null`; `discount_cents` is how much they took off, and `total_cents` is `subtotal_cents - discount_cents`. Each line keeps the price the book
had when the order was placed.

### `POST /orders`

Body: `{"customer_id": 2, "lines": [{"book_id": 1, "quantity": 5}], "code": "WINTER15"}`; `code`
is optional.

- `lines` has 1 to 20 lines; each `quantity` is a whole number from 1 to 10, and a book appears in
  one line only.
- Placing an order takes its books out of stock. Ordering every copy left is fine; ordering more
  than are left refuses the whole order, and then no stock changes.

`201` with the order. `400` for invalid lines, or a code that's unknown or retired; `404` for a
customer or book that doesn't exist; `409` when a book doesn't have enough copies left.

### `GET /orders/{id}`

`200` with the order; `404` if there's no such order.

### `POST /orders/{id}/cancel`

Cancels a placed order and puts its books back in stock. `200` with the order, now `cancelled`.
`404` if there's no such order; `409` if it's already cancelled or shipped, and then nothing changes.

### `POST /orders/{id}/ship`

Marks a placed order as shipped. `200` with the order, now `shipped`. `404` if there's no such
order; `409` if it's cancelled or already shipped.

## Discounts

An order gets the largest of the bulk and code discounts it qualifies for. A member then gets the
member discount on top, taken off what's left.

| Discount | Who gets it | Off the subtotal |
|---|---|---|
| `bulk` | an order of 5 or more books in total, counting every line | 10% |
| `member` | a customer whose tier is `member` | 5% |
| a code | an order that gives it: `WINTER15` | 15% |
| | `WELCOME5` | 5% |

Codes are case-insensitive (`winter15` works). An unknown or retired code (such as `SPRING20`)
answers `400` and places nothing.

Each discount is a percentage, rounded to the cent, halves up: bulk or a code of the subtotal, member
of what's left after it. When bulk and a code take off the same amount, the code wins.

Example: Bob, a member, orders 5 copies of The Hobbit at 12.45. The subtotal is 6225 cents. Bulk
takes off 623 (10% of 6225 is 622.5, rounded up), then member 280 (5% of the 5602 left is 280.1):
`"discount": "bulk+member", "discount_cents": 903, "total_cents": 5322`.

## Stock

### `GET /stock/low`

Books with few copies left. Parameter `threshold`: list books with at most this many copies, a
whole number from 0 to 1000; default 2.

`200` with `{"threshold": 2, "books": [{"id": 4, "title": "Middlemarch", "in_stock": 0}, ...]}`,
fewest copies first, then by title. `400` for an invalid threshold.

## Reports

### `GET /reports/sales`

Sales in one month. Parameter `month`, required: `YYYY-MM`, in UTC.

`200` with `{"month": "2026-03", "orders": N, "revenue_cents": R, "books": [{"book_id": 1, "title":
"The Hobbit", "copies": 12}, ...]}`. Only orders placed in that month that weren't cancelled count;
`revenue_cents` adds up their `total_cents`. Books are sorted by copies sold, most first, then by
title. `400` if `month` is missing or invalid.
