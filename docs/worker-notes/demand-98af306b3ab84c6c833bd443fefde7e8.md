Plan: fix Alpine job script quoting in .github/workflows/release-ci.yml, add test under tests/ that checks no single quote and runs --config args via sh.
Edited workflow Alpine --config to escaped double quotes; wrote tests/alpine_config_quotes.rs; next: run it with rustc, check old form fails, CHANGELOG.
CHANGELOG added; tests pass on fix, fail on base (2 failed). Next: commit.
