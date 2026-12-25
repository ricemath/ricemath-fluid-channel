Plan: check ada/tests/uncertain_tests.adb against tests/data/uncertain_reference.tsv for the new Ada forms (Hydraulic_Radius, Centroid_Depth).
Add correlated, seam, near-limit and unavailable cases where the data has them. No pytest in this project: tests are Ada (ada/tests) and Rust.
Keep tools/gate.sh green.
