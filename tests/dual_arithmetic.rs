//! Dual arithmetic against the independent oracle and plain operation bits.
use ricemath_core::{Dual, Float};

/// Oracle partials are exact to 50 digits; the generator checks them to 1e-20 of their scale.
const PARTIAL_TOLERANCE: f64 = 1e-20;

fn check<T: Float>(fields: &[&str]) -> Result<(), Box<dyn core::error::Error>> {
    let mut fields = fields.iter().copied();
    let name = fields.next().ok_or("operation")?;
    let _kind = fields.next().ok_or("type")?;
    let parse = |s: &str| -> Result<T, Box<dyn core::error::Error>> { Ok(T::from_f64(s.parse()?)) };
    let x = parse(fields.next().ok_or("x")?)?;
    let y = parse(fields.next().ok_or("y")?)?;
    let _value = fields.next().ok_or("value")?;
    let dx = parse(fields.next().ok_or("dx")?)?;
    let dy = parse(fields.next().ok_or("dy")?)?;
    let a = Dual::new(x, [T::ONE, T::ZERO]);
    let b = Dual::new(y, [T::ZERO, T::ONE]);
    let (actual, plain) = match name {
        "add" => (a + b, x + y),
        "sub" => (a - b, x - y),
        "mul" => (a * b, x * y),
        "div" => (a / b, x / y),
        _ => return Err("unexpected operation".into()),
    };
    assert_eq!(actual.value().to_bits_u64(), plain.to_bits_u64());
    // Compare with the oracle rounded to the tested base precision.
    for (actual, expected) in actual.parts().iter().zip([dx, dy]) {
        let scale = if expected == T::ZERO {
            T::ONE
        } else {
            expected.abs()
        };
        assert!(
            (*actual - expected).abs().to_f64() <= PARTIAL_TOLERANCE * scale.to_f64(),
            "{name}: {actual:?} != {expected:?}"
        );
    }
    Ok(())
}

#[test]
fn arithmetic_derivatives_match_the_oracle() -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = [0; 2];
    for line in include_str!("fixtures/functions.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if !matches!(fields.first(), Some(&"add" | &"sub" | &"mul" | &"div")) {
            continue;
        }
        match fields.get(1) {
            Some(&"f32") => {
                check::<f32>(&fields)?;
                counts[0] += 1;
            }
            Some(&"f64") => {
                check::<f64>(&fields)?;
                counts[1] += 1;
            }
            _ => return Err("unknown type".into()),
        }
    }
    assert_eq!(counts, [28, 28]);
    edge_bits::<f32>();
    edge_bits::<f64>();
    Ok(())
}

fn inactive<T: Float>() {
    for factor in [T::NAN, T::INFINITY, T::NEG_INFINITY] {
        let a = Dual::new(T::ONE, [T::ZERO, T::ONE, T::ZERO]);
        let b = Dual::constant(factor);
        for result in [
            a * b,
            b * a,
            a / b,
            b / a,
            a.chain(factor, factor),
            a.chain2(b, factor, factor, factor),
        ] {
            assert_eq!(result.parts().first(), Some(&T::ZERO));
            assert_eq!(result.parts().last(), Some(&T::ZERO));
        }
        assert!(
            a.chain(factor, factor)
                .parts()
                .get(1)
                .is_some_and(|p| !p.is_finite())
        );
    }
}

#[test]
fn inactive_parts_stay_zero() {
    inactive::<f32>();
    inactive::<f64>();
}

#[test]
fn dual_sizes_and_variable_index_are_checked() {
    let empty = Dual::<f64, 0>::constant(2.0);
    assert_eq!((empty * empty).parts(), &[]);
    assert!(Dual::<f32, 0>::variable(1.0, 0).is_none());
    assert!(Dual::<f64, 1>::variable(1.0, 1).is_none());
    assert!(Dual::<f64, 4>::variable(1.0, usize::MAX).is_none());
    let single = Dual::<f32, 1>::variable(2.0, 0);
    assert_eq!(single, Some(Dual::new(2.0, [1.0])));
    assert_eq!(
        Dual::<f64, 4>::variable(2.0, 3),
        Some(Dual::new(2.0, [0.0, 0.0, 0.0, 1.0]))
    );
    let a = Dual::new(3.0_f64, [2.0, -1.0]);
    assert_eq!(-a, Dual::new(-3.0, [-2.0, 1.0]));
    assert_eq!(a.chain(7.0, 4.0), Dual::new(7.0, [8.0, -4.0]));
    assert_eq!(a.chain2(a, 9.0, 2.0, 3.0), Dual::new(9.0, [10.0, -5.0]));
    let copied = a;
    assert_eq!(copied, a);
}

fn edge_bits<T: Float>() {
    let values = [
        T::ZERO,
        -T::ZERO,
        T::ONE,
        -T::ONE,
        T::NAN,
        T::INFINITY,
        T::NEG_INFINITY,
        T::MIN_POSITIVE,
        T::MAX,
    ];
    for x in values {
        let a = Dual::<T, 0>::constant(x);
        assert_eq!((-a).value().to_bits_u64(), (-x).to_bits_u64());
        for y in values {
            let b = Dual::constant(y);
            for (actual, plain) in [
                (a + b, x + y),
                (a - b, x - y),
                (a * b, x * y),
                (a / b, x / y),
            ] {
                assert_eq!(actual.value().to_bits_u64(), plain.to_bits_u64());
            }
        }
    }
}
