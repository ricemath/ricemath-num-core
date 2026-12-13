Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/float.rs:14`, `Float::from_usize` | `(v << 8) \| u64::from(b)` to `(v << 8) ^ u64::from(b)` | The left shift clears the low eight bits and `b` is a byte whose conversion to `u64` sets no higher bits, so the operands have no overlapping set bits and OR equals XOR for every fold step. |

The reconstructed integer is identical for every `usize` input, so the subsequent
rounding and result bits for both `f32` and `f64` are identical; no distinguishing
regression test exists for this mutation.

Both verification runs with cargo-mutants 27.1.0 reported 41 mutants tested:
39 caught, 1 unviable, and only the equivalent mutation above missed, with no
timeouts (exit status 2 because a mutant was missed).
Existing conversion coverage is in `tests/mutants_1_float_dual.rs` and
`tests/float_bits.rs`.
