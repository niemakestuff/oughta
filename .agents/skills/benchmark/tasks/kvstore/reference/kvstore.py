"""kvstore: a small key-value service over HTTP, with TTLs and a write-ahead log.

    KV_PORT=0 KV_DATA=data python kvstore.py

Listens on 127.0.0.1, on $KV_PORT (unset or 0: a free port), and prints
`listening on http://127.0.0.1:PORT` once it accepts requests. Data lives in $KV_DATA (default
`data`). The API is described in README.md.
"""

import http.server
import json
import os
import re
import sys
import urllib.parse

import store

KEY = re.compile(r"[A-Za-z0-9._-]{1,128}")


class Handler(http.server.BaseHTTPRequestHandler):
    server_version = "kvstore"
    data = None  # the Store, set in main()

    def send_json(self, status, body=None):
        payload = b"" if body is None else json.dumps(body, ensure_ascii=False).encode("utf-8")
        self.send_response(status)
        if body is not None:
            self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def error(self, status, message):
        self.send_json(status, {"error": message})

    def log_message(self, *args):
        pass

    def route(self, method):
        url = urllib.parse.urlsplit(self.path)
        parts = url.path.split("/")
        if url.path == "/keys":
            if method != "GET":
                return self.error(405, "use GET on /keys")
            prefix = urllib.parse.parse_qs(url.query).get("prefix", [""])[0]
            return self.send_json(200, {"keys": self.data.keys(prefix)})
        if len(parts) == 3 and parts[1] == "keys" and parts[2]:
            if method not in ("GET", "PUT", "DELETE"):
                return self.error(405, "use GET, PUT or DELETE on /keys/KEY")
            key = parts[2]
            if not KEY.fullmatch(key):
                return self.error(400, "a key is 1 to 128 letters, digits, '.', '_' or '-'")
            return getattr(self, method.lower())(key)
        return self.error(404, "no such path")

    def get(self, key):
        found = self.data.get(key)
        if found is None:
            return self.error(404, "no such key")
        value, ttl = found
        self.send_json(200, {"key": key, "value": value, "ttl": ttl})

    def put(self, key):
        try:
            length = int(self.headers.get("Content-Length") or 0)
            body = json.loads(self.rfile.read(length).decode("utf-8"))
        except (ValueError, UnicodeDecodeError):
            return self.error(400, "the body must be a JSON object")
        if not isinstance(body, dict):
            return self.error(400, "the body must be a JSON object")
        value = body.get("value")
        if not isinstance(value, str):
            return self.error(400, "value must be a string")
        ttl = body.get("ttl")
        if ttl is None:
            ttl = store.DEFAULT_TTL
        if isinstance(ttl, bool) or not isinstance(ttl, int) or not 1 <= ttl <= store.MAX_TTL:
            return self.error(400, "ttl must be a whole number of seconds from 1 to %d" % store.MAX_TTL)
        try:
            created = self.data.put(key, value, ttl)
        except store.TooBig:
            return self.error(413, "a value is at most %d bytes" % store.MAX_VALUE_BYTES)
        except store.Full:
            return self.error(507, "the store is full (%d bytes)" % store.MAX_TOTAL_BYTES)
        self.send_json(201 if created else 200, {"key": key, "value": value, "ttl": ttl})

    def delete(self, key):
        if not self.data.delete(key):
            return self.error(404, "no such key")
        self.send_json(204)

    def do_GET(self):
        self.route("GET")

    def do_PUT(self):
        self.route("PUT")

    def do_DELETE(self):
        self.route("DELETE")

    def do_POST(self):
        self.route("POST")

    def do_PATCH(self):
        self.route("PATCH")


def main():
    folder = os.environ.get("KV_DATA") or "data"
    port = int(os.environ.get("KV_PORT") or 0)
    os.makedirs(folder, exist_ok=True)
    try:
        held = store.FolderLock(folder)
    except store.Busy:
        print("another server is using %s" % folder, file=sys.stderr)
        return 1
    Handler.data = store.Store(folder)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print("listening on http://127.0.0.1:%d" % server.server_address[1], flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
        held.file.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
