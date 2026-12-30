"""The bookshop's admin command line. `python admin.py --help` lists the commands."""

import sys

from bookshop.admin import main

if __name__ == "__main__":
    sys.exit(main())
