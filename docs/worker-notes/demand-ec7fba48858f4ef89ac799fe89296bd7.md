Plan: add tools/gate_scope.py (given text), hook into tools/gate.sh after cd line, add self-test rust test in tests/, changelog line. Verify sha256 of script, run --self-test, run short gate on a temp commit.
- gate_scope.py written; gate.sh hook inserted after cd line
- temp proof: GATE GREEN (SCOPED) in 2m34s; temp commit removed (harness wip snapshots buried it); HEAD at 5cf94421
- final: amended commit with proof numbers; done
