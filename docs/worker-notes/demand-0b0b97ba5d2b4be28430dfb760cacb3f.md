# demand-0b0b97ba notes
- Goal: fix the 2 failing buffer-protocol parity tests (StopIteration at test_bdd_pyo3_api_parity.py:183) so tools/gate.sh is GATE GREEN.
- Plan: read the test near line 183, find why no slice function is found, fix test or pyo3 module, run pytest, then gate.
