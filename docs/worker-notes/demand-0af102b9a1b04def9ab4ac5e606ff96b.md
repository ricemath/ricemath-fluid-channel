Implement the part 2 Perl FFI loader, error objects, and table-driven hydraulic functions.
Read the plan, provenance, C header, and existing Perl distribution before editing.
Write failing Perl tests first, then implement records and wrappers and run the project gate.
Use only the authorized row paths and the explicit C-export/gate exceptions where required.
All required C exports and the POD gate fix already exist; use the gate's native Rust reference stream for bit comparisons without typed fixture values.
The new tests failed on the base as required. First implementation passes scalar bit checks; fixed C fixed-string NUL trimming and now checking lint and formatting.
Focused tests now exercise all 42 functions against Rust output plus C error status/field cases. Running the full gate and resolving strict Perl lint and size constraints.
All focused Perl assertions pass. Tightened error handling and table/record layout to satisfy lint and the row line budget; full gate continues in parallel.
Perl lint is clean. Added arity and input-hash checks to protect the C pointer boundary; investigating shutdown warnings seen only in the full Test2 replay.
The focused replay passes 2,935 assertions in about one second. The first full gate is still compiling Rust tests with the required two-job limit; no gate failure yet.
