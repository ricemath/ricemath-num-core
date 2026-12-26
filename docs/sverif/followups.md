KEY_TAIL: SVERIF-FIX-R4-1-TOLERANCE-DECISION
TITLE: Numcore SVERIF fix R4 1: settle the tolerance findings F3 and F4
SIZE: m
DEPENDS_ON: none
TEXT: Findings F3 and F4 of docs/sverif/report.md (no ignored tests turn on). The dual derivative of erf and erfc and the RunningSummary mean and variance exceed the first ulp bound of dod.md D2.3 and D2.13. Name the measured bounds in dod.md as the statement, or improve the code without a bit change in f32 or f64 results of other functions. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given dod.md D2.3 and D2.13, when they are read, then they state the measured bounds of F3 and F4.
2. Given `cargo test --offline --test sverif`, when it runs, then every test passes and none is ignored.
3. Given report.md, when it is read, then F3 and F4 are closed with evidence and the last line is `SVERIF: A <date> <commit>` or names the open findings.
