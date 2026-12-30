# Repository basics

- Releases: the crate file and the C archives come with a parts list (SBOM) and a build proof when the repository is public. The C archives carry a pkg-config file. A check for a compatible version runs before the crate is published.
- Python: a test checks that the import of the package keeps the GIL state, and that a free-threaded Python keeps it off.
- Packages: the Fortran and R packages have the version of the crate.
