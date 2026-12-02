//! Sealed arithmetic and base floating-point bounds.
use core::{
    fmt::{Debug, Display},
    ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign},
};

pub(crate) mod sealed {
    pub trait Sealed {}
}
macro_rules! methods {
    ($($name:ident),*) => {$(#[doc = concat!("Computes `", stringify!($name), "` in this type's precision.")] fn $name(self) -> Self;)*};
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
    /// Zero.
    const ZERO: Self;
    /// One.
    const ONE: Self;
    /// Two.
    const TWO: Self;
    /// One half.
    const HALF: Self;
    /// Pi at this type's precision.
    const PI: Self;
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
    fn chain(self, value: Self::Base, derivative: Self::Base) -> Self;
    /// Applies a binary chain rule with the supplied value and partial derivatives.
    fn chain2(self, other: Self, value: Self::Base, left: Self::Base, right: Self::Base) -> Self;
    methods!(
        abs, sqrt, cbrt, exp, exp_m1, ln, ln_1p, log2, log10, sin, cos, tan, asin, acos, atan,
        sinh, cosh, tanh, asinh, acosh, atanh, erf, erfc
    );
    /// Two-argument arctangent, with self as the ordinate.
    fn atan2(self, other: Self) -> Self;
    /// Euclidean norm of two values.
    fn hypot(self, other: Self) -> Self;
    /// Raises self to a real power.
    fn powf(self, other: Self) -> Self;
}
/// Ordered base values and floating-point facts; permits future higher precision.
pub trait BaseFloat:
    Scalar<Base = Self> + Display + Default + PartialOrd + From<u16> + AddAssign + SubAssign + MulAssign
{
    /// Distance from one to the next representable value.
    const EPSILON: Self;
    /// Largest finite value.
    const MAX: Self;
    /// Smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// Number of significand bits.
    const MANTISSA_DIGITS: u32;
    /// Not a number.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// Negative infinity.
    const NEG_INFINITY: Self;
    /// Twice pi.
    const TAU: Self;
    /// Pi divided by two.
    const FRAC_PI_2: Self;
    /// Natural logarithm of ten.
    const LN_10: Self;
    /// Converts an unsigned integer, with rounding if needed.
    fn from_u32(x: u32) -> Self;
    /// Reports a NaN value.
    fn is_nan(self) -> bool;
    /// Reports a finite value.
    fn is_finite(self) -> bool;
    /// Reports the sign bit, including zeros and NaNs.
    fn is_sign_negative(self) -> bool;
    /// Copies the sign of other onto self.
    fn copysign(self, other: Self) -> Self;
    methods!(floor, ceil, round);
    /// Returns self if self < other, otherwise other (including unordered values).
    fn min(self, other: Self) -> Self;
    /// Returns self if self > other, otherwise other (including unordered values).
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
