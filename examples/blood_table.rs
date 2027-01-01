//! Fresh reference bits for the native Blood measured replay; no stored results or file inputs.
use ricemath_core::measured::{Measured, Unavailable, UncertainError};
use std::io::{self, Write};

// No fixture function is ported: bulk, fraction and scalar fixture rows are inapplicable.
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
    Ok(())
}
