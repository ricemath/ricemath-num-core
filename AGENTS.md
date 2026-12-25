# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, API, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath for the oracle; no text source was read).
   To add a source: check its licence, then add a row to `PROVENANCE.md` first.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open
   source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM
   and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0.
   Trace each formula and number to a source that was read; a number from memory is not a source. A
   free paper gives us the formula, not the right to copy its text, tables or figures.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code. Only the works that rule 1 allows may be read.
3. No upstream code is ported. Write the Rust code new from the mathematics.
4. Dependencies of the library: `libm` only, with the requirement `"0.2.16"` (that is >=0.2.16, <0.3) and
   its default features (owner answer 2026-12-02). No other dependency, no dev-dependency, no feature and
   no other ricemath crate. Tests may call `libm`. A `libm` update in `Cargo.lock` needs its own row with a
   full bit comparison; never update it as a side effect.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Who uses this crate

The other ricemath crates use this crate as a second dependency beside `libm` (owner answer 2026-12-02, for
all crates). Until the first publish, each crate holds an exact checked copy in `vendor/generated/num-core/`
with a `SNAPSHOT` file, named by `[patch.crates-io]`, and an ordinary version requirement under the alias
`num_core`. Only the factory import step writes that copy. So:

1. Every file under `src/`, `Cargo.toml`, the licence files, `NOTICE`, `PROVENANCE.md`, `README.md` and
   `CHANGELOG.md` is copied into other repositories. Keep them free of private paths, hosts and secrets.
2. Each lint exception in `src/` also costs a line in each using crate's `tools/lint/baseline.txt`.
   Prefer code that needs none.
3. **The bit rule.** Every `f32` and `f64` result is the bits of its direct `libm` call or stated
   expression. A change of these bits breaks every using crate's fixtures: it needs the owner.

## 3. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by generator scripts in `tools/oracle/` (mpmath at 50 digits).
   Never type a fixture value. A route that checks a derivative must not use a dual number.
2. Only the row that makes a fixture changes it or its generator. If a fixture looks wrong, report it in
   the commit message. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds `<sha256> <rows> <path>` of each fixture file and each generator
   source (rows `-`). `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. The gate does not run a generator and needs no Python package.

## 4. Rows

1. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `todo!()`, no `unimplemented!()`, no allocation.
2. A row puts each new file in a folder (`src/`, `tests/`, `docs/`, `tools/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
3. Start with the failing test. A new test must fail without the code of its row.
4. The rows of `PLAN.md` are a chain. Each row names its files; change no other file.

## 5. Citation rule

A citation has a source, a locator and a `read` value (`direct`, `via` or `none`). Never write an
equation number, page, section, table, DOI or locator that you did not read; write `missing`.

A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
`docs/methods/`, or a line in `docs/missing-citations.txt`. `tools/bibliography.py --check` (in the gate)
checks this; `--write` makes the generated files. See `docs/bibliography/README.md`.

## 6. Lint standard v1

This crate follows lint standard v1 (`tools/lint/`); new code passes it, and no row weakens `tools/lint/`
or the lint tables.

1. The lint tables of `Cargo.toml`, `.cargo/config.toml` and the files of `tools/lint/` are fixed;
   `tools/lint/check_lints.py` (in the gate, with `--self-test`) checks them.
2. No `allow` lint attribute. Where a lint must be switched off, write
   `#[expect(<lint>, reason = "...")]` on the smallest item and add one to the count of that file in
   `tools/lint/baseline.txt`; say why in the commit message.
3. No `noqa` comment in Python. `ruff` runs with `tools/lint/ruff-baseline.toml` over `tools/` and
   `tests/`.
4. Each public function has the rustdoc sections that `tools/lint/check_fn_docs.py` asks for (Usage,
   Examples, See also; Errors for a `Result`). Trait methods are not counted.

## 7. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is always `no_std`. MSRV 1.85, edition 2024. All traits are sealed.
3. Rust tests prove every criterion. This repository has no Python tests; the pytest-bdd rule of other
   projects does not apply here.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo
   `--offline --locked` and needs only cargo and python3 (standard library); ruff is used when it is
   installed.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.

## 8. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, API of 0.1, rows, later work |
| `src/` | The traits, the dual number and their rules (made by the rows) |
| `tests/fixtures/` | Generated reference values and their MANIFEST (made by the rows) |
| `tools/oracle/` | The fixture generators (made by the rows) |
| `tools/lint/` | Lint standard v1: configuration files, baselines and checks |
| `docs/` | Compatibility notes (made by a row) |
