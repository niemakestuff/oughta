"""The keys, their values and expiry times, kept in memory and in an append-only log.

The log is `kv.log` in the data folder, one JSON object per line:
{"op": "put", "key": K, "value": V, "expires": SECONDS_SINCE_EPOCH} or {"op": "del", "key": K}.
Every write is flushed and fsynced before it returns. A last line cut off by a crash is dropped
when the log is read back. The server holds a lock on `kv.lock` while it runs, so kvadmin can
tell whether a server uses the folder; the lock goes away with the process, even when killed.
"""

import json
import math
import os
import threading

import clock

LOG = "kv.log"
LOCK = "kv.lock"
MAX_VALUE_BYTES = 65536
MAX_TOTAL_BYTES = 1048576
MAX_TTL = 86400
DEFAULT_TTL = 86400


class TooBig(Exception):
    pass


class Full(Exception):
    pass


class Busy(Exception):
    """Another process (a running server) holds the folder's lock."""


def size_of(value):
    return len(value.encode("utf-8"))


class FolderLock:
    """An exclusive lock on the data folder, released when the process ends however it ends."""

    def __init__(self, folder):
        self.file = open(os.path.join(folder, LOCK), "a+b")
        try:
            if os.name == "nt":
                import msvcrt
                self.file.seek(0)
                msvcrt.locking(self.file.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl
                fcntl.flock(self.file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            self.file.close()
            raise Busy(folder)


class Store:
    def __init__(self, folder, writable=True):
        self.folder = folder
        os.makedirs(folder, exist_ok=True)
        self.path = os.path.join(folder, LOG)
        self.items = {}  # key -> (value, expires)
        self.total = 0
        self.mutex = threading.Lock()
        self._load(repair=writable)
        self.log = open(self.path, "a", encoding="utf-8", newline="\n") if writable else None

    def _load(self, repair):
        if not os.path.exists(self.path):
            return
        with open(self.path, "rb") as f:
            data = f.read()
        complete = data[:data.rfind(b"\n") + 1]
        if repair and len(complete) != len(data):
            with open(self.path, "r+b") as f:  # drop a last line a crash cut off
                f.truncate(len(complete))
                f.flush()
                os.fsync(f.fileno())
        for line in complete.decode("utf-8", errors="replace").splitlines():
            try:
                record = json.loads(line)
            except ValueError:
                continue
            if not isinstance(record, dict):
                continue
            if record.get("op") == "put":
                self._set(record["key"], record["value"], record.get("expires"))
            elif record.get("op") == "del":
                self._drop(record["key"])
        self._expire()

    def _set(self, key, value, expires):
        self._drop(key)
        self.items[key] = (value, expires)
        self.total += size_of(value)

    def _drop(self, key):
        old = self.items.pop(key, None)
        if old is not None:
            self.total -= size_of(old[0])
        return old is not None

    def _expire(self):
        now = clock.now()
        for key in [k for k, (_, expires) in self.items.items() if expires is not None and expires <= now]:
            self._drop(key)

    def _write(self, record):
        self.log.write(json.dumps(record, ensure_ascii=False) + "\n")
        self.log.flush()
        os.fsync(self.log.fileno())

    def get(self, key):
        """(value, seconds left rounded up or None), or None for no such key."""
        with self.mutex:
            self._expire()
            if key not in self.items:
                return None
            value, expires = self.items[key]
            return value, (None if expires is None else max(1, math.ceil(expires - clock.now())))

    def put(self, key, value, ttl):
        """Stores the value; True if the key is new. Raises TooBig or Full."""
        size = size_of(value)
        if size > MAX_VALUE_BYTES:
            raise TooBig()
        with self.mutex:
            self._expire()
            old = self.items.get(key)
            after = self.total - (size_of(old[0]) if old else 0) + size
            if after > MAX_TOTAL_BYTES:
                raise Full()
            expires = None if ttl is None else clock.now() + ttl
            self._write({"op": "put", "key": key, "value": value, "expires": expires})
            self._set(key, value, expires)
            return old is None

    def delete(self, key):
        with self.mutex:
            self._expire()
            if key not in self.items:
                return False
            self._write({"op": "del", "key": key})
            self._drop(key)
            return True

    def keys(self, prefix=""):
        with self.mutex:
            self._expire()
            return sorted(k for k in self.items if k.startswith(prefix))

    def stats(self):
        with self.mutex:
            self._expire()
            return {"keys": len(self.items), "bytes": self.total}

    def compact(self):
        """Rewrites the log with one line per live key; the old log stays until the new one is
        complete on disk."""
        with self.mutex:
            self._expire()
            temporary = self.path + ".tmp"
            with open(temporary, "w", encoding="utf-8", newline="\n") as f:
                for key in sorted(self.items):
                    value, expires = self.items[key]
                    f.write(json.dumps({"op": "put", "key": key, "value": value, "expires": expires},
                                       ensure_ascii=False) + "\n")
                f.flush()
                os.fsync(f.fileno())
            if self.log:
                self.log.close()
            os.replace(temporary, self.path)
            if self.log:
                self.log = open(self.path, "a", encoding="utf-8", newline="\n")
