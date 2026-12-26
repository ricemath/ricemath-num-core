KEY_TAIL: SVERIF-FIX-1-DOC-STATEMENTS
TITLE: Numcore SVERIF fix 1: bring PLAN.md, the lib docs and PROVENANCE.md in line with the code
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (no ignored tests turn on). Update the doc text only: PLAN.md names the types of src/measured.rs and says which error types exist; the sentence of src/lib.rs that says `planned` says that the traits are available (comment text only, no code line); PROVENANCE.md or the bibliography gets a row for Welford (1962) and Chan, Golub and LeVeque (1983) with a `read` value and no invented locator; docs/sverif/dod.md D1.4 says 26 functions. Files it may change: PLAN.md, src/lib.rs (doc comment lines), PROVENANCE.md, docs/. Limits: no f32 or f64 bit may change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when it is searched for each public type of src/measured.rs, then each name is found.
2. Given src/lib.rs, when its head doc is read, then no sentence says that a trait or the dual number is planned.
3. Given PROVENANCE.md, when it is searched for Welford and Chan, then each has a row with a read value.

KEY_TAIL: SVERIF-FIX-2-UNCHECKED-STATEMENTS
TITLE: Numcore SVERIF fix 2: check the statements that SVERIF-2 marked SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (no ignored tests turn on). Add tests in tests/sverif.rs for the SKIPPED statements of the report: dual derivative points (D2.3 to D2.7) from fresh mpmath points of tools/sverif/fresh_points.py, regime change points (D3.5), the properties of D4.1 to D4.10, and the mpmath summary points (D2.13). Update the table of docs/sverif/report.md. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given fresh mpmath derivative points, when each Dual function is run, then each derivative is within 4 ulp of the oracle.
2. Given 1000 points in [-100, 100], when sin^2 + cos^2 is computed, then it is 1 within 2 ulp.
3. Given the report, when it is read, then no statement of D2 to D4 is SKIPPED without a tool reason.
