# Release 0.1.0 checklist

## crates.io package

Gate step `crates.io package: file list and size` (in `tools/gate.sh`). Output line:

- not recorded yet: the gate could not run in this session (the temporary disk of the
  session was full). The line has the form `crates.io package: <files> files, archive <bytes> bytes`.
  `cargo package --list --allow-dirty --offline` lists 27 files.

Extra paths of the `include` list in `Cargo.toml` (`EXTRA` in the gate step), with the test that
reads each:

- `docs/compatibility.md`: `include_str!` in `tests/compatibility.rs`.
- `tools/check_fixtures.py`: run by `tests/function_fixtures.rs` (`fixture_hash_matches_manifest`).
- `tools/oracle/gen_functions.py`: hashed by `tools/check_fixtures.py`, which needs every generator
  source listed in `tests/fixtures/MANIFEST`.

Open point for the owner: `tests/compatibility.rs` (`package_contents_are_complete_and_private_free`)
accepts no path under `tests/` and not `CITATION.cff`. With the new `include` list it fails, and this
row may not change a file under `tests/`.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: open the crate `ricemath-core`, its settings, then Trusted Publishing. Add a GitHub
   publisher: repository `ricemath/ricemath-num-core-rust`, workflow `release.yml`, environment
   `crates-io`.
2. GitHub: in the repository settings, add the environment `crates-io` with required reviewers.
3. Push a tag `v<version>` equal to the version of `Cargo.toml`. The workflow publishes nothing for a
   version that is already on crates.io.

Proof (step 7, run once, not a gate step):

- `cargo package --allow-dirty --offline`: not run yet (temporary disk full).
- `cargo test --offline` in a copy of `package/ricemath-core-0.1.0/` outside the repository: not run
  yet. Expected to fail at `package_contents_are_complete_and_private_free` until the open point
  above is answered.
