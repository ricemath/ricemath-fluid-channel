"""Check four threads against one thread, and that the import keeps the GIL off."""

import subprocess
import sys
import threading
from time import monotonic

from test_replay import read_replay
from test_threads import outcome

THREADS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when each runs every replay row, then results equal the serial ones."""
    start = monotonic()
    rows, end = read_replay()
    assert len(rows) == end
    serial = [outcome(row) for row in rows]
    results: list[list[tuple[object, ...]]] = [[] for _ in range(THREADS)]
    barrier = threading.Barrier(THREADS)

    def work(index: int) -> None:
        barrier.wait()
        results[index] = [outcome(row) for row in rows]

    threads = [threading.Thread(target=work, args=(index,)) for index in range(THREADS)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    for result in results:
        assert result == serial
    assert monotonic() - start < 30


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package is imported, then it stays off."""
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = check() if check else True\n"
                "import pyrmathfluidchannel\n"
                "after = check() if check else True\n"
                "print(before, after)\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    before, after = done.stdout.split()
    # A build with the GIL on, or without sys._is_gil_enabled, reports True before: nothing to hold.
    assert before == "True" or after == "False"
