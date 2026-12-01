# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-particles seed (gate, rules, licences) with lint
  standard v1.
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Section`
  (rectangle, trapezoid, triangle, circle) and the private bracketing solver.
- `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius`, `centroid_depth`,
  `froude_number` and `critical_depth`, with unit tests and the replay of every fixture row (f64
  and f32).
- Stub modules and specs for the other 20 functions; fixtures for all of them with an mpmath oracle,
  an independent mpmath route and numpy or scipy values; fixture, spec and lint checks in the gate.
