# Publishing pyrmathfluidchannel to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing (OIDC): there is no token and no secret.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. Fields:

- PyPI project: `pyrmathfluidchannel`
- Owner: `ricemath`
- Repository: `ricemath-fluid-channel`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` to the new version (for example `0.1.1`).
2. Merge to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`).

The `publish` job checks that the tag matches the `version` in `python/pyproject.toml` and that
every file in `dist` is a `pyrmathfluidchannel-` wheel. It stops before the upload if either check fails.
The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its tag is
`py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).
The Rust tag `v*` does not start this workflow.
The gate (`tools/check_wheels_publish.mjs`) also fails when a workflow file names a macOS runner that GitHub retired.
