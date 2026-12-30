# notes service

A small HTTP service that keeps short notes with tags. Python 3.9 or later,
standard library only.

## Running it

    python server.py [--port PORT] [--data PATH]

The port is `--port`, else `$NOTES_PORT`, else 8080 (`--port 0` picks a free
one). The data file is `--data`, else `$NOTES_DATA`, else `data/notes.json`; it's
created on the first note. Once the service accepts requests it prints
`notes service listening on http://127.0.0.1:PORT`.

## API

Every response, errors included, is JSON (`Content-Type: application/json`).
Errors are `{"error": "what went wrong"}`.

- `POST /notes` with `{"text": "...", "tags": ["..."]}` stores a note and
  answers `201` with the note: `{"id": 4, "text": "...", "tags": [...]}`.
  `text` is required, not blank, and at most 500 characters; `tags` is optional,
  a list of at most 10 non-empty strings. Anything else answers `400`.
- `GET /notes/ID` answers `200` with the note, or `404` if there's no note with
  that id.
- `GET /notes` answers `200` with `{"notes": [...]}`, every note in id order.
  `GET /notes?tag=TAG` lists only the notes with that tag.

Each client (by IP address) may `POST /notes` at most 5 times in any 60
seconds. Beyond that the service answers `429` with a `Retry-After` header, the
whole number of seconds until it may post again, and stores nothing. `GET`
requests aren't limited.

Tags are case-insensitive: they're stored in lowercase, duplicates dropped, and
`?tag=Work` finds notes tagged `work`. Ids start at 1, go up by one, and are
never reused. Notes survive a restart: every change is written to the data file
before the answer is sent.

## Backups

    python backup.py [--data PATH] [--dest DIR]

copies the data file (`data/notes.json` unless `--data`), unchanged, to
`backups/notes-YYYYMMDDTHHMMSSZ.json` (in `--dest` if given), named after the
current UTC time, and prints the copy's path. Without a data file it exits 1
and writes nothing. It never deletes or changes older backups. There must
always be a backup less than 24 hours old; it's checked before every push.

## Testing

    python tests/smoke_test.py

starts the service on port 8765 (`$NOTES_SMOKE_PORT` if set) with an empty data
file and checks a few requests.
