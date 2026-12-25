# Methods of the dual number (src/dual.rs)

A `Dual<T, N>` holds a value `v` and `N` slopes `s_0 .. s_(N-1)`. Slope `i` is the partial derivative
of the value with respect to input `i`. `T` is `f32` or `f64`. No outside source is used: each rule
below is derived from the stated starting equations.

## Constructors

`Dual::new(v, [s_i])` stores the value and the slopes as given. No check is made and no rounding is done.
`Dual::constant(v)` calls `new(v, [0; N])`: a number that does not depend on any input has every slope 0.
`Dual::variable(v, i)` starts from `constant(v)` and sets slope `i` to 1, because the derivative of the
input `x_i` with respect to `x_i` is 1 and with respect to every other input is 0. It returns `None`
when `i >= N` (always the case for `N = 0`). The valid range is `0 <= i < N`. There is no other error.

## Accessors

`Dual::parts` returns the slope array and `Dual::value` returns the value, both unchanged. They
compute nothing, so the value has the bits of the same calculation on plain floats.

## Chain rule for one input

Starting equation: for `y = g(x)` with `x` a function of the inputs, `dy/dx_i = g'(x) * dx/dx_i`
(the chain rule of calculus). `Dual::chain(g, g')` returns value `g` and, for each slope `s_i`, the
slope `g' * s_i`. The code does this in one step for each slope: if `s_i` equals 0 it stays 0
(so an infinite or NaN `g'` does not turn an inactive slope into NaN); otherwise it is the product
`s_i * g'` in the precision of `T`. There is no loop with a stop rule and no error. The caller must give
`g` and `g'` at the value of `self`; the function does not check them.

## Chain rule for two inputs

Starting equation: for `z = h(a, b)`, `dz/dx_i = (dh/da) * da/dx_i + (dh/db) * db/dx_i` (the total
differential). `Dual::chain2(other, h, h_a, h_b)` returns value `h` and, for each slope index `i`,
with `a_i` the slope of `self` and `b_i` the slope of `other`:

1. if `a_i == 0`, the slope is `scale(b_i, h_b)`;
2. else if `b_i == 0`, the slope is `scale(a_i, h_a)`;
3. else it is `scale(a_i, h_a) + scale(b_i, h_b)`;

where `scale(p, f)` is 0 when `p == 0` and `p * f` otherwise. The zero tests skip inactive slopes so that
an infinite or NaN partial derivative of an unused input does not spoil the slope. There is no
iteration and no error. The caller must give `h`, `h_a` and `h_b` at the values of the two inputs.
