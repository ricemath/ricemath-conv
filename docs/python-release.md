# Release pyrmathconv to PyPI

The workflow `.github/workflows/pypi-publish.yml` publishes the package when a tag `py-v<version>` is pushed.
Its job `build` calls `.github/workflows/wheels.yml`, which builds the wheels (that file only builds).
Its job `publish` uploads them to PyPI with trusted publishing (OIDC): no token and no secret is stored in
the repository. Nothing is uploaded by a commit or by a merge; only the pushed tag starts the publish job.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI for the project `pyrmathconv` before the first release, with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmathconv` |
| Owner | `ricemath` |
| Repository | `ricemath-conv` |
| Workflow | `pypi-publish.yml` |
| Environment | `pypi` |

## Release steps

1. Bump `version` in `python/pyproject.toml` (the publish job stops when it does not equal the tag version).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1` for version `0.1.1`.

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in the
root `Cargo.toml`, and the gate fails when they differ. The first PyPI release is 0.1.1 and its tag is
`py-v0.1.1`.
4. The workflow builds the wheels on Linux, macOS and Windows, checks that every file in `dist` is a
   `pyrmathconv-` distribution, and publishes them with `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust release) does not start this workflow. A manual run (`workflow_dispatch`) of
`wheels.yml` builds the wheels only; it never publishes.
