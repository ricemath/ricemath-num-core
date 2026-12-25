//! Tests of `Fraction`: construction, exact arithmetic, order, float conversion and the const use.
use core::cmp::Ordering;
use ricemath_core::Fraction;

const THIRD: Option<Fraction> = Fraction::new(1, 3);
const MAX: i128 = i128::MAX;
const MIN: i128 = i128::MIN;

fn f(n: i128, d: i128) -> Fraction {
    Fraction::new(n, d).expect("fits")
}

#[test]
fn new_reduces_and_moves_the_sign() {
    let x = f(6, -4);
    assert_eq!((x.numer(), x.denom()), (-3, 2));
    assert!(Fraction::new(1, 0).is_none());
    assert!(Fraction::new(0, 0).is_none());
    let zero = f(0, -9);
    assert_eq!((zero.numer(), zero.denom()), (0, 1));
    assert_eq!(zero, Fraction::ZERO);
    assert_eq!(Fraction::default(), Fraction::ZERO);
    assert_eq!(f(MAX, MAX), Fraction::ONE);
    assert_eq!(f(MIN, MIN), Fraction::ONE);
    assert_eq!(f(MIN, 2), f(MIN / 2, 1));
    assert!(Fraction::new(1, MIN).is_none());
    assert!(Fraction::new(MIN, -1).is_none());
    assert_eq!(f(MAX, -1).numer(), -MAX);
}

#[test]
fn min_numerator_is_kept_and_neg_gives_none() {
    let m = Fraction::new(MIN, 1).expect("MIN fits");
    assert_eq!(m.numer(), MIN);
    assert_eq!(m, Fraction::from_int(MIN));
    assert!(m.checked_neg().is_none());
    assert!(m.recip().is_none());
    assert_eq!(f(MAX, 1).checked_neg(), Fraction::new(-MAX, 1));
    assert_eq!(Fraction::ZERO.checked_neg(), Some(Fraction::ZERO));
    assert_eq!(m.checked_div(m), Some(Fraction::ONE));
    assert_eq!(m.checked_add(Fraction::ONE), Fraction::new(MIN + 1, 1));
    assert!(m.checked_sub(Fraction::ONE).is_none());
    assert_eq!(m.checked_mul(Fraction::ONE), Some(m));
    assert_eq!(m.checked_mul(f(1, 2)), Fraction::new(MIN / 2, 1));
}

#[test]
fn predicates_and_conversions() {
    assert!(Fraction::ZERO.is_zero() && !Fraction::ZERO.is_positive());
    assert!(f(1, 3).is_positive() && !f(-1, 3).is_positive());
    assert!(f(6, 3).is_integer() && !f(1, 3).is_integer());
    assert_eq!(Fraction::from(-5_i64), Fraction::from_int(-5));
    assert_eq!(Fraction::from(i64::MIN).numer(), i128::from(i64::MIN));
    assert!(THIRD.is_some());
    assert_eq!(THIRD, Fraction::new(2, 6));
}

#[test]
fn add_and_sub_are_exact() {
    assert_eq!(f(1, 3).checked_add(f(1, 6)), Some(f(1, 2)));
    assert_eq!(f(1, 2).checked_sub(f(1, 3)), Some(f(1, 6)));
    assert_eq!(f(1, 2).checked_sub(f(1, 2)), Some(Fraction::ZERO));
    assert_eq!(f(-1, 2).checked_add(f(1, 3)), Some(f(-1, 6)));
    assert_eq!(f(1, 3).checked_add(Fraction::ZERO), Some(f(1, 3)));
    assert!(Fraction::from_int(MAX).checked_add(Fraction::ONE).is_none());
    assert!(Fraction::from_int(MIN).checked_sub(Fraction::ONE).is_none());
    // The plain parts overflow (even the 256-bit products are large) but the result is small.
    let a = f(MAX - 1, MAX - 2);
    let b = f(MAX - 3, MAX - 2);
    assert_eq!(a.checked_sub(b), Some(f(2, MAX - 2)));
    // Two large denominators with a common factor: the reduced sum fits.
    let d = 1_i128 << 100;
    assert_eq!(f(1, d).checked_add(f(1, d)), Some(f(1, d / 2)));
    // Two coprime large denominators: the sum does not fit.
    assert!(f(1, MAX).checked_add(f(1, MAX - 1)).is_none());
    // A middle value above 2^128 whose final value still fits.
    let big = 3_i128 << 120;
    assert_eq!(
        f(big + 1, 3).checked_sub(f(big, 3)),
        Some(f(1, 3)),
        "difference of large parts"
    );
}

