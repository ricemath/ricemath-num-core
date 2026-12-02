Implement the package and compatibility row after checking the repository plan.
Start with Rust acceptance tests, then add packaging checks and compatibility documentation.
Preserve numeric bits, dependency versions, and the existing public API.
Run the focused tests and declared gate; record unavailable platform checks explicitly.
Acceptance tests first failed because compatibility documentation was absent; adding the package allowlist, examples, precision rules and offline gate checks.
Focused tests exposed Cargo-generated VCS metadata in the package list; allow that generated metadata explicitly. Gate now compares both feature runs and builds fresh unpacked contents plus thumb examples.
All four focused compatibility tests pass. The gate hit a sandbox restriction on renice; retain the required nice invocation instead and continue full validation.
Both feature suites passed; cross-build table exposed libm sqrt(-infinity) NaN sign differences. Compare oracle NaNs by classification and retain exact direct-libm edge checks in each feature build; document the distinction.
Both suites and cross-feature comparison pass. README rustdoc exposed a newer Cargo artifact layout; derive dependency search paths from Cargo JSON instead of assuming debug/deps.
README doctest passed. Cargo strips the workspace from its normalized manifest, so exclude target from the source workspace to build the unpacked package independently; fresh package compilation now passes.
Finished: GATE GREEN; both feature suites, README doctest, fresh unpacked package build and actual thumb no_std library plus example compilation passed. Rust 1.85 was unavailable and explicitly skipped. Clarified README feature configuration for the documented NaN-sign distinction.
