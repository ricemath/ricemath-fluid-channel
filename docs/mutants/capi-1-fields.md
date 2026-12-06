Previously not caught: 1; killed by this row: 1; equivalent: 0.

| Location | Mutation | Classification |
| --- | --- | --- |
| `capi/src/lib.rs:149` (`fields`) | delete match arm `"depths_len"` | Killed: `core_field_depths_maps_to_depths_len_position` needs the core name `depths` to map to the `depths_len` position. |

## Timeout

`capi/src/lib.rs:250` (`copy_text`), delete `!`: the loop `while !text.is_char_boundary(end)` becomes
`while text.is_char_boundary(end)`. Its only limit is the boundary test. For ASCII text the
condition stays true and `end.saturating_sub(1)` stops at 0, where index 0 is always a boundary, so the
mutated loop never ends. The real loop is bounded (`end` falls by 1 each pass to 0, a boundary). The
mutant is a hang, not an equivalent; no code change is made in this row. The existing
`text_copy` test in `capi/src/lib.rs` reaches it and the run is stopped by the timeout, so it is
counted as caught.