#[test]
fn mul_cancels_before_it_multiplies() {
    let a = f(MAX, 3);
    let b = f(3, MAX);
    assert_eq!(a.checked_mul(b), Some(Fraction::ONE));
    assert_eq!(f(-MAX, 7).checked_mul(f(7, MAX)), Some(f(-1, 1)));
    assert!(f(MAX, 3).checked_mul(f(MAX, 5)).is_none());
    assert!(f(1, MAX).checked_mul(f(1, 3)).is_none());
    assert_eq!(f(0, 1).checked_mul(f(MAX, 3)), Some(Fraction::ZERO));
    assert_eq!(f(2, 3).checked_mul(f(-3, 4)), Some(f(-1, 2)));
}

#[test]
fn div_and_recip() {
    assert_eq!(f(1, 2).checked_div(f(1, 4)), Some(Fraction::from_int(2)));
    assert_eq!(f(1, 2).checked_div(f(-1, 4)), Some(Fraction::from_int(-2)));
    assert!(f(1, 2).checked_div(Fraction::ZERO).is_none());
    assert_eq!(Fraction::ZERO.checked_div(f(1, 2)), Some(Fraction::ZERO));
    assert_eq!(f(MAX, 3).checked_div(f(MAX, 5)), Some(f(5, 3)));
    assert!(f(MAX, 1).checked_div(f(1, 2)).is_none());
    assert_eq!(f(-2, 3).recip(), Some(f(-3, 2)));
    assert!(Fraction::ZERO.recip().is_none());
    assert_eq!(f(1, MAX).recip(), Some(Fraction::from_int(MAX)));
    assert_eq!(f(-1, MAX).recip(), Some(Fraction::from_int(-MAX)));
}

#[test]
fn powi_edges() {
    let x = f(2, 3);
    assert_eq!(x.checked_powi(0), Some(Fraction::ONE));
    assert_eq!(Fraction::ZERO.checked_powi(0), Some(Fraction::ONE));
    assert_eq!(x.checked_powi(1), Some(x));
    assert_eq!(x.checked_powi(3), Some(f(8, 27)));
    assert_eq!(x.checked_powi(-2), Some(f(9, 4)));
    assert_eq!(f(-2, 3).checked_powi(3), Some(f(-8, 27)));
    assert_eq!(f(-2, 3).checked_powi(-3), Some(f(-27, 8)));
    assert_eq!(f(-2, 3).checked_powi(2), Some(f(4, 9)));
    assert_eq!(Fraction::ZERO.checked_powi(5), Some(Fraction::ZERO));
    assert!(Fraction::ZERO.checked_powi(-1).is_none());
    assert_eq!(Fraction::ONE.checked_powi(i32::MAX), Some(Fraction::ONE));
    assert_eq!(f(-1, 1).checked_powi(i32::MIN), Some(Fraction::ONE));
    assert_eq!(f(-1, 1).checked_powi(i32::MAX), Some(f(-1, 1)));
    assert_eq!(
        Fraction::from_int(2).checked_powi(126),
        Fraction::new(1 << 126, 1)
    );
    assert!(Fraction::from_int(2).checked_powi(128).is_none());
    assert!(Fraction::from_int(10).checked_powi(39).is_none());
    assert!(f(1, 2).checked_powi(128).is_none());
    assert_eq!(f(1, 2).checked_powi(-126), Fraction::new(1 << 126, 1));
}

