I will inspect the existing gate scope selector and its regression tests.
I will implement the packet's language, Rust-test, documentation and unknown-file rules.
I will keep merge-gate behavior unchanged and run only focused tests and checks.
The referenced upstream model will be used only if an approved offline copy exists.
Inspected the selector: tests-only and language gate/lint files currently fall back to the whole gate; documentation-only changes also fall back. Next I will add failing regressions for these cases.
Added regression cases before implementation; the baseline self-test is running. Implemented ownership for Rust tests, language gate/lint helpers, neutral text, and transitive NEEDS; added shell-validation caching to keep self-tests fast.
