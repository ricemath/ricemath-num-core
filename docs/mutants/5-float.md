Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

# Mutants of src/float.rs

The one mutant that the tests do not catch is an equivalent mutant: no test can tell it from the real
code, so this row adds no test. It is the same mutant as in `docs/mutants/2-float.md`,
`docs/mutants/3-float.md` and `docs/mutants/4-float.md`. The tests in `tests/mutants_1_float_dual.rs`
and `tests/float_bits.rs` already check the bits of `Float::from_usize`.

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs line 14 col 42 `Float::from_usize`, fold `(v << 8) \| u64::from(b)` | `\|` to `^` | The low 8 bits of `v << 8` are zero and `u64::from(b)` is below 256, so the operands share no set bit and `\|` and `^` give the same bits. |
