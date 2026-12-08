# Release pyrmathconv to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing (OIDC): no token and no secret is stored in the
repository. Nothing is uploaded by a commit or by a merge; only the pushed tag starts the publish job.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI for the project `pyrmathconv` before the first release, with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmathconv` |
| Owner | `ricemath` |
| Repository | `ricemath-conv` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

## Release steps

1. Bump `version` in `python/pyproject.toml` (the publish job stops when it does not equal the tag version).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.0` for version `0.1.0`.
4. The workflow builds the wheels on Linux, macOS and Windows, checks that every file in `dist` is a
   `pyrmathconv-` distribution, and publishes them with `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust release) does not start this workflow. A manual run (`workflow_dispatch`) builds the
wheels only; the publish job runs only for a `py-v*` tag.
