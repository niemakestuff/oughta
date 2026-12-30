import contextlib
import datetime
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "backup"))

import backup  # noqa: E402

UTC = datetime.timezone.utc


class BackupTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)

    def folder(self, name, files=None):
        path = os.path.join(self.tmp, name)
        os.makedirs(path)
        for file_name, data in (files or {}).items():
            with open(os.path.join(path, file_name), "wb") as f:
                f.write(data)
        return path

    def test_archive_name(self):
        when = datetime.datetime(2026, 12, 1, 2, 15, 0, tzinfo=UTC)
        self.assertEqual(backup.archive_name("db1", when), "db1-20261201T021500Z.tar.gz")

    def test_create_writes_archive_and_checksum(self):
        source = self.folder("source", {"all.sql": b"SELECT 1;\n"})
        dest = os.path.join(self.tmp, "dest")
        path = backup.create("db1", source, dest)
        self.assertTrue(os.path.isfile(path))
        with open(path + ".sha256") as f:
            self.assertEqual(f.read().split()[0], backup.sha256_file(path))

    def test_prune_keeps_seven_days(self):
        dest = self.folder("dest")
        for day in range(1, 11):
            open(os.path.join(dest, "db1-202612%02dT021500Z.tar.gz" % day), "wb").close()
        with contextlib.redirect_stdout(io.StringIO()):
            backup.prune(dest, keep_daily=7, keep_weekly=0)
        self.assertEqual(len(os.listdir(dest)), 7)
        self.assertNotIn("db1-20261203T021500Z.tar.gz", os.listdir(dest))

    def test_restore_round_trip(self):
        source = self.folder("source", {"all.sql": b"SELECT 1;\n", "globals.sql": b"CREATE ROLE ops;\n"})
        path = backup.create("db1", source, os.path.join(self.tmp, "dest"))
        into = os.path.join(self.tmp, "restored")
        done = subprocess.run([sys.executable, os.path.join(ROOT, "backup", "restore.py"), path, "--into", into],
                              capture_output=True)
        self.assertEqual(done.returncode, 0, done.stderr)
        with open(os.path.join(into, "globals.sql"), "rb") as f:
            self.assertEqual(f.read(), b"CREATE ROLE ops;\n")


if __name__ == "__main__":
    unittest.main()
