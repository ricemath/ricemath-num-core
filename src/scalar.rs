//! Sealed arithmetic and base floating-point bounds.
use core::{
    fmt::{Debug, Display},
    ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign},
};

pub(crate) mod sealed {
    pub trait Sealed {}
}
macro_rules! constants {
    ($($name:ident: $t:ty),* $(,)?) => {$(#[doc = concat!("The `", stringify!($name), "` floating-point constant at this type's precision.")] const $name: $t;)*};
}
macro_rules! methods {
    ($($name:ident),*) => {$(#[doc = concat!("Computes `", stringify!($name), "` in this type's precision.")] #[must_use] fn $name(self) -> Self;)*};
}
/// Arithmetic and elementary functions of supported scalar types.
///
/// Outside types cannot implement this sealed trait.
/// ```compile_fail
/// struct Outside;
/// impl ricemath_core::Scalar for Outside {}
/// ```
pub trait Scalar:
    sealed::Sealed
    + Copy
    + Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// Underlying value type.
    type Base: BaseFloat;
    /// Working precision used by iterative algorithms.
    type Work: Scalar<Base = f64, Work = Self::Work>;
    constants!(ZERO: Self, ONE: Self, TWO: Self, HALF: Self, PI: Self);
    /// Converts with rounding; cannot restore digits lost in an f64 constant.
    fn from_f64(x: f64) -> Self;
    /// Lifts a base value, with zero derivatives.
    fn from_base(x: Self::Base) -> Self;
    /// Extracts the underlying value.
    fn value(self) -> Self::Base;
    /// Converts to working precision; exact for f32/f64, but later types may round.
    fn to_work(self) -> Self::Work;
    /// Converts from working precision, rounding once for f32/f64.
    fn from_work(x: Self::Work) -> Self;
    /// Applies a unary chain rule with the supplied value and derivative.
    #[must_use]
    fn chain(self, value: Self::Base, derivative: Self::Base) -> Self;
    /// Applies a binary chain rule with the supplied value and partial derivatives.
    #[must_use]
    fn chain2(self, other: Self, value: Self::Base, left: Self::Base, right: Self::Base) -> Self;
    methods!(
        abs, sqrt, cbrt, exp, exp_m1, ln, ln_1p, log2, log10, sin, cos, tan, asin, acos, atan,
        sinh, cosh, tanh, asinh, acosh, atanh, erf, erfc
    );
    /// Two-argument arctangent, with self as the ordinate.
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// Euclidean norm of two values.
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// Raises self to a real power.
    #[must_use]
    fn powf(self, other: Self) -> Self;
}
/// Ordered base values and floating-point facts; permits future higher precision.
pub trait BaseFloat:
    Scalar<Base = Self> + Display + Default + PartialOrd + From<u16> + AddAssign + SubAssign + MulAssign
{
    constants!(EPSILON: Self, MAX: Self, MIN_POSITIVE: Self, MANTISSA_DIGITS: u32,
        NAN: Self, INFINITY: Self, NEG_INFINITY: Self, TAU: Self, FRAC_PI_2: Self, LN_10: Self);
    /// Converts an unsigned integer, with rounding if needed.
    fn from_u32(x: u32) -> Self;
    /// Reports a NaN value.
    fn is_nan(self) -> bool;
    /// Reports a finite value.
    fn is_finite(self) -> bool;
    /// Reports the sign bit, including zeros and NaNs.
    fn is_sign_negative(self) -> bool;
    /// Copies the sign of other onto self.
    #[must_use]
    fn copysign(self, other: Self) -> Self;
    methods!(floor, ceil, round);
    /// Returns self if self < other, otherwise other (including unordered values).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// Returns self if self > other, otherwise other (including unordered values).
    #[must_use]
    fn max(self, other: Self) -> Self;
}
/// Scalars whose base type will never be more precise than f64.
///
/// A base bound alone does not promise membership.
/// ```compile_fail
/// use ricemath_core::{BaseFloat, Real};
/// fn real<T: Real>(_: T) {}
/// fn base<T: BaseFloat>(x: T) { real(x); }
/// ```
/// ```
/// use ricemath_core::{Float, Real};
/// fn real<T: Real>(_: T) {}
/// fn float<T: Float>(x: T) { real(x); }
/// float(1.0_f32);
/// ```
pub trait Real: Scalar {}

#[cfg(test)]
mod tests {
    use super::{BaseFloat, Scalar, sealed};
    use core::{fmt, ops::*};
    // A base-only stand-in proves that the bounds do not require Real or Float.
    #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
    struct Future;
    impl sealed::Sealed for Future {}
    impl fmt::Display for Future {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("future")
        }
    }
    impl From<u16> for Future {
        fn from(_: u16) -> Self {
            Self
        }
    }
    macro_rules! arithmetic {
        ($($op:ident, $method:ident, $assign:ident, $set:ident);*) => {$(
            impl $op for Future { type Output = Self; fn $method(self, _: Self) -> Self { self } }
            impl $assign for Future { fn $set(&mut self, _: Self) {} }
        )*};
    }
    arithmetic!(Add, add, AddAssign, add_assign; Sub, sub, SubAssign, sub_assign; Mul, mul, MulAssign, mul_assign);
    impl Div for Future {
        type Output = Self;
        fn div(self, _: Self) -> Self {
            self
        }
    }
    impl Neg for Future {
        type Output = Self;
        fn neg(self) -> Self {
            self
        }
    }
    macro_rules! unary {
        ($($name:ident),*) => {$(fn $name(self) -> Self { self })*};
    }
    macro_rules! facts { ($($name:ident),*) => {$(const $name: Self = Self;)*}; }
    macro_rules! stub {
        ($($name:ident($($args:tt)*) -> $out:ty => $value:expr);* $(;)?) => {$(fn $name($($args)*) -> $out { $value })*};
    }
    impl Scalar for Future {
        type Base = Self;
        type Work = f64;
        facts!(ZERO, ONE, TWO, HALF, PI);
        stub!(from_f64(_: f64) -> Self => Self; from_base(x: Self) -> Self => x;
            value(self) -> Self => self; to_work(self) -> f64 => 0.0;
            from_work(_: f64) -> Self => Self;
            chain(self, value: Self, _: Self) -> Self => value;
            chain2(self, _: Self, value: Self, _: Self, _: Self) -> Self => value;
            atan2(self, _: Self) -> Self => self; hypot(self, _: Self) -> Self => self;
            powf(self, _: Self) -> Self => self);
        unary!(
            abs, sqrt, cbrt, exp, exp_m1, ln, ln_1p, log2, log10, sin, cos, tan, asin, acos, atan,
            sinh, cosh, tanh, asinh, acosh, atanh, erf, erfc
        );
    }
    impl BaseFloat for Future {
        facts!(
            EPSILON,
            MAX,
            MIN_POSITIVE,
            NAN,
            INFINITY,
            NEG_INFINITY,
            TAU,
            FRAC_PI_2,
            LN_10
        );
        const MANTISSA_DIGITS: u32 = 128;
        stub!(from_u32(_: u32) -> Self => Self; is_nan(self) -> bool => false;
            is_finite(self) -> bool => true; is_sign_negative(self) -> bool => false;
            copysign(self, _: Self) -> Self => self; min(self, _: Self) -> Self => self;
            max(self, _: Self) -> Self => self);
        unary!(floor, ceil, round);
    }
    #[test]
    fn base_bounds_accept_a_future_precision_type() {
        fn base<T: BaseFloat>(x: T) -> T {
            T::from_base(x.value())
        }
        assert_eq!(base(Future), Future);
        assert_eq!(<Future as BaseFloat>::MANTISSA_DIGITS, 128);
    }
}
