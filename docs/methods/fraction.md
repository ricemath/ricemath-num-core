# Methods of the exact fraction (src/fraction.rs)

A `Fraction` is `num/den` with `num: i128`, `den: i128`, always reduced (gcd 1), `den > 0`, and zero
stored as `0/1`. No outside source is used: each rule is derived from the rules of fractions of
integers (`a/b + c/d = (ad + cb)/(bd)`, `(a/b)(c/d) = ac/(bd)`) and from the definition of the
greatest common divisor (gcd). Each operation that can leave the range gives `None`; nothing wraps and
nothing rounds, except `to_float`.

## Construction

`Fraction::new(num, den)` gives `None` when `den == 0`. Otherwise it takes the magnitudes, divides both by
their gcd (so the result is reduced), and sets the sign negative when exactly one of `num`, `den` is
negative. The reduced parts must fit: the numerator magnitude may be up to `2^127` (negative only), the
denominator up to `2^127 - 1`. Otherwise (for example denominator `i128::MIN`) the result is `None`.
Zero becomes `0/1`. `Fraction::from_int(n)` is `n/1`; it is always reduced and cannot fail.

## Accessors

`numer` and `denom` return the stored parts. `is_zero` is `num == 0`, `is_positive` is `num > 0` and
`is_integer` is `den == 1`. These are exact consequences of the reduced form; no calculation is made.

## Addition and subtraction

Let `g = gcd(b, d)`, `b' = b/g`, `d' = d/g`. Then `a/b + c/d = (a d' + c b')/(g b' d')`
(multiply the first fraction by `d'/d'` and the second by `b'/b'`; both have the denominator `g b' d'`).
The code uses 256-bit intermediates for `a d'` and `c b'`, adds them (or subtracts the smaller
magnitude from the larger when the signs differ; the sign of the larger one is kept), and gets the
sum `t`. If `t == 0` the result is `0/1`. Because `gcd(a d' + c b', b' d')` divides `g`, the code
computes `g2 = gcd(g, t mod g)`, divides `t` by `g2`, and builds the denominator `(b/g2) * d'`
with a checked multiply. This reduces without a 256-bit gcd. `None` is the result when the reduced
numerator does not fit 128 bits or the denominator overflows. `checked_sub(x, y)` is addition with the
sign of `y` flipped.

## Multiplication and division

`(a/b)(c/d)`: cross-reduce first. With `g1 = gcd(a, d)` and `g2 = gcd(c, b)`, the product is
`((a/g1)(c/g2)) / ((b/g2)(d/g1))`, which is already reduced because the inputs were. Both products use
checked multiplication; `None` on overflow. The sign is negative when the signs differ.
`checked_div(x, y)` is the product with `y` inverted (`d/c`); it gives `None` when `y` is zero.

## Negation and reciprocal

`checked_neg` flips the sign of the magnitude and rebuilds. It gives `None` only for `i128::MIN/1`,
whose negation `2^127` does not fit. `recip` swaps the magnitudes (the sign stays, as the sign of `1/x` is
the sign of `x`); it gives `None` for zero, or when the new denominator, which is the old numerator
magnitude, does not fit (`i128::MIN`).

## Integer power

`checked_powi(x, e)`: if `e < 0` the base is inverted first (`None` for zero base) and `|e|` is used.
Then it uses binary exponentiation of numerator and denominator (square the base, multiply the result
for each set bit of `|e|`), with checked multiplication. A power of a reduced fraction is reduced, since
`gcd(a, b) = 1` implies `gcd(a^k, b^k) = 1`. The sign is negative when the base is negative and `e` is odd.
`x^0` is `1/1` (also for `0`). The loop ends after at most 31 squarings. `None` on overflow.

## Conversion to a float

`to_float::<T>` rounds `n/d` to the nearest `p`-bit number, ties to even, where `p` is 24 for `f32` and 53
for `f64`. The helper scales `n/d` by a power of two `2^k` so that the integer quotient has `p` or `p + 1`
bits, divides with a 256-bit division, and rounds on the remainder: up if the remainder is more than half
the divisor, or equal to half and the quotient is odd. If the rounding carries to `2^p` the exponent grows by
one. The exponent of the leading bit must be at least `1 - bias` (normal range) and the rounded one at most `bias`
(`bias` is 127 or 1023); otherwise the result is `None`. Subnormal results and overflow therefore give `None`.
Zero gives `+0.0`. The bits are put together from sign, biased exponent and mantissa field of the
binary format of `T`.

## Conversion from a float

`from_float_exact::<T>` reads the bits of `x`: sign, exponent field, mantissa field. A field of all ones
(infinity, NaN) gives `None`. A normal number is `(2^(p-1) + m) * 2^(field - bias - (p-1))`; a subnormal
is `m * 2^(1 - bias - (p-1))`. For zero the result is `0/1`. With a non-negative exponent `e` the integer
`m << e` is the numerator (`None` if it does not fit); otherwise trailing zero bits of `m` are removed (at most `-e`)
and the denominator is the power of two `2^(-e)`, which must fit (`-e <= 126`), else `None`. The result is
exact, and reduced because the numerator is odd or the denominator is 1.
