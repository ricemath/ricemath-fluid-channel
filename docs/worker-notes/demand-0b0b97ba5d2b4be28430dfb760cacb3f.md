# demand-0b0b97ba notes
- Goal: fix the 2 failing buffer-protocol parity tests (StopIteration at test_bdd_pyo3_api_parity.py:183) so tools/gate.sh is GATE GREEN.
- Plan: read the test near line 183, find why no slice function is found, fix test or pyo3 module, run pytest, then gate.
- cause: test station candidates start at 0.0, C rule rejects zero stations; changed to nonzero (5,10,20,40) and default [-10,-20,-30]
- 2026-12-07T21:38:07Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-0b0b97ba5d2b4be28430dfb760cacb3f.md, python/tests/test_bdd_pyo3_api_parity.py.
- 2026-12-07T21:39:07Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-0b0b97ba5d2b4be28430dfb760cacb3f.md, python/tests/test_bdd_pyo3_api_parity.py.
- 2026-12-07T21:40:08Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-0b0b97ba5d2b4be28430dfb760cacb3f.md, python/tests/test_bdd_pyo3_api_parity.py.
- 2026-12-07T21:41:09Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-0b0b97ba5d2b4be28430dfb760cacb3f.md, python/tests/test_bdd_pyo3_api_parity.py.
- 2026-12-07T21:42:09Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-0b0b97ba5d2b4be28430dfb760cacb3f.md, python/tests/test_bdd_pyo3_api_parity.py.
- 2026-12-07T21:43:10Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-0b0b97ba5d2b4be28430dfb760cacb3f.md, python/tests/test_bdd_pyo3_api_parity.py.
