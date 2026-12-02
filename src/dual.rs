//! Copy dual numbers with a fixed number of first derivatives.
use crate::{BaseFloat, rules};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value and `N` first derivatives, with no ordering or allocation.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Dual<T, const N: usize> {
    value: T,
    parts: [T; N],
}

impl<T: BaseFloat, const N: usize> Dual<T, N> {
    /// Constructs a dual number with explicit derivative parts.
    /// # Usage
    /// Supply one part per independent variable.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::new(2.0_f64, [3.0]).parts(), &[3.0]);
    /// ```
    /// # See also
    /// [`Self::constant`], [`Self::variable`].
    #[must_use]
    pub const fn new(value: T, parts: [T; N]) -> Self {
        Self { value, parts }
    }
    /// Constructs a value with zero derivatives.
    /// # Usage
    /// Lift a constant into a dual calculation.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::<f32, 2>::constant(2.0).parts(), &[0.0, 0.0]);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub fn constant(value: T) -> Self {
        Self::new(value, [T::ZERO; N])
    }
    /// Seeds one derivative with one; returns `None` for an invalid index.
    /// # Usage
    /// Indices must lie in `0..N`, including when `N` is zero.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::<f64, 1>::variable(2.0, 0), Some(Dual::new(2.0, [1.0])));
    /// ```
    /// # See also
    /// [`Self::constant`].
    #[must_use]
    pub fn variable(value: T, index: usize) -> Option<Self> {
        let mut result = Self::constant(value);
        *result.parts.get_mut(index)? = T::ONE;
        Some(result)
    }
    /// Borrows the derivative array.
    /// # Usage
    /// Inspect derivatives in seed index order.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::new(1.0_f64, [2.0]).parts(), &[2.0]);
    /// ```
    /// # See also
    /// [`Self::value`].
    #[must_use]
    pub const fn parts(&self) -> &[T; N] {
        &self.parts
    }
    /// Extracts the underlying value.
    /// # Usage
    /// Read the plain result of a dual calculation.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::<f64, 0>::constant(2.0).value(), 2.0);
    /// ```
    /// # See also
    /// [`Self::parts`].
    #[must_use]
    pub const fn value(self) -> T {
        self.value
    }
    /// Applies a unary chain rule, preserving inactive parts.
    /// # Usage
    /// Supply the function value and its derivative at this value.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::new(2.0_f64, [1.0]).chain(4.0, 4.0).parts(), &[4.0]);
    /// ```
    /// # See also
    /// [`Self::chain2`].
    #[must_use]
    pub fn chain(self, value: T, derivative: T) -> Self {
        Self::new(value, self.parts.map(|p| rules::scale(p, derivative)))
    }
    /// Applies a binary chain rule, preserving inactive parts.
    /// # Usage
    /// Supply the result value and the left and right partial derivatives.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// let a = Dual::new(2.0_f64, [1.0]);
    /// assert_eq!(a.chain2(a, 4.0, 1.0, 1.0).parts(), &[2.0]);
    /// ```
    /// # See also
    /// [`Self::chain`].
    #[must_use]
    pub fn chain2(self, other: Self, value: T, left: T, right: T) -> Self {
        let mut parts = self.parts;
        for (part, other) in parts.iter_mut().zip(other.parts) {
            *part = rules::combine(*part, other, left, right);
        }
        Self::new(value, parts)
    }
}

impl<T: BaseFloat, const N: usize> Add for Dual<T, N> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        self.chain2(rhs, self.value + rhs.value, T::ONE, T::ONE)
    }
}
impl<T: BaseFloat, const N: usize> Sub for Dual<T, N> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self.chain2(rhs, self.value - rhs.value, T::ONE, -T::ONE)
    }
}
impl<T: BaseFloat, const N: usize> Mul for Dual<T, N> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        self.chain2(rhs, self.value * rhs.value, rhs.value, self.value)
    }
}
impl<T: BaseFloat, const N: usize> Div for Dual<T, N> {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        let value = self.value / rhs.value;
        self.chain2(rhs, value, T::ONE / rhs.value, -value / rhs.value)
    }
}
impl<T: BaseFloat, const N: usize> Neg for Dual<T, N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.value, self.parts.map(Neg::neg))
    }
}

impl<T: BaseFloat<Work = f64>, const N: usize> Dual<T, N> {
    fn to_work(self) -> Dual<f64, N> {
        Dual::new(self.value.to_work(), self.parts.map(T::to_work))
    }
    fn from_work(work: Dual<f64, N>) -> Self {
        Self::new(T::from_work(work.value), work.parts.map(T::from_work))
    }
}

// Pin both work conversion signatures before the Scalar implementation is added.
const _: fn(Dual<f32, 0>) -> Dual<f64, 0> = Dual::to_work;
const _: fn(Dual<f64, 0>) -> Dual<f32, 0> = Dual::from_work;
const _: fn(Dual<f64, 0>) -> Dual<f64, 0> = Dual::to_work;
const _: fn(Dual<f64, 0>) -> Dual<f64, 0> = Dual::from_work;

#[cfg(test)]
mod tests {
    use super::Dual;
    use crate::Scalar;

    fn polynomial<const N: usize>(x: Dual<f64, N>) -> Dual<f64, N> {
        x * x * Dual::constant(1.000_000_000_000_000_2)
            + x * Dual::constant(-2.0)
            + Dual::constant(1.0)
    }

    #[test]
    fn class_one_widens_value_and_derivatives_then_rounds_once() {
        let x = Dual::new(1.0_f32, [1.0, 0.25, -3.0]);
        let work = x.to_work();
        assert_eq!(work, Dual::new(f64::from(x.value), x.parts.map(f64::from)));
        let actual = Dual::<f32, 3>::from_work(polynomial(work));
        let a = 1.000_000_000_000_000_2;
        let b = -2.0;
        let v = f64::from(x.value);
        let value = v * v * a + v * b + 1.0;
        assert_eq!(actual.value.to_bits(), f32::from_work(value).to_bits());
        assert_ne!(actual.value, 0.0);
        assert!(actual.parts.iter().all(|part| *part != 0.0));
        for (part, seed) in actual.parts.iter().zip(x.parts) {
            let derivative =
                ((f64::from(seed) * v + f64::from(seed) * v) * a) + f64::from(seed) * b;
            assert_eq!(part.to_bits(), f32::from_work(derivative).to_bits());
        }
        let wide = Dual::new(1.5_f64, [f64::from_bits(1), -0.0]);
        let roundtrip = Dual::<f64, 2>::from_work(wide.to_work());
        assert_eq!(wide.value.to_bits(), roundtrip.value.to_bits());
        assert_eq!(
            wide.parts.map(f64::to_bits),
            roundtrip.parts.map(f64::to_bits)
        );
    }
}
