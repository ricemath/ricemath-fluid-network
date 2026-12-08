# Releasing pyrmathfluidnetwork to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a `py-v*` tag is pushed.
It uses PyPI trusted publishing: no API token and no secret are stored in the repository.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first release. Its fields:

- PyPI project: `pyrmathfluidnetwork`
- Owner: `ricemath`
- Repository: `ricemath-fluid-network`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must match it exactly).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0`.
4. The `publish` job checks that the version equals the tag, checks the file names in `dist`, and uploads
   the wheels with `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust crate tag) does not start this workflow.