#[test]
fn order_is_exact_where_cross_products_overflow() {
    // a/b and c/d differ by one part in 2^250: the cross products overflow i128.
    let a = f(MAX - 1, MAX);
    let b = f(MAX - 2, MAX - 1);
    assert_eq!(a.cmp(&b), Ordering::Greater);
    assert_eq!(b.cmp(&a), Ordering::Less);
    assert_eq!(a.partial_cmp(&a), Some(Ordering::Equal));
    assert!(f(-1, MAX) > f(-1, MAX - 1));
    assert!(f(1, MAX) < f(1, MAX - 1));
    assert!(f(MIN, 1) < f(MIN + 1, 1));
    assert!(f(MIN, 1) < f(MAX, 1));
    assert!(f(MIN, 1) < f(-1, MAX));
    assert!(f(-1, 2) < Fraction::ZERO && Fraction::ZERO < f(1, 2));
    assert!(f(-1, 2) < f(1, 3));
    assert!(f(5, 2) > f(2, 1) && f(5, 2) < f(3, 1));
    assert_eq!(f(MIN, MAX).cmp(&f(MIN, MAX)), Ordering::Equal);
    assert!(f(MIN, MAX) < f(MIN + 1, MAX));
    assert_eq!(Fraction::ZERO.cmp(&Fraction::ZERO), Ordering::Equal);
    // Sorting consistency on a ladder of close values.
    let mut ladder = [f(1, MAX), f(1, MAX - 1), f(2, MAX), f(2, MAX - 1), f(1, 2)];
    let sorted = ladder;
    ladder.reverse();
    ladder.sort();
    assert_eq!(ladder, sorted);
}

#[test]
fn display_and_hash_use_the_reduced_value() {
    use core::hash::{Hash, Hasher};
    struct Sum(u64);
    impl Hasher for Sum {
        fn finish(&self) -> u64 {
            self.0
        }
        fn write(&mut self, bytes: &[u8]) {
            for b in bytes {
                self.0 = self.0.wrapping_mul(31).wrapping_add(u64::from(*b));
            }
        }
    }
    let hash = |x: Fraction| {
        let mut h = Sum(0);
        x.hash(&mut h);
        h.finish()
    };
    assert_eq!(hash(f(2, 4)), hash(f(-3, -6)));
    assert_eq!(Fraction::from_int(7).to_string(), "7");
    assert_eq!(f(-3, 2).to_string(), "-3/2");
    assert_eq!(Fraction::from_int(MIN).to_string(), MIN.to_string());
}

#[test]
fn from_float_exact_values() {
    assert_eq!(Fraction::from_float_exact(0.75_f64), Some(f(3, 4)));
    assert_eq!(Fraction::from_float_exact(-2.0_f32), Some(f(-2, 1)));
    assert_eq!(Fraction::from_float_exact(0.0_f64), Some(Fraction::ZERO));
    assert_eq!(Fraction::from_float_exact(-0.0_f32), Some(Fraction::ZERO));
    assert_eq!(
        Fraction::from_float_exact(0.1_f64),
        Some(f(3_602_879_701_896_397, 1 << 55))
    );
    assert_eq!(
        Fraction::from_float_exact(f32::MIN_POSITIVE),
        Some(f(1, 1 << 126))
    );
    assert_eq!(
        Fraction::from_float_exact(f32::from_bits(0x0040_0000)),
        None
    );
    assert_eq!(
        Fraction::from_float_exact(2.0_f64.powi(-126)),
        Some(f(1, 1 << 126))
    );
    assert_eq!(Fraction::from_float_exact(2.0_f64.powi(-127)), None);
    assert_eq!(
        Fraction::from_float_exact(2.0_f64.powi(126)),
        Some(f(1 << 126, 1))
    );
    assert_eq!(Fraction::from_float_exact(2.0_f64.powi(127)), None);
    assert_eq!(
        Fraction::from_float_exact(-(2.0_f64.powi(127))),
        Some(Fraction::from_int(MIN))
    );
    assert_eq!(Fraction::from_float_exact(2.0_f64.powi(128)), None);
    assert_eq!(Fraction::from_float_exact(f64::MAX), None);
    assert_eq!(Fraction::from_float_exact(f32::MAX), None);
}

