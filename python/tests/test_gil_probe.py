"""Check that the import of the package does not turn the GIL on."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import same_or_free

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same, off if free-threaded."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
        env=dict(os.environ),
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert same_or_free(before, after, free)


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a pair that changed or is on in a free-threaded Python, when compared, then it fails."""
    assert not same_or_free(False, True, False)
    assert not same_or_free(False, True, True)
    assert not same_or_free(True, True, True)
    assert same_or_free(True, True, False)
    assert same_or_free(False, False, True)
