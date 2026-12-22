Read the repository plan and rules before making changes.
Inspect the retained provenance scope finding against the source history.
Preserve the platform workflows and fix only the review issue that remains.
Run focused checks and the declared project gate; record the results here.

Restored provenance to the pre-task base. C archive contracts pass. Fixed wheel header compatibility and completed the documented values and Python launch skips.

Wheel checker: 14 tests pass. Rust docs: 15 pass. Lint standard: 5 pass. Full gate is running after the header correction.

Verified provenance has no diff from the pre-task base and the publish job is unchanged. Missing-Python checks pass for docs and lint tests. The C archive check used an old binary; rebuild it before retrying.

Found that git show output was shortened by the command wrapper. Restored provenance with git cat-file instead; direct git diff now proves there is no base difference.

Full gate passed the workflow, documentation, formatting, Clippy and lint checks. Workspace tests are compiling. No changes to test assertions or to the wheel publish job were needed.

Rebuilt C archive tests: 4 pass. Missing-Python execution also passes with the required SKIP reason. The gate continues through cross-platform checks.

Gate passed the workspace tests and validation-report comparison, then proceeded to no_std and binding checks. All focused checks remain green.

Gate stopped at Go staticcheck because its default cache is read-only. Rerunning the unchanged gate with temporary XDG and golangci-lint cache directories under /tmp.

Gate rerun uses writable temporary caches. No repository gate or lint settings were changed.

Gate rerun passed Rust, C, WebAssembly and Python checks and reached Go static analysis with writable caches.

Go static analysis and tests pass with temporary caches. Gate continues through cross builds and the remaining binding checks.

Gate reached the WebAssembly package examples, where npm pack hit its read-only default cache. Rerunning with npm_config_cache under /tmp as well; no source fix is needed for these sandbox cache errors.

Final gate rerun is using writable Go and npm caches. Waiting for all language-binding checks to finish.

Gate has passed the Go cross builds. Source changes are complete; remaining checks are validation only.

WebAssembly package checks passed with the temporary npm cache. Gate moved to building and checking the Python bindings.

Gate found one Python workflow test tied to the removed maturin-action and old matrix layout. Updated only those obsolete assertions for the template module builds and named matrix rows; publish-safety assertions stay in place.

Updated workflow test passes in isolation. Full gate rerun is in progress after this final test compatibility change.

Final gate rerun continues after the focused Python workflow test passed. No additional source changes are planned.

Final gate passed Python and proceeded through Perl validation. No further failures have appeared.

Perl checks passed. Gate is running MATLAB/Octave fixture replay and the remaining integration checks.

MATLAB/Octave checks passed. Gate reached Excel XLL cross builds and static analysis.

COMPLETE: Full tools/gate.sh exited 0 and ended with GATE GREEN using temporary Go/npm caches. Final git diff confirms PROVENANCE.md matches the pre-task base; git diff --check passes. Workflow compatibility, documentation values and missing-Python skips are complete.
