I will compare fraction's wide arithmetic needs with the existing private Blood module and native tests.
I will reuse sufficient implementation and add only missing arithmetic or boundary coverage.
I will run focused offline native checks, preserving fixtures, APIs, the plan and the Blood gate step.
The whole gate is reserved for merge checks by the session instructions.
Initial inspection found no wide module; native boundary tests now specify the missing private operations.
Added private two-word magnitudes and four-word intermediates; multiplication and division follow src/fraction.rs operation order.
The initial native tests failed on the absent helper names as intended. The mw-test wrapper rejected Rust paths with an unsupported --collect-only cargo argument; direct native commands are the fallback.
Three native cases passed in 1–11 ms. Fixed GCD parameter reassignment by copying read parameters to mutable locals; no compiler fault was found.
Added independent u64 division comparisons, all 128 bit positions, signed-range extrema and multiword product carry cases.
Found an importer contract conflict: tests/blood_gate.mjs removes only measured_tests.blood to expect zero tests, which fails whenever the required wide_tests.blood exists. The packet restricts edits to wide code/native tests/compiler documentation, so the Node contract needs an owner scope decision.
All 116 focused Rust importer tests passed. Fresh Blood execution passed all 17 tests; its lint required unconditional assertions in the native division comparison, now fixed. Initial replay checks lacked their gate environment/prepared workspace and will be rerun in gate order.
Lint standard, rustdoc, bibliography, fixture integrity and focused Rust importer tests pass. No root gen/page/coverage checks or joined-file generator are present in this checkout. Rechecking fresh Blood tests, lint and replay after the native test lint fix.
Fresh Blood check/test/lint/build and 1474-line bit replay all pass, including rejection of removed, duplicated and changed rows. Preparing fresh timing evidence and the explicit scope question for the incompatible Node contract.
The replay importer has a second incompatible contract at tests/blood_replay.mjs:134: it hard-codes 10 tests instead of accepting all 17. Wrote NEEDS_OWNER.json requesting permission for minimal changes to both Node contracts, because the packet explicitly limits edits to wide/native-test/compiler files.
