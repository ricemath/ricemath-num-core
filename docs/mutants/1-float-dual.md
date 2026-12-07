Mutants not caught before this row: 12; killed by this row: 11; equivalent: 1.

# Mutants of src/float.rs and src/dual.rs

Tests are in `tests/mutants_1_float_dual.rs`. They check the bits of `Float::from_usize` at the rounding
boundaries of f32 (2^24, 2^25) and f64 (2^53, 2^54), `Scalar::value` of a `Dual`, and the
exponent derivative of `Dual::powf` at a zero base.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/dual.rs `<impl Scalar for Dual>::value` | body to `Default::default()` | `scalar_value_returns_the_value_of_the_dual` |
| src/dual.rs `<impl Scalar for Dual>::powf`, `x > 0.0` | `>` to `>=` | `powf_exponent_derivative_at_zero_base_is_nan` |
| src/float.rs `Float::from_usize`, `n & mask` | `&` to `^` | `from_usize_f32_exact_values_with_dropped_zero_bits_stay` |
| src/float.rs `Float::from_usize`, `n & mask` | `&` to `\|` | `from_usize_f32_exact_values_with_dropped_zero_bits_stay` |
| src/float.rs `Float::from_usize`, `1 << (shift - 1)` | `<<` to `>>` | `from_usize_f32_tail_below_half_rounds_down` |
| src/float.rs `Float::from_usize`, `tail > half` | `>` to `>=` | `from_usize_f32_tie_with_even_significand_stays` |
| src/float.rs `Float::from_usize`, `tail == half` | `==` to `!=` | `from_usize_f32_tail_below_half_rounds_down` |
| src/float.rs `Float::from_usize`, `&&` | `&&` to `\|\|` | `from_usize_f32_tie_with_even_significand_stays` |
| src/float.rs `Float::from_usize`, `significand & 1` | `&` to `^` | `from_usize_f32_tie_with_even_significand_stays` |
| src/float.rs `Float::from_usize`, `significand & 1` | `&` to `\|` | `from_usize_f32_tie_with_even_significand_stays` |
| src/float.rs `Float::from_usize`, `significand & 1 != 0` | `!=` to `==` | `from_usize_f32_tie_with_odd_significand_rounds_up` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs `Float::from_usize`, fold `(v << 8) \| u64::from(b)` | `\|` to `^` | The low 8 bits of `v << 8` are zero and `u64::from(b)` is below 256, so `\|` and `^` give the same bits. |
