Implement the independent function and derivative fixtures for NUMCORE-1.
Read the repository plan and provenance before writing the generator.
Start with failing Rust coverage and integrity tests, then generate with the required oracle Python.
Run the focused Rust tests and the declared offline gate; preserve the task file scope.
- 2026-12-02T06:55:41Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-0c8b542eba3f4cef805aa1ee7a189e46.md, tests/function_fixtures.rs.
All four new Rust tests fail on the seed because the oracle fixture and manifest do not exist; implementing independent analytic partials and five-point differences next.
Generated the first fixture successfully; the focused run exposed a test selecting hypot(0,2) as undefined, now corrected. The gate reached Clippy and found two test-only style issues; correcting those and strengthening endpoint checks.
Strengthened derivative verification to relative 1e-20 (absolute at zero); the check exposed cancellation for cosine near zero, fixed by using a domain-safe absolute step for smooth functions. All four Rust tests and the full gate now pass, including the no_std target build.
Final: byte-identical regeneration verified; an in-memory incorrect sqrt partial was rejected by the independent difference. Delivered 494 generated rows, four passing Rust tests, unchanged offline checker, and GATE GREEN; implementation totals fewer than 400 lines.
