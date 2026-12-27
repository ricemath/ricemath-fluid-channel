Plan: resolve conflict in release-ci.yml, make every job run all capi tests, add exceptions list with reasons, add check test under tests/ that fails on old workflow.
02:15 resolved conflict keeping HEAD loop (covers mutants_1_fields). Existing check: capi/tests/release_ci_package.rs. Next: run it + native cmd in new target dir.
02:16 release_ci_package check passes 6/6. running native C-package command in /tmp/fc-target-run
02:16 native command: all 9 capi test binaries + lib pass (exit 0). Did not run full gate. Conflict left for launcher to commit. Done.
