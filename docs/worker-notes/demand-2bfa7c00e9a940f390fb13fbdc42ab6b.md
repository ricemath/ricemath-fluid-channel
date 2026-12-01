Plan: split && lint line in tools/gate.sh into two lines, run check_lints, fix faults, prove with temp noqa comment.
- split lint line; base check_lints exit 0; next: self-test and noqa proof
- negative proof: gate exit 1 at lint step; restored; full gate GATE GREEN. committing.
