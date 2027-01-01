# C library

See [the C API page](../docs/c-api.md) for units, pointers and errors.

## Number types

The plain functions take `double`. The `_f32` forms take and return `float`;
for example, `rm_fluidchannel_parabola_top_width_f32(1, 1, &out, NULL)`
writes `2` to a `float out`.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input. For example, `rm_fluidchannel_parabola_top_width_ratio((rm_ratio){1,1},
(rm_ratio){1,1}, &out, NULL)` writes `2` to a `double out`.
A zero denominator is an error. Rounded forms refuse an integral ratio that
cannot be represented by `double`, including `9007199254740993/1`.

The `_i64` forms take `int64_t` inputs. For example,
`rm_fluidchannel_parabola_top_width_i64(1, 1, &out, NULL)` writes `2` to a
`double out`. An `int32_t` widens to this input type without loss.
These names matter because C silently converts an `int64_t` to `double`,
including values above 2^53, when the plain function is called.

The two exact forms, `shields_parameter` and `critical_shear_stress`, return
`rm_ratio` instead of `double`. For example, the `_i64` form of
`critical_shear_stress(1, 3, 1, 1, 1)` writes `{2,1}`. A numerator or denominator
that does not fit in `int64_t` is an error. Errors leave the output unchanged.

Section, reach and culvert inputs have matching `_ratio` and `_i64` structs;
only fields selected by the section or barrel code are converted.
The ratio and integer forms of `standard_step_profile` are absent: converting
its station arrays would need caller work storage. It retains its float forms.
Rust functions with no present C entry point have no C number forms. The full
list and the reason for each absence are in [the coverage table](../docs/c-number-forms.tsv).
All listed results follow the index: rounded results are `double`, exact results
are `rm_ratio`, and classification results remain integer codes.
