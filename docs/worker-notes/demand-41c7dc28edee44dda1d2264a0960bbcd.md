I will extend the existing Python factory to cover the requested GVF, step, uniform, and weir functions.
I will inspect the C exports and add missing exports using the repository generator when needed.
I will start with failing binding tests, capture Rust reference bits, and verify errors and both precisions.
I will run the Python checks and the project gate, keeping generated fixtures unchanged.
Added eight C exports and the generated profile array ABI; the first binding test run is in progress.
Initial tests failed for all 38 missing Python names as expected; bindings, stubs, and C smoke additions are now written.
Reference compilation hit shared /tmp capacity; retrying with TMPDIR under target/ and running focused Python tests.
All 97 Python tests passed in 0.95 seconds, including all valid reference rows in both precisions. The full gate is running.
