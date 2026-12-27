Plan: resolve conflict in release-ci.yml, make every job run all capi tests, add exceptions list with reasons, add check test under tests/ that fails on old workflow.
02:15 resolved conflict keeping HEAD loop (covers mutants_1_fields). Existing check: capi/tests/release_ci_package.rs. Next: run it + native cmd in new target dir.
