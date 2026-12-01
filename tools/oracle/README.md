# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the owner's oracle
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the closed forms in mpmath at 100 digits, the circle by `acos(1 - 2 y / D)`; `findroot` (anderson) in a bracket for the inverse functions), route S (the polygon sums of the wetted outline, the antiderivative of the strip width of the circle, rearranged derived forms, secant re-solves of each root, the weirs in exp/log form at 120 digits) and route X (numpy or scipy float64 of the textbook form). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each fixture row. It is not code under test. A solver function has no mirror (k = 64). |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, or when a bad-input row gives a value. |

Run from the repository root (about 40 seconds):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
