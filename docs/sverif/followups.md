KEY_TAIL: SVERIF-FIX-R3-1-DOC-STATEMENTS
TITLE: Numcore SVERIF fix R3 1: close the doc findings F5, F5b and F6
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5, F5b and F6 of docs/sverif/report.md (no ignored tests turn on). State per function the units and valid range, name the libm functions without a Scalar name in PLAN.md scope or Later, and correct the D2.8 statement to the direct libm call; no bit may change. Files it may change: src/scalar.rs, src/float.rs, src/dual.rs, PLAN.md, docs/sverif/dod.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public items of src/, when their docs are read, then each states units and a valid range.
2. Given PLAN.md, when it is read, then fmod, trunc, sincos and tgamma are named in scope or in Later.
3. Given D2.8 of dod.md, when it is read, then it matches the direct libm call of f32 erf, erfc and ln_gamma, and no f32 or f64 bit changed.

KEY_TAIL: SVERIF-FIX-R3-2-TEST-BOUNDS
TITLE: Numcore SVERIF fix R3 2: name the inline bounds and add branch-switch points
SIZE: m
DEPENDS_ON: none
TEXT: Findings F7 and F8 of docs/sverif/report.md (no ignored tests turn on). Replace the 14 inline ulp bounds in tests/*.rs by named constants with a reason, and add generator-made fixture points on each side of the branch switch of sin, exp_m1 and erfc. Files it may change: tests/sverif.rs, tests/*.rs, tools/oracle/, tests/fixtures/, tests/fixtures/MANIFEST, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/*.rs, when `grep -rnE "<= [0-9]+" tests/*.rs` runs, then no inline ulp bound is left.
2. Given tests/fixtures/functions.tsv, when it is read, then sin, exp_m1 and erfc each have a point on each side of a branch switch, made by the generator.
3. Given `cargo test --offline`, when it runs, then every test passes.
