Implement the eleven requested C wrappers using the existing core functions and error-detail helpers.
Read the repository rules and existing boundary before writing tests that fail on the base.
Keep implementation changes in capi/src/lib.rs; preserve generated fixtures and core mathematics.
Verify both float widths, error positions, pointer handling and layouts, then run tools/gate.sh.
