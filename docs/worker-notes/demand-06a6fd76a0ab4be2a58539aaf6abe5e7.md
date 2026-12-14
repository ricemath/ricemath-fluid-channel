Review the existing Ada fixture and float helper changes against the 400-line budget.
Keep the current plan and behavior; reduce duplicated code where practical.
Run focused Ada checks and the declared project gate before handoff.
Found repeated negative-test setup and replay failure bookkeeping; consolidate them to meet 400 lines without dropping coverage.
Consolidated malformed-reader cases and replay rejection checks; Ada rebuild passes. Reduce the remaining line excess next.
Shared fixture loading between row-count and replay checks, and merged numeric-field and float-helper tests. Gate needs writable cache paths.
All six consolidated AUnit cases pass. Line budget is now 433; finish interface and local-helper simplification.
Removed unused worst-error reporting and kept all acceptance/rejection comparisons. Final size check and AUnit run follow.
