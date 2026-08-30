# Security policy

## Reporting a vulnerability

If this repository is hosted on GitHub, use the repository's private
vulnerability-reporting or security-advisory facility. Do not open a public
issue containing an unpatched exploit, credential, or sensitive device data.
If private reporting is not enabled, contact the repository owner privately
before public disclosure.

Include the affected revision, example or workflow, reproduction conditions,
impact, and any proposed mitigation. Hardware findings should also identify
the board revision and MCU marking.

## Supported code

Security fixes target the current `main` branch and the committed lockfile.
Generated binaries are not releases unless they are explicitly published and
identified by a source commit.

## Build and CI trust boundary

The dependency policy and retained external tools are documented in
[`docs/DEPENDENCY_POLICY.md`](docs/DEPENDENCY_POLICY.md). In particular:

- workflows have read-only `GITHUB_TOKEN` access and do not persist checkout
  credentials;
- third-party actions are not referenced by mutable branches or tags;
- pull requests use the unprivileged `pull_request` event, never
  `pull_request_target`;
- Cargo resolution is locked; and
- no deployment credentials or repository secrets are required to build or
  test the firmware.

Treat changes to `.github/workflows`, `Cargo.toml`, `Cargo.lock`, `build.rs`,
`link.x`, `memory.x`, and `compat/` as security-sensitive review items.
