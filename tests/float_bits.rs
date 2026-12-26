//! Bit comparisons against direct libm calls and stated expressions.
use ricemath_core::{BaseFloat, Float, Scalar};
macro_rules! bits {
    ($a:expr, $b:expr) => {
        assert_eq!($a.to_bits(), $b.to_bits())
    };
}
#[test]
fn work_conversion_is_exact_and_rounds_once() {
    for bits in [0, 1, 0x8000_0000, 0x3f80_0001, 0x7f7f_ffff, 0x7f80_0000] {
        let x = f32::from_bits(bits);
        assert_eq!(x.to_work().to_bits(), f64::from(x).to_bits());
        assert_eq!(f32::from_work(x.to_work()).to_bits(), bits);
        assert_eq!(f32::from_f64(f64::from(x)).to_bits(), bits);
    }
    let midpoint = 1.0 + f64::from(f32::EPSILON) * 0.5;
    assert_eq!(f32::from_work(midpoint).to_bits(), 1.0_f32.to_bits());
    bits!(
        f32::from_work(midpoint + f64::EPSILON),
        f32::from_bits(1.0_f32.to_bits() + 1)
    );
    for x in [0.0_f64, -0.0, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY] {
        assert_eq!(x.to_work().to_bits(), x.to_bits());
        assert_eq!(f64::from_work(x).to_bits(), x.to_bits());
    }
}
macro_rules! check_type {
    ($t:ident, $lg:ident, $frexp:ident, $ldexp:ident, $next:ident, $fma:ident,
     $($trait:ident::$method:ident => $lib:ident),*) => {{
        fn check_all() {
        let values: &[$t] = &[0.0, -0.0, 1.0, -1.0, 0.25, 2.5, $t::MIN_POSITIVE,
            $t::from_bits(1), $t::MAX, $t::INFINITY, $t::NEG_INFINITY, $t::NAN, -$t::NAN, $t::from_bits($t::NAN.to_bits() | 3)];
        for &x in values {
            $( { fn check(x: $t) { assert_eq!(<$t as $trait>::$method(x).to_bits(), libm::$lib(x).to_bits()); } check(x); } )*
            assert_eq!(Float::ln_gamma(x).to_bits(), libm::$lg(x).to_bits());
            let (v, e) = Float::frexp(x); let (want, exponent) = libm::$frexp(x);
            assert_eq!((v.to_bits(), e), (want.to_bits(), exponent));
            assert_eq!(Float::ldexp(x, -3).to_bits(), libm::$ldexp(x, -3).to_bits());
            assert_eq!(Float::next_up(x).to_bits(), libm::$next(x, $t::INFINITY).to_bits());
            assert_eq!(Float::next_down(x).to_bits(), libm::$next(x, $t::NEG_INFINITY).to_bits());
            assert_eq!(Float::mul_add(x, 1.25, -0.5).to_bits(), libm::$fma(x, 1.25, -0.5).to_bits());
            assert_eq!(<$t as Float>::from_bits_u64(x.to_bits_u64()).to_bits(), x.to_bits());
            assert_eq!(x.to_f64().to_bits(), f64::from(x).to_bits());
            assert_eq!(x.value().to_bits(), x.to_bits());
            assert_eq!(<$t as Scalar>::from_base(x).to_bits(), x.to_bits());
            assert_eq!(x.chain(2.5, $t::NAN).to_bits(), (<$t as Scalar>::from_f64(2.5)).to_bits());
            assert_eq!(x.chain2(x, x, 1.0, 1.0).to_bits(), x.to_bits());
            assert_eq!(BaseFloat::is_nan(x), x.is_nan());
            assert_eq!(BaseFloat::is_finite(x), x.is_finite());
            assert_eq!(BaseFloat::is_sign_negative(x), x.is_sign_negative());
        }
        } check_all();
    }};
}
#[test]
fn float_methods_have_the_exact_reference_bits() {
    binary_methods_have_the_exact_reference_bits();
    check_type!(f32, lgammaf, frexpf, ldexpf, nextafterf, fmaf,
        Scalar::abs => fabsf, Scalar::sqrt => sqrtf, Scalar::cbrt => cbrtf, Scalar::exp => expf, Scalar::exp_m1 => expm1f, Scalar::ln => logf, Scalar::ln_1p => log1pf, Scalar::log2 => log2f, Scalar::log10 => log10f, Scalar::sin => sinf, Scalar::cos => cosf, Scalar::tan => tanf, Scalar::asin => asinf, Scalar::acos => acosf, Scalar::atan => atanf, Scalar::sinh => sinhf, Scalar::cosh => coshf, Scalar::tanh => tanhf, Scalar::asinh => asinhf, Scalar::acosh => acoshf, Scalar::atanh => atanhf, Scalar::erf => erff, Scalar::erfc => erfcf, BaseFloat::floor => floorf, BaseFloat::ceil => ceilf, BaseFloat::round => roundf);
    check_type!(f64, lgamma, frexp, ldexp, nextafter, fma,
        Scalar::abs => fabs, Scalar::sqrt => sqrt, Scalar::cbrt => cbrt, Scalar::exp => exp, Scalar::exp_m1 => expm1, Scalar::ln => log, Scalar::ln_1p => log1p, Scalar::log2 => log2, Scalar::log10 => log10, Scalar::sin => sin, Scalar::cos => cos, Scalar::tan => tan, Scalar::asin => asin, Scalar::acos => acos, Scalar::atan => atan, Scalar::sinh => sinh, Scalar::cosh => cosh, Scalar::tanh => tanh, Scalar::asinh => asinh, Scalar::acosh => acosh, Scalar::atanh => atanh, Scalar::erf => erf, Scalar::erfc => erfc, BaseFloat::floor => floor, BaseFloat::ceil => ceil, BaseFloat::round => round);
}
macro_rules! binary_checks {
    ($t:ident, $atan:ident, $hypot:ident, $pow:ident, $sign:ident) => {{
        fn check() {
            let (inf, nan) = ($t::INFINITY, $t::from_bits($t::NAN.to_bits() | 3));
            for x in [0.0, -0.0, 1.25, -2.5, inf, -inf, nan] {
                for y in [0.0, -0.0, 0.5, -1.0, inf, nan, -nan] {
                    bits!(Scalar::atan2(x, y), libm::$atan(x, y));
                    bits!(Scalar::hypot(x, y), libm::$hypot(x, y));
                    bits!(Scalar::powf(x, y), libm::$pow(x, y));
                    bits!(BaseFloat::copysign(x, y), libm::$sign(x, y));
                    bits!(BaseFloat::min(x, y), (if x < y { x } else { y }));
                    bits!(BaseFloat::max(x, y), (if x > y { x } else { y }));
                }
            }
        }
        check();
    }};
}
fn binary_methods_have_the_exact_reference_bits() {
    binary_checks!(f32, atan2f, hypotf, powf, copysignf);
    binary_checks!(f64, atan2, hypot, pow, copysign);
}
#[test]
fn constants_are_correct_for_each_type() {
    macro_rules! constants {
        ($t:ident, $($c:ident),*) => {$(assert_eq!(<$t as BaseFloat>::$c.to_bits(), $t::$c.to_bits());)*};
    }
    macro_rules! math { ($t:ident; $($tr:ident::$c:ident),*) => {$(assert_eq!(<$t as $tr>::$c.to_bits(), core::$t::consts::$c.to_bits());)*}; }
    macro_rules! numbers {
        ($t:ident; $($c:ident => $v:expr),*) => {{ fn check() { $(bits!(<$t as Scalar>::$c, <$t as Scalar>::from_f64($v));)* } check(); }};
    }
    macro_rules! check {
        ($t:ident, $ldexp:ident, $max32:expr) => {{
            fn check() {
                for n in [0_u32, 1, 65535, 16777217, u32::MAX] {
                    bits!(
                        <$t as BaseFloat>::from_u32(n),
                        <$t as Scalar>::from_f64(f64::from(n))
                    );
                }
                // usize::MAX is 2^64 - 1 on 64-bit and 2^32 - 1 on 32-bit systems.
                // f32 rounds 2^32 - 1 up to 2^32; f64 holds 2^32 - 1 exactly.
                bits!(
                    <$t as Float>::from_usize(usize::MAX),
                    if usize::BITS == 64 {
                        libm::$ldexp(1.0, 64)
                    } else {
                        <$t as Scalar>::from_f64($max32)
                    }
                );
                #[cfg(target_pointer_width = "64")]
                bits!(
                    <$t as Float>::from_usize((1_usize << 40) + (1 << 16) + 1),
                    <$t as Scalar>::from_f64(1099511693313.0)
                );
                constants!($t, EPSILON, MAX, MIN_POSITIVE, NAN, INFINITY, NEG_INFINITY);
                assert_eq!(<$t as BaseFloat>::MANTISSA_DIGITS, $t::MANTISSA_DIGITS);
                numbers!($t; ZERO => 0.0, ONE => 1.0, TWO => 2.0, HALF => 0.5);
                math!($t; Scalar::PI, BaseFloat::TAU, BaseFloat::FRAC_PI_2, BaseFloat::LN_10);
            }
            check();
        }};
    }
    check!(f32, ldexpf, 4_294_967_296.0);
    check!(f64, ldexp, 4_294_967_295.0);
}
fn nan_sign_and_payload_edges() {
    // RISC-V always gives its one standard NaN, so there the sign and payload are not compared
    // (docs/compatibility.md). Elsewhere the exact bits stay.
    if cfg!(target_arch = "riscv64") {
        assert!(f32::from_f64(-f64::NAN).is_nan());
        assert!(f32::from_f64(f64::from_bits(0x7ff8_0000_2000_0000)).is_nan());
        assert!(f32::from_work(f64::from_bits(0x7ff8_0000_2000_0000)).is_nan());
    } else {
        assert!(f32::from_f64(-f64::NAN).is_sign_negative());
        // Quiet payload bit 41 of the f64 lands in f32 mantissa bit 12.
        assert_eq!(
            f32::from_f64(f64::from_bits(0x7ff8_0000_2000_0000)).to_bits(),
            0x7fc0_0001
        );
        assert_eq!(
            f32::from_work(f64::from_bits(0x7ff8_0000_2000_0000)).to_bits(),
            0x7fc0_0001
        );
    }
}
#[test]
fn f32_from_f64_rounds_ties_to_even_on_the_edges() {
    assert_eq!(f32::from_f64(0.0).to_bits(), 0.0_f32.to_bits());
    assert_eq!(f32::from_f64(-0.0).to_bits(), (-0.0_f32).to_bits());
    assert_eq!(
        f32::from_f64(f64::INFINITY).to_bits(),
        f32::INFINITY.to_bits()
    );
    assert_eq!(
        f32::from_f64(f64::NEG_INFINITY).to_bits(),
        f32::NEG_INFINITY.to_bits()
    );
    assert_eq!(
        f32::from_f64(f64::from(f32::MAX) * 2.0).to_bits(),
        f32::INFINITY.to_bits()
    );
    assert_eq!(f32::from_f64(f64::from_bits(1)).to_bits(), 0);
    assert_eq!(
        f32::from_f64(-f64::from_bits(1)).to_bits(),
        (-0.0_f32).to_bits()
    );
    assert!(f32::from_f64(f64::NAN).is_nan());
    nan_sign_and_payload_edges();
    let max = f64::from(f32::MAX);
    let mid = max + libm::ldexp(1.0, 103);
    assert_eq!(f32::from_f64(mid).to_bits(), f32::INFINITY.to_bits());
    assert_eq!(
        f32::from_f64(mid - libm::ldexp(1.0, 75)).to_bits(),
        f32::MAX.to_bits()
    );
    let tiny = libm::ldexp(1.0, -150);
    assert_eq!(f32::from_f64(tiny).to_bits(), 0);
    assert_eq!(f32::from_f64(tiny + libm::ldexp(1.0, -202)).to_bits(), 1);
    for bits in [
        0,
        1,
        0x007f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0x7f80_0000,
        0x7fc0_0000,
    ] {
        let x = f32::from_bits(bits);
        assert_eq!(f32::from_f64(f64::from(x)).to_bits(), bits);
        let y = f32::from_bits(bits | 0x8000_0000);
        let got = f32::from_f64(f64::from(y));
        // On riscv64 a calculated NaN is always the positive standard NaN: check only that it is NaN.
        if cfg!(target_arch = "riscv64") && y.is_nan() {
            assert!(got.is_nan());
        } else {
            assert_eq!(got.to_bits(), y.to_bits());
        }
    }
}
