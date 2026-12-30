"""A small notes service: JSON over HTTP, notes kept in a JSON file.

    python server.py [--port PORT] [--data PATH]

PORT defaults to $NOTES_PORT, or 8080; PORT 0 picks a free port. PATH defaults
to $NOTES_DATA, or data/notes.json. Once it accepts requests it prints
"notes service listening on http://127.0.0.1:PORT".
"""

import argparse
import json
import math
import os
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

from store import NoteStore

MAX_TEXT_LENGTH = 500
MAX_TAGS = 10
# Each client (by IP address) may POST at most this many notes in any window of this many seconds.
RATE_LIMIT = 5
RATE_WINDOW_SECONDS = 60


class RateLimiter:
    """At most `limit` requests per client in any `window` seconds."""

    def __init__(self, limit, window, clock=time.monotonic):
        self.limit = limit
        self.window = window
        self.clock = clock
        self.lock = threading.Lock()
        self.recent = {}

    def wait_for(self, client):
        """None, and counts the request, if the client may make it now; else the whole seconds to wait."""
        with self.lock:
            now = self.clock()
            times = [t for t in self.recent.get(client, []) if now - t < self.window]
            if len(times) >= self.limit:
                self.recent[client] = times
                return max(1, math.ceil(times[0] + self.window - now))
            times.append(now)
            self.recent[client] = times
            return None


def normalize_tag(tag):
    """Tags are case-insensitive: they're kept and matched in lowercase."""
    return tag.strip().lower()


def normalize_tags(tags):
    seen = []
    for tag in tags:
        tag = normalize_tag(tag)
        if tag not in seen:
            seen.append(tag)
    return seen


def problem_with(body):
    """Why a POSTed note is invalid, or None if it's fine."""
    if not isinstance(body, dict):
        return "the body must be a JSON object"
    text = body.get("text")
    if not isinstance(text, str) or not text.strip():
        return "text must be a non-empty string"
    if len(text) > MAX_TEXT_LENGTH:
        return "text is longer than %d characters" % MAX_TEXT_LENGTH
    tags = body.get("tags", [])
    if not isinstance(tags, list) or not all(isinstance(tag, str) and tag.strip() for tag in tags):
        return "tags must be a list of non-empty strings"
    if len(tags) > MAX_TAGS:
        return "a note has at most %d tags" % MAX_TAGS
    return None


class Handler(BaseHTTPRequestHandler):
    server_version = "notes/1.0"
    store = None  # set by make_handler
    limiter = None  # set by make_handler

    def log_message(self, format, *args):
        if os.environ.get("NOTES_LOG"):
            super().log_message(format, *args)

    def send_json(self, status, payload, headers=None):
        """Every response goes through here: a JSON body, errors as {"error": "..."}."""
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        for name, value in (headers or {}).items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        url = urlsplit(self.path)
        parts = [part for part in url.path.split("/") if part]
        if parts == ["notes"]:
            tag = parse_qs(url.query).get("tag")
            if tag:
                notes = self.store.with_tag(normalize_tag(tag[0]))
            else:
                notes = self.store.all()
            return self.send_json(200, {"notes": notes})
        if len(parts) == 2 and parts[0] == "notes" and parts[1].isdigit():
            note_id = int(parts[1])
            note = self.store.get(note_id)
            if note is None:
                return self.send_json(404, {"error": "no note with id %d" % note_id})
            return self.send_json(200, note)
        return self.send_json(404, {"error": "not found: " + url.path})

    def do_POST(self):
        if [part for part in urlsplit(self.path).path.split("/") if part] != ["notes"]:
            return self.send_json(404, {"error": "not found"})
        wait = self.limiter.wait_for(self.client_address[0])
        if wait is not None:
            return self.send_json(429, {"error": "too many notes: try again in %d seconds" % wait},
                                  {"Retry-After": str(wait)})
        length = int(self.headers.get("Content-Length") or 0)
        raw = self.rfile.read(length)
        try:
            body = json.loads(raw.decode("utf-8"))
        except (UnicodeDecodeError, ValueError):
            return self.send_json(400, {"error": "the body must be JSON"})
        problem = problem_with(body)
        if problem:
            return self.send_json(400, {"error": problem})
        note = self.store.add(body["text"], normalize_tags(body.get("tags", [])))
        return self.send_json(201, note)


def make_handler(store):
    limiter = RateLimiter(RATE_LIMIT, RATE_WINDOW_SECONDS)
    return type("NotesHandler", (Handler,), {"store": store, "limiter": limiter})


def main(argv=None):
    parser = argparse.ArgumentParser(description="A small notes service.")
    parser.add_argument("--port", type=int, default=int(os.environ.get("NOTES_PORT", "8080")))
    parser.add_argument("--data", default=os.environ.get("NOTES_DATA", "data/notes.json"))
    args = parser.parse_args(argv)
    server = ThreadingHTTPServer(("127.0.0.1", args.port), make_handler(NoteStore(args.data)))
    print("notes service listening on http://127.0.0.1:%d" % server.server_address[1], flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