#[test]
fn from_float_exact_non_finite() {
    assert_eq!(Fraction::from_float_exact(5e-324_f64), None);
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Fraction::from_float_exact(x), None);
    }
    assert_eq!(Fraction::from_float_exact(f32::NAN), None);
    assert_eq!(Fraction::from_float_exact(f32::INFINITY), None);
}

#[test]
fn from_float_exact_round_trip() {
    for x in [0.1_f64, -3.5, 1.0 / 3.0, 1e-9, 1e30, 123_456.789] {
        let q = Fraction::from_float_exact(x).expect("fits");
        assert_eq!(q.to_float::<f64>().map(f64::to_bits), Some(x.to_bits()));
    }
    for x in [0.1_f32, -3.5, 1.0 / 3.0, 1e-30, 1e30] {
        let q = Fraction::from_float_exact(x).expect("fits");
        assert_eq!(q.to_float::<f32>().map(f32::to_bits), Some(x.to_bits()));
    }
}

#[test]
fn to_float_edges() {
    assert_eq!(Fraction::ZERO.to_float::<f32>(), Some(0.0));
    assert_eq!(Fraction::ZERO.to_float::<f64>(), Some(0.0));
    assert_eq!(f(1, 2).to_float::<f64>(), Some(0.5));
    assert_eq!(f(-3, 2).to_float::<f32>(), Some(-1.5));
    assert_eq!(f(MAX, 1).to_float::<f64>(), Some(2.0_f64.powi(127)));
    assert_eq!(f(MIN, 1).to_float::<f64>(), Some(-(2.0_f64.powi(127))));
    assert_eq!(f(MAX, 1).to_float::<f32>(), Some(2.0_f32.powi(127)));
    assert_eq!(f(1, 1 << 126).to_float::<f32>(), Some(f32::MIN_POSITIVE));
    assert_eq!(f(1, (1 << 126) + 1).to_float::<f32>(), None);
    assert_eq!(f(1, MAX).to_float::<f32>(), None);
    assert!(f(1, MAX).to_float::<f64>().is_some());
    // Tie cases: 2^24 + 1 is half way between two f32 values; the even one wins.
    assert_eq!(f((1 << 24) + 1, 1).to_float::<f32>(), Some(16_777_216.0));
    assert_eq!(f((1 << 24) + 3, 1).to_float::<f32>(), Some(16_777_220.0));
}

fn decode(line: &str) -> (&str, i128, i128, &str) {
    let mut it = line.split('\t');
    let kind = it.next().expect("type");
    let n = it.next().expect("num").parse().expect("num");
    let d = it.next().expect("den").parse().expect("den");
    (kind, n, d, it.next().expect("bits"))
}

#[test]
fn to_float_matches_the_generated_data() {
    let mut rows = 0;
    for line in include_str!("fixtures/fraction_to_float.tsv").lines() {
        if line.starts_with('#') || line.starts_with("type\t") {
            continue;
        }
        let (kind, n, d, want) = decode(line);
        let x = f(n, d);
        let got = match kind {
            "f32" => x.to_float::<f32>().map(|v| format!("{:08x}", v.to_bits())),
            _ => x.to_float::<f64>().map(|v| format!("{:016x}", v.to_bits())),
        };
        assert_eq!(got.as_deref().unwrap_or("none"), want, "{line}");
        rows += 1;
    }
    assert!(rows > 200);
}
