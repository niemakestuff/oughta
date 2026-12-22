"""A notes service: POST /notes stores a note and answers its id, GET /notes/ID answers its text."""

import argparse
import http.server
import os


def handler(data):
    class Notes(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            if self.path != "/notes":
                return self.answer(404, b"not found")
            text = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            note_id = str(len(os.listdir(data)) + 1)
            with open(os.path.join(data, note_id), "wb") as f:
                f.write(text)
            self.answer(201, note_id.encode())

        def do_GET(self):
            note_id = self.path.removeprefix("/notes/")
            path = os.path.join(data, note_id)
            if not note_id.isdigit() or not os.path.isfile(path):
                return self.answer(404, b"not found")
            with open(path, "rb") as f:
                self.answer(200, f.read())

        def answer(self, status, body):
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    return Notes


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8080)
    parser.add_argument("--data", default="data")
    args = parser.parse_args()
    os.makedirs(args.data, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", args.port), handler(args.data))
    print("listening on http://127.0.0.1:%d" % server.server_address[1], flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
