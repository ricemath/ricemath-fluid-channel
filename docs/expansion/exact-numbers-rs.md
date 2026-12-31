# Exact numbers in the Rust sources

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number that a standard
defines, a mathematical constant. It is rounded to the float type one time only.

## Rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts`, or it is one constant with 17 significant digits and its
  exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## Marks

- `// cited: <source>` on the line, or `// cited-begin: <source>` ... `// cited-end`: rule g.
- `// exact-ok: <reason>` on the line: a tolerance or a limit of an algorithm, never a number of a formula.
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: a table of constants of rule e; the reason gives the formula.

A mark with no text after the colon stops the check. A decimal literal whose value is an integer or has a power of two as
denominator (`2.0`, `0.125`, `1e3`) needs no mark. Code after a line `#[cfg(test)]` is not read.

## Scope

`tools/exact_scope.txt` names 19 hand-written files. Files that the check refuses stay out (to correct in a later task),
with the number of refused literals:

- src/section.rs (25)
- src/weir.rs (5)
- src/uncertain.rs (4)
- src/normal.rs (2)
- src/shapes.rs (2)
- src/critical.rs (1)
- src/uncertain_sediment.rs (1)
