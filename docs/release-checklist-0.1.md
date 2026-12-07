# Release 0.1.0: owner checklist

Release 0.1 is ready for the owner's review. Nothing has been published. This preparation keeps
`publish = false`; only the owner performs the publish and tag steps below.

1. Confirm the open points, scope adjustments and citation status below. Decide whether the package
   should include the generated fixtures (about 0.25 MB in the task estimate; actual size below).
2. Remove `publish = false` from `Cargo.toml` when ready for the first publish of this crate name.
3. Run `tools/gate.sh` and require its final line to be `GATE GREEN`.
4. Run `cargo package --offline --locked --list` and review the exact package contents again.
5. Run `cargo publish --dry-run` and review the result.
6. Run `cargo publish` after the dry run succeeds and the owner accepts the release.
7. Tag the published release `v0.1.0`.

## Open points for owner review

From PLAN.md, "Not measured or not done in the seed": the missing row functions are now
implemented, with the committed report and gate replay. These points remain open:

- The numpy float mirror and the crate's `libm` use different math libraries; the fixture factor 4
  covers their difference. The mirror does not establish agreement on every possible input.
- No comparison with printed tables or measured data. Route X uses numpy/scipy on the same textbook
  forms; it is a method check, not a comparison with an independent hydraulics package.
- Rust 1.85 is the declared MSRV and clippy checks `incompatible_msrv`; a Rust 1.85 build is still open.
- No CI workflow or C ABI, WebAssembly or other language binding.
- Speed has not been measured.

## Scope adjustments to confirm

1. No culvert inlet control in 0.1. Only the full-barrel outlet-control energy equation is included;
   FHWA HDS-5 coefficient tables were not read and their data licence is not recorded.
2. Manning roughness and weir coefficients are caller inputs. No coefficient tables or empirical
   correlations, including Rehbock and Kindsvater-Carter; these require reading a source first.
3. Direct step is a discrete sum with a stated number of steps, not an adaptive integral.
4. PLAN.md also excludes compound and other section shapes, part-full culverts and hydraulic tables,
   profile classification, complete station-by-station profiles, unsteady flow, sediment transport,
   design codes, units and bindings (including a Python package).

## Citations still marked `read: none`

All citations in the ten `spec/*.yaml` files remain `read: none`. No locator has been invented.

- Chow, V. T., *Open-Channel Hydraulics*, McGraw-Hill, 1959: named in every spec; locator `missing`.
- Textbook relations named in each spec: section geometry; Froude number and critical flow;
  Manning and Chezy uniform flow; specific energy; momentum and the Belanger hydraulic jump;
  gradually varied flow and direct step; standard-step energy balance; weir energy and critical
  flow; full-barrel culvert energy balance. All have locator `missing`.
- FHWA HDS-5 is named in the culvert relation citation but was not read; locator `missing`.
- numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) appear in every spec with locator "route X values only
  (numpy float64 of the textbook form, scipy brentq for a root); source not read". Numerical use
  does not mean source text was read. PROVENANCE.md records the permitted sources and their use.

## Package contents

Output of `cargo package --offline --locked --list --allow-dirty` with version 0.1.0
and `publish = false` (Cargo includes its generated manifest files):

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-cf2405a2012748f6bca131c2b242aa10.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/critical.yaml`
- `spec/culvert.yaml`
- `spec/energy.yaml`
- `spec/gvf.yaml`
- `spec/jump.yaml`
- `spec/normal.yaml`
- `spec/section.yaml`
- `spec/step.yaml`
- `spec/uniform.yaml`
- `spec/weir.yaml`
- `src/critical.rs`
- `src/culvert.rs`
- `src/energy.rs`
- `src/error.rs`
- `src/float.rs`
- `src/gvf.rs`
- `src/jump.rs`
- `src/lib.rs`
- `src/normal.rs`
- `src/section.rs`
- `src/solve.rs`
- `src/step.rs`
- `src/uniform.rs`
- `src/weir.rs`
- `tests/common/mod.rs`
- `tests/critical.rs`
- `tests/culvert.rs`
- `tests/energy.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/gvf.rs`
- `tests/jump.rs`
- `tests/normal.rs`
- `tests/replay_guard.rs`
- `tests/section.rs`
- `tests/step.rs`
- `tests/uniform.rs`
- `tests/weir.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

The list includes `tests/fixtures/` and `tools/`. The fixture files currently total 678,599 bytes
(0.68 MB, uncompressed); the task estimated about 0.25 MB. The owner decides whether
to retain them in the published package. The list also includes this checklist and worker notes;
review these documentation files before publishing. This command only lists package contents.

## crates.io package

- Gate step `crates.io package: file list and size` output: not run again after the
  left-out files below were added. The earlier run with the wider list printed
  `crates.io package: 128 files, archive 331040 bytes`. Write the new line here after the next gate run.
- Extra paths of the `include` list: `none` (`EXTRA = ()` in `tools/gate.sh`). The tests of the
  crate's functions read only files under `tests/` (`tests/data/`, `tests/fixtures/`).
- Files left out with a `!` entry at the end of `include` (owner decision 2026-12-07: the package
  holds the tests of the crate's functions, not the tests of the repository):
  - `tests/doc_examples.rs`: reads `docs/metadata.toml`, `docs/guide/` and the `docs/*.md` link targets.
  - `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py` and reads `spec/`.
  - `tests/lint_standard.rs`: reads `.cargo/config.toml` and `tools/lint/`, and the
    `[workspace.lints]` table that cargo removes from the packed `Cargo.toml`.
  - `tests/sverif.rs`: `include_str!` of files in `go/`, `capi/`, `wasm/`, `python/`, `perl/`,
    `matlab/` and `excel-xll/`; cargo does not pack `capi/` and `wasm/` (nested packages).
- Trusted publishing, after the first publish by hand:
  1. crates.io, crate settings, Trusted Publishing: repository `ricemath/ricemath-fluid-channel-rust`,
     workflow `release.yml`, environment `crates-io`.
  2. GitHub: make the environment `crates-io` with required reviewers.
- Proof (step 7), run once: not yet run with the final `include` list. The session that wrote
  the `!` entries could not run `cargo`.
  - Earlier run, wider list: `cargo package --allow-dirty --offline` passed
    (`Packaged 121 files, 1.4MiB (295.2KiB compressed)`). `cargo test --offline` in the packed folder
    failed only in `tests/sverif.rs` (does not compile) and two tests of `tests/lint_standard.rs`.
    All other tests and the 44 doc tests passed. Both files are now left out.
  - Final list: write here the last line of `cargo package --allow-dirty --offline` and of
    `cargo test --offline` in a copy of `target/package/ricemath-fluid-channel-0.1.0/` outside the
    repository.
