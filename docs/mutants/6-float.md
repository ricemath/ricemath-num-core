Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

# Mutants of src/float.rs

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs line 14 (`Float::from_usize`), col 42 | `\|` to `^` | `v << 8` has its low 8 bits zero and `u64::from(b)` has only the low 8 bits set, so `\|` and `^` give the same value. |

The tests in `tests/mutants_1_float_dual.rs` and `tests/float_bits.rs` already check the bits of `Float::from_usize`.
