# Provenance

Sources that may be read or run for this crate. Add a row before you use a new source.

| Source | Licence | Use | Read |
|---|---|---|---|
| mpmath (Python package) | BSD-3-Clause | Oracle values and derivatives at 50 digits, called by the generators in `tools/oracle/` | Called only; source not read |
| libm (Rust crate) 0.2.16 | MIT OR Apache-2.0 | The only dependency: every transcendental function | Called only |
| Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and Products. Technometrics 4(3), 419-420 | not checked | Cited in `src/bulk.rs` for the one-value update of mean and sum of squares | Read: none. Locator: missing |
| Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983). Algorithms for Computing the Sample Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247 | not checked | Cited in `src/bulk.rs` for the pairwise merge of two parts | Read: none. Locator: missing |

No paper or book was read for the seed. The derivative rules are standard calculus.

The `measured` types follow the public type list given in the task text by the owner. No other repository file was read.
