Resolve the in-progress base merge while retaining both branches' API additions.
Inspect repository scope and conflict stages, then reconcile generators before generated files.
Run focused binding checks and the repository gate; leave Git writes to the launcher.
Resolved duplicate exports around the branch C ABI; retained base scalar exports and MATLAB varargout wrappers. Next: focused Rust and C tests, then binding integration.
Focused C API and WebAssembly Rust tests passed (36 tests). Reconciled base C smoke calls and Perl FFI with integer profile output and size_t buffer ABI; MATLAB replay now records the integer-output binding gap.
