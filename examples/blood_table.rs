//! Fresh reference bits for the native Blood measured replay; no stored results or file inputs.
use ricemath_core::measured::{Measured, Unavailable, UncertainError};
use std::io::{self, Write};

// Measured inputs have no applicable bulk, fraction-to-float or scalar fixture rows.
// These inputs cover the Rust measured tests and native tests, including NaN payloads.
macro_rules! cases {
    ($out:expr, $t:ty, $width:literal, $suffix:literal, $payload:literal) => {{
        let values: [$t; 21] = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            1.5,
            2.0,
            4.0,
            9.0,
            25.0,
            6.91,
            0.1,
            0.25,
            0.5,
            <$t>::from_bits(1),
            <$t>::MIN_POSITIVE,
            <$t>::MAX,
            <$t>::INFINITY,
            <$t>::NEG_INFINITY,
            <$t>::NAN,
            <$t>::from_bits($payload),
            0.02,
        ];
        let deviations: [$t; 14] = [
            -0.0,
            0.0,
            <$t>::from_bits(1),
            <$t>::MIN_POSITIVE,
            <$t>::MAX,
            0.25,
            0.5,
            0.02,
            1.0,
            0.1,
            -1.0,
            <$t>::INFINITY,
            <$t>::NEG_INFINITY,
            <$t>::NAN,
        ];
        for value in values {
            let bits = value.to_bits();
            let exact = Measured::exact(value);
            writeln!(
                $out,
                "exact{}\t{bits:0width$x}\t{:0width$x},{:0width$x}",
                $suffix,
                exact.value().to_bits(),
                exact.std_dev().to_bits(),
                width = $width
            )?;
            for sd in deviations {
                let sd_bits = sd.to_bits();
                match Measured::new(value, sd) {
                    Ok(m) => {
                        writeln!(
                            $out,
                            "new{}\t{bits:0width$x}\t{sd_bits:0width$x}\t{:0width$x},{:0width$x}",
                            $suffix,
                            m.value().to_bits(),
                            m.std_dev().to_bits(),
                            width = $width
                        )?;
                        writeln!(
                            $out,
                            "value{}\t{bits:0width$x},{sd_bits:0width$x}\t{:0width$x}",
                            $suffix,
                            Measured::value(&m).to_bits(),
                            width = $width
                        )?;
                        writeln!(
                            $out,
                            "std_dev{}\t{bits:0width$x},{sd_bits:0width$x}\t{:0width$x}",
                            $suffix,
                            Measured::std_dev(&m).to_bits(),
                            width = $width
                        )?;
                    }
                    Err(error) => {
                        let name = match error {
                            UncertainError::BadStdDev { .. } => "BadStdDev",
                            UncertainError::BadCorrelation { .. } => "BadCorrelation",
                            UncertainError::Unavailable(_) => "Unavailable",
                            _ => return Err(io::Error::other("unknown measured error")),
                        };
                        writeln!(
                            $out,
                            "new{}\t{bits:0width$x}\t{sd_bits:0width$x}\t{name}",
                            $suffix,
                            width = $width
                        )?;
                    }
                }
            }
        }
    }};
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    cases!(out, f64, 16, "", 0x7ff8_0000_0000_0042);
    cases!(out, f32, 8, "_f32", 0x7fc0_0042);
    for (name, payload, error) in [
        ("BadStdDev", "", UncertainError::BadStdDev { input: "" }),
        ("BadStdDev", "x", UncertainError::BadStdDev { input: "x" }),
        (
            "BadCorrelation",
            "is bad",
            UncertainError::BadCorrelation { reason: "is bad" },
        ),
        (
            "Unavailable",
            "dry",
            UncertainError::Unavailable(Unavailable { reason: "dry" }),
        ),
    ] {
        writeln!(out, "error.{name}\t{payload}\t{error}")?;
    }
    fraction_cases(&mut out)?;
    Ok(())
}

// Fraction fixture rows exercise to_float (declaration 15), outside this slice.
// None of the bulk_summary or functions fixture rows names an entry point below.
fn fraction_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::Fraction;
    let max = i128::MAX;
    let min = i128::MIN;
    let inputs = [
        (6, -4),
        (1, 0),
        (0, 0),
        (0, -9),
        (max, max),
        (min, min),
        (min, 2),
        (1, min),
        (min, -1),
        (max, -1),
        (min, 1),
        (1, 3),
        (-1, 3),
        (6, 3),
        (2, 6),
        (-1, 2),
        (1, 2),
        (1, 6),
        (1, max),
        (1, max - 1),
        (1, 1 << 100),
    ];
    let mut seen = std::collections::BTreeSet::new();
    for (n, d) in inputs {
        let x = Fraction::new(n, d);
        writeln!(out, "fraction.new\t{n}\t{d}\t{}", fraction_result(x))?;
        if let Some(x) = x {
            if !seen.insert((x.numer(), x.denom())) {
                continue;
            }
            writeln!(
                out,
                "fraction.numer\t{},{}\t{}",
                x.numer(),
                x.denom(),
                x.numer()
            )?;
            writeln!(
                out,
                "fraction.denom\t{},{}\t{}",
                x.numer(),
                x.denom(),
                x.denom()
            )?;
            for (name, result) in [
                ("is_zero", x.is_zero()),
                ("is_positive", x.is_positive()),
                ("is_integer", x.is_integer()),
            ] {
                writeln!(
                    out,
                    "fraction.{name}\t{},{}\t{}",
                    x.numer(),
                    x.denom(),
                    u8::from(result)
                )?;
            }
        }
    }
    for n in [0, 1, -1, -5, 7, i128::from(i64::MIN), min, max] {
        writeln!(
            out,
            "fraction.from_int\t{n}\t{}",
            fraction_result(Some(Fraction::from_int(n)))
        )?;
    }
    fraction_add_cases(out)
}

fn fraction_add_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::Fraction;
    let max = i128::MAX;
    let min = i128::MIN;
    let big = 3_i128 << 120;
    for (an, ad, bn, bd) in [
        (1, 3, 1, 6),
        (-1, 2, 1, 3),
        (1, 3, 0, 1),
        (max, 1, 1, 1),
        (min, 1, 1, 1),
        (-1, 2, 1, 2),
        (1, 1 << 100, 1, 1 << 100),
        (1, max, 1, max - 1),
        (max - 1, max - 2, -(max - 3), max - 2),
        (big + 1, 3, -big, 3),
        (min, 1, -1, 1),
        (max, 1, max, 1),
        (0, 1, 0, 1),
        (1, 3, -1, 2),
    ] {
        let a = Fraction::new(an, ad).ok_or_else(|| io::Error::other("invalid fraction input"))?;
        let b = Fraction::new(bn, bd).ok_or_else(|| io::Error::other("invalid fraction input"))?;
        writeln!(
            out,
            "fraction.checked_add\t{an},{ad}\t{bn},{bd}\t{}",
            fraction_result(a.checked_add(b))
        )?;
    }
    Ok(())
}

fn fraction_result(value: Option<ricemath_core::Fraction>) -> String {
    value.map_or_else(|| "None".into(), |x| format!("{},{}", x.numer(), x.denom()))
}
