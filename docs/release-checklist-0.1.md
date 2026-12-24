# Release 0.1.0 checklist

## crates.io package

Gate step `crates.io package: file list and size` (in `tools/gate.sh`). Output line:

- `crates.io package: 16 files, archive 15820 bytes`

The `include` list of `Cargo.toml` is the list of the base (owner decision 2026-12-07, option 2).
The gate step allows the same paths as the test `package_contents_are_complete_and_private_free`
in `tests/compatibility.rs`: its root files, `src/**` and the extra path below. No path under
`tests/` or `examples/`, and not `CITATION.cff`.

Extra paths (`EXTRA` in the gate step), with the test that reads each:

- `docs/compatibility.md`: `include_str!` in `tests/compatibility.rs`.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: open the crate `ricemath-core`, its settings, then Trusted Publishing. Add a GitHub
   publisher: repository `ricemath/ricemath-num-core-rust`, workflow `release.yml`, environment
   `crates-io`.
2. GitHub: in the repository settings, add the environment `crates-io` with required reviewers.
3. Push a tag `v<version>` equal to the version of `Cargo.toml`. The workflow publishes nothing for a
   version that is already on crates.io.

What `.github/workflows/release.yml` does: the job `check` runs on a pushed `v*` tag and on a manual
start (`workflow_dispatch`). It fetches the locked dependencies, runs `cargo test --workspace --locked
--release`, checks that the tag is `v` plus the version of `Cargo.toml`, and runs `cargo package
--locked`. It does not run `tools/gate.sh`; the gate runs in CI (`ci.yml`). The job `publish-crate`
runs only for a pushed tag from the environment `crates-io` with `id-token: write`. It gets a
short-lived token through `rust-lang/crates-io-auth-action` and runs `cargo publish --locked`. No
stored token (no `secrets.` reference) is used. A manual start runs the check job only. If the version of `Cargo.toml` is already on crates.io, the job `publish-crate` gets no token and publishes nothing.

Proof (step 7, run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.04s``
- `cargo test --offline` in a copy of `package/ricemath-core-0.1.0/` in a temporary folder outside
  the repository (removed after the run): the unit tests (2 passed) and the doc tests (8 passed) of
  `src/` pass. Last line: `all doctests ran in 0.43s; merged doctests compilation took 0.33s`
