KEY_TAIL: SVERIF-FIX-R2-1-SKIPPED-STATEMENTS
TITLE: Numcore SVERIF fix R2 1: check the statements that are still SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (no ignored tests turn on). Check the statements of the table that are still SKIPPED, in the order of the table, with tests in tests/sverif.rs, commands, or citations that were read; use `~/.venvs/sverif/bin/python -I` when `python3 -I -c 'import mpmath'` fails. Mark each statement yes, no or SKIPPED with a tool reason, and write the findings. Files it may change: docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the table of docs/sverif/report.md, when it is read, then no statement of D1 to D4 is SKIPPED without a tool reason.
2. Given each checked statement, when its row is read, then it names a test, a command with its output, or a path:line fact.
3. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.

KEY_TAIL: SVERIF-FIX-R2-2-TOLERANCE-FINDINGS
TITLE: Numcore SVERIF fix R2 2: close the tolerance findings F3 and F4
SIZE: m
DEPENDS_ON: none
TEXT: Findings F3 and F4 of docs/sverif/report.md (no ignored tests turn on). The erf and erfc dual derivative, the cosh and sinh identity, the inverse round trips and the RunningSummary mean and variance are checked with wider bounds than dod.md D2.3, D4.2, D4.5 and D2.13 ask. For each one, name the bound as a constant with its reason, or write the finding to the owner with the measured ulp. Do not change code in src/. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each tolerance of F3 and F4, when tests/sverif.rs is read, then it is a named constant with a reason.
2. Given the report, when F3 and F4 are read, then each is closed with evidence or open with its grade.
