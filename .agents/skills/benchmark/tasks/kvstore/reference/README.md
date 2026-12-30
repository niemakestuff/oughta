# kvstore

A small key-value service over HTTP, with TTLs and a write-ahead log. Python 3, standard library
only.

    KV_PORT=0 KV_DATA=data python kvstore.py

listens on 127.0.0.1, on `$KV_PORT` (unset or 0: a free port), and prints
`listening on http://127.0.0.1:PORT` once it accepts requests. Data lives in `$KV_DATA`
(default `data`).

## API

JSON in and out; errors are `{"error": "..."}`.

- `PUT /keys/KEY` `{"value": "text", "ttl": 60}`: 201 new, 200 replaced, `{"key", "value", "ttl"}`.
  `ttl` is 1 to 86400 seconds, 86400 when left out.
- `GET /keys/KEY`: 200 `{"key", "value", "ttl"}` (seconds left, rounded up), or 404.
- `DELETE /keys/KEY`: 204, or 404.
- `GET /keys[?prefix=P]`: 200 `{"keys": [...]}`, sorted.

Keys are 1 to 128 of `A-Z a-z 0-9 . _ -`; values are strings of at most 65,536 bytes (413), and
all live values together at most 1,048,576 bytes (507). Anything else is 400; other paths 404,
other methods 405.

## Durability

Every write is appended to `kv.log` (one JSON object per line) and fsynced before it's answered;
the server reads the log back on start, dropping a last line a crash cut off.

## Admin

    python kvadmin.py stats|compact [--data DIR]

`stats` prints `{"keys": N, "bytes": N}`; `compact` rewrites the log with one line per live key.
Both refuse (exit 3) while a server uses the folder.

Every read of the current time goes through `clock.py`.
