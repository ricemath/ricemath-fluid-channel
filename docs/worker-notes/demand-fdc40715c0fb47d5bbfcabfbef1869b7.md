Plan: add top-level env RUSTUP_TOOLCHAIN: 1.100.1 to .github/workflows/npm.yml before permissions/jobs.
Keep rustup lines; check tools/check_npm_workflow.py only if it rejects.
Run tools/gate.sh last.
- 2026-12-10T04:06:26Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-fdc40715c0fb47d5bbfcabfbef1869b7.md.
Gate running; npm.yml env added; checker passes. Waiting for gate tail.
Gate still running at Go race tests; waiting for GATE GREEN.
- 2026-12-10T04:08:57Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-fdc40715c0fb47d5bbfcabfbef1869b7.md.
- 2026-12-10T04:09:58Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-fdc40715c0fb47d5bbfcabfbef1869b7.md.
- 2026-12-10T04:10:58Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-fdc40715c0fb47d5bbfcabfbef1869b7.md.
- 2026-12-10T04:11:58Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: .github/workflows/npm.yml, docs/worker-notes/demand-fdc40715c0fb47d5bbfcabfbef1869b7.md.
Gate finished: GATE GREEN. Work committed. Done.
