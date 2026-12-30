"""The current time, for everything in kvstore: nothing else reads the clock."""

import time


def now():
    """Seconds since the epoch, as a float."""
    return time.time()
