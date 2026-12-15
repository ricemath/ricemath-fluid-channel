Implement the ARM64 NEON batch kernels using the existing scalar operation order.
Read the repository rules and existing SIMD dispatch before changing code.
Add focused bit equality tests and required ARM64 gate prerequisites.
Run focused tests and the project gate, and record any unavailable checks.
The inherited NEON implementation is present. Added failing ARM64 prerequisite tests; the existing gate mocks do not include ARM64 tools. Keep that protected test unchanged and isolate the new required checks after general checks.
