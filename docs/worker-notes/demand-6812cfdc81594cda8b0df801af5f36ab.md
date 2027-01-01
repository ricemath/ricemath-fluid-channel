I will fix the reported optional-set type error in tools/gate_scope.py.
I will read the repository instructions and existing gate-scope tests first.
I will preserve the task scope and verify with focused checks, without running the whole gate.
Confirmed the self-test passes an optional result from kept() to check_short(); added an explicit None branch that reports an unexpected whole-gate scope as a self-test failure.
