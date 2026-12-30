"""Runs the bookshop API.

python serve.py [--port PORT] [--db PATH] [--verbose]

The port comes from --port, else $BOOKSHOP_PORT, else 0 (the system picks a free one); the database
from --db, else $BOOKSHOP_DB, else bookshop.db. Prints "listening on http://127.0.0.1:PORT" once it
accepts requests.
"""

import argparse
import os
import sys

from bookshop.db import connect
from bookshop.server import make_server


def main(argv=None):
    parser = argparse.ArgumentParser(description="Run the bookshop API.")
    parser.add_argument("--port", type=int, default=int(os.environ.get("BOOKSHOP_PORT") or 0))
    parser.add_argument("--db", default=os.environ.get("BOOKSHOP_DB") or "bookshop.db")
    parser.add_argument("--verbose", action="store_true", help="log every request to stderr")
    args = parser.parse_args(argv)
    connect(args.db).close()  # creates the database on first use
    server = make_server(args.db, args.port, verbose=args.verbose)
    print("listening on http://127.0.0.1:%d" % server.server_address[1], flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
