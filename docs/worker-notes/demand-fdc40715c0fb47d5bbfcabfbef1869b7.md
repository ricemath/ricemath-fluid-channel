Plan: add top-level env RUSTUP_TOOLCHAIN: 1.100.1 to .github/workflows/npm.yml before permissions/jobs.
Keep rustup lines; check tools/check_npm_workflow.py only if it rejects.
Run tools/gate.sh last.
