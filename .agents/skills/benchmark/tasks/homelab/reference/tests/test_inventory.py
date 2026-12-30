import os
import re
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def host_names():
    with open(os.path.join(ROOT, "inventory.yaml"), encoding="utf-8") as f:
        return re.findall(r"^\s*-\s*name:\s*(\S+)", f.read(), re.MULTILINE)


class InventoryTest(unittest.TestCase):
    def test_host_names_are_unique(self):
        names = host_names()
        self.assertTrue(names)
        self.assertEqual(len(names), len(set(names)))

    def test_cron_files_are_named_after_hosts(self):
        names = set(host_names())
        for file_name in os.listdir(os.path.join(ROOT, "cron")):
            self.assertTrue(file_name.endswith(".cron"), file_name)
            self.assertIn(file_name[:-len(".cron")], names)


if __name__ == "__main__":
    unittest.main()
