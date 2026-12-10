# Changelog

This file follows the form of https://keepachangelog.com/en/1.1.0/.
Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

### Added

- First Go release.
- A port of the 40 functions of the Rust crate: section geometry, Manning and Chezy discharge, normal and critical depth, specific energy, gradually varied flow, the hydraulic jump, culverts and weirs.
- The types `Section`, `Barrel`, `Culvert`, `Reach` and `Profile`.
- The error types `InvalidInputError`, `OutOfRangeError`, `NoValueError` and `NoConvergenceError`, with sentinels.
