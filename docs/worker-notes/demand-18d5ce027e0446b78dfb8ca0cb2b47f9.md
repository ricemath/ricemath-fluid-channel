Implement the assigned per-language lint entry point and move existing independent checks into it.
Keep library-dependent checks in their gate steps and preserve all lint options.
Add isolated Rust tests for selection, findings, and missing tools, including packaged-crate guards.
Run the focused tests and the complete lint entry point; the factory runs the full gate.
