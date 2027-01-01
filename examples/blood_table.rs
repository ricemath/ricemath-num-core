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
    bulk_cases(&mut out)?;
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
    fraction_rest_cases(out)
}

const UNARY: [(i128, i128); 16] = [
    (1_i128, 2_i128),
    (-1_i128, 3_i128),
    (0_i128, 1_i128),
    (5_i128, 7_i128),
    (-22_i128, 7_i128),
    (2_i128, 1_i128),
    (-6_i128, 1_i128),
    (i128::MAX, 1_i128),
    (i128::MIN, 1_i128),
    (1_i128, i128::MAX),
    (-1_i128, i128::MAX),
    (1_i128, 1_267_650_600_228_229_401_496_703_205_376_i128),
    (1_i128, 10_i128),
    (1_i128, 3_i128),
    (2_i128, 3_i128),
    (
        1_i128,
        85_070_591_730_234_615_865_843_651_857_942_052_864_i128,
    ),
];
const BINARY: [((i128, i128), (i128, i128)); 13] = [
    ((1_i128, 2_i128), (1_i128, 3_i128)),
    ((-1_i128, 3_i128), (2_i128, 3_i128)),
    ((5_i128, 7_i128), (0_i128, 1_i128)),
    ((0_i128, 1_i128), (5_i128, 7_i128)),
    ((i128::MAX, 1_i128), (1_i128, 1_i128)),
    ((i128::MIN, 1_i128), (-1_i128, 1_i128)),
    ((i128::MAX, 1_i128), (i128::MAX, 1_i128)),
    ((1_i128, i128::MAX), (1_i128, i128::MAX)),
    (
        (1_267_650_600_228_229_401_496_703_205_376_i128, 1_i128),
        (1_i128, 1_267_650_600_228_229_401_496_703_205_376_i128),
    ),
    ((-22_i128, 7_i128), (22_i128, 7_i128)),
    ((1_i128, 3_i128), (3_i128, 1_i128)),
    ((i128::MIN, 1_i128), (1_i128, 1_i128)),
    ((1_i128, 2_i128), (-1_i128, 2_i128)),
];
const POWERS: [((i128, i128), i32); 16] = [
    ((2_i128, 3_i128), 3),
    ((2_i128, 3_i128), 0),
    ((2_i128, 3_i128), -2),
    ((-2_i128, 3_i128), 3),
    ((-2_i128, 3_i128), 2),
    ((0_i128, 1_i128), 0),
    ((0_i128, 1_i128), 2),
    ((0_i128, 1_i128), -1),
    ((2_i128, 1_i128), 126),
    ((2_i128, 1_i128), 127),
    ((2_i128, 1_i128), -126),
    ((3_i128, 1_i128), i32::MAX),
    ((3_i128, 1_i128), i32::MIN),
    ((1_i128, 1_i128), i32::MIN),
    ((-1_i128, 1_i128), i32::MAX),
    ((-1_i128, 1_i128), i32::MIN),
];

fn fraction_rest_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::Fraction;
    let make = |(n, d): (i128, i128)| {
        Fraction::new(n, d).ok_or_else(|| io::Error::other("invalid fraction input"))
    };
    for ((an, ad), (bn, bd)) in BINARY {
        let (a, b) = (make((an, ad))?, make((bn, bd))?);
        let head = format!("{an},{ad}\t{bn},{bd}");
        for (name, result) in [
            ("checked_sub", a.checked_sub(b)),
            ("checked_mul", a.checked_mul(b)),
            ("checked_div", a.checked_div(b)),
        ] {
            writeln!(out, "fraction.{name}\t{head}\t{}", fraction_result(result))?;
        }
    }
    for (n, d) in UNARY {
        let a = make((n, d))?;
        for (name, result) in [("checked_neg", a.checked_neg()), ("recip", a.recip())] {
            writeln!(out, "fraction.{name}\t{n},{d}\t{}", fraction_result(result))?;
        }
        let wide: Option<f64> = a.to_float();
        let narrow: Option<f32> = a.to_float();
        writeln!(
            out,
            "fraction.to_float\t{n},{d}\t{}",
            wide.map_or_else(|| "None".into(), |x| format!("{:016x}", x.to_bits()))
        )?;
        writeln!(
            out,
            "fraction.to_float_f32\t{n},{d}\t{}",
            narrow.map_or_else(|| "None".into(), |x| format!("{:08x}", x.to_bits()))
        )?;
    }
    for ((n, d), exp) in POWERS {
        writeln!(
            out,
            "fraction.checked_powi\t{n},{d}\t{exp}\t{}",
            fraction_result(make((n, d))?.checked_powi(exp))
        )?;
    }
    from_float_cases(out)
}

fn from_float_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::Fraction;
    for x in [
        0.5_f64,
        -0.75,
        0.0,
        -0.0,
        3.0,
        0.1,
        1e30,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(0x7ff8_0000_0000_0042),
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::from_bits(0x3810_0000_0000_0000),
        f64::from_bits(0x47d0_0000_0000_0000),
    ] {
        writeln!(
            out,
            "fraction.from_float_exact\t{:016x}\t{}",
            x.to_bits(),
            fraction_result(Fraction::from_float_exact(x))
        )?;
    }
    for x in [
        0.5_f32,
        -1.5,
        0.0,
        -0.0,
        0.1,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(0x7fc0_0001),
        f32::MAX,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
    ] {
        writeln!(
            out,
            "fraction.from_float_exact_f32\t{:08x}\t{}",
            x.to_bits(),
            fraction_result(Fraction::from_float_exact(x))
        )?;
    }
    Ok(())
}

fn fraction_result(value: Option<ricemath_core::Fraction>) -> String {
    value.map_or_else(|| "None".into(), |x| format!("{},{}", x.numer(), x.denom()))
}

// Bulk summary fixture inputs, plus Rust unit-test edge inputs. Results are always computed.
fn bulk_inputs() -> Vec<Vec<u64>> {
    vec![
        vec![],
        vec![0x0000000000000000],
        vec![0x8000000000000000],
        vec![0x3ff0000000000000, 0x4008000000000000],
        vec![0x7ff8000000000000, 0x7ff0000000000000, 0xfff0000000000000],
        vec![0x7ff8000000000042],
        vec![0x0000000000000001, 0x0010000000000000],
        vec![0x7fefffffffffffff],
        vec![0x7fefffffffffffff, 0xffefffffffffffff],
        vec![0x5f138d352e5096af, 0x5f238d352e5096af, 0x5f2d53cfc578e207],
        vec![0x3ff0000000000000, 0x3ff0000000000000, 0x3ff0000000000000],
        vec![0xc000000000000000],
        vec![0x3fb999999999999a, 0x3fd0000000000000, 0x3fe0000000000000],
        vec![0x3ff0000000000000, 0x4000000000000000, 0x4008000000000000],
        vec![
            0x4014000000000000,
            0x4014000000000000,
            0x4014000000000000,
            0x4014000000000000,
        ],
        vec![0xbff8000000000000, 0x3ffc000000000000],
        vec![
            0xc053400000000000,
            0xc053400000000000,
            0xc058c00000000000,
            0xc04c800000000000,
            0xc053c00000000000,
        ],
        vec![
            0xc038e00000000000,
            0xc03b800000000000,
            0x406c480000000000,
            0xc050480000000000,
            0x4021800000000000,
            0x4061f80000000000,
            0x4030200000000000,
            0x4041400000000000,
            0x4021800000000000,
            0x404ea00000000000,
        ],
        vec![
            0xc0c62b3e00000000,
            0x409425d000000000,
            0xc0c32d9200000000,
            0x40aa026800000000,
            0xc0ce041c00000000,
            0xc0b2446800000000,
            0x40b480e400000000,
            0x40c0001600000000,
            0x40c0881800000000,
            0xc0cbd85000000000,
            0x40c7854e00000000,
            0x40cee03200000000,
            0x40cfffe000000000,
            0x40b6b9c000000000,
            0x40c775d600000000,
            0xc0c2f88c00000000,
            0xc0cb315c00000000,
            0x40a3464800000000,
            0xc0a20c4000000000,
            0x40b09b4800000000,
        ],
        vec![
            0xc08abc7000000000,
            0xc082524600000000,
            0xc08329de00000000,
            0x40722e1800000000,
            0xc089a8a400000000,
            0x40789a2800000000,
            0x4079a96c00000000,
            0x404a160000000000,
            0x407bbe5000000000,
            0x4088332800000000,
            0xc0585e4000000000,
            0x408b554000000000,
            0xc07ddc8c00000000,
            0xc0803f2c00000000,
            0x4085caec00000000,
            0x407c89c400000000,
            0xc065320800000000,
            0xc082e94000000000,
            0x405074e000000000,
            0xc064414000000000,
            0xc08da13c00000000,
            0x406ccfb000000000,
            0x40656ab000000000,
            0x407d8cc000000000,
            0xc08655fa00000000,
            0xc07cd1bc00000000,
            0x4080e77e00000000,
            0x4084ef8400000000,
            0xc088f0c600000000,
            0x4071f0a800000000,
            0xc06a6ae800000000,
            0x407cf78800000000,
            0x407af78800000000,
        ],
        vec![
            0x3ff8000000000000,
            0xc022000000000000,
            0xc00c000000000000,
            0xc01c000000000000,
            0xc022800000000000,
            0x4000000000000000,
            0x4026800000000000,
            0xbff8000000000000,
            0xc00e000000000000,
            0x4000000000000000,
            0x4017000000000000,
            0xc029000000000000,
            0x4020000000000000,
            0x4014000000000000,
            0xc017000000000000,
            0xc010000000000000,
            0xc028000000000000,
            0x4012000000000000,
            0xc022000000000000,
            0x4025000000000000,
            0x3ff8000000000000,
            0x4014000000000000,
            0x4020000000000000,
            0x0000000000000000,
            0x3ff4000000000000,
            0x4027800000000000,
            0x401f000000000000,
            0x4029000000000000,
            0x4019000000000000,
            0xc004000000000000,
            0xc027000000000000,
            0xc018000000000000,
            0xbff8000000000000,
            0xc022000000000000,
            0x4026800000000000,
            0x4022000000000000,
            0x4019000000000000,
            0x4010000000000000,
            0x401e000000000000,
            0x4004000000000000,
            0x3ffc000000000000,
            0x4022800000000000,
            0x401a000000000000,
            0x4022000000000000,
            0xc026800000000000,
            0xc01f000000000000,
            0xc01b000000000000,
            0x400c000000000000,
            0xc022800000000000,
            0xc01b000000000000,
        ],
        vec![
            0xc088dad800000000,
            0x406f076000000000,
            0x408f2a8000000000,
            0x4075996000000000,
            0xc0844c2800000000,
            0x4084814000000000,
            0xc07ce17000000000,
            0x408fe57800000000,
            0x4078614000000000,
            0x4073d9d000000000,
            0xc0762be000000000,
            0xc0641e8000000000,
            0x40548cc000000000,
            0x406d290000000000,
            0x408869c000000000,
            0x407fd8c000000000,
            0x4087331000000000,
            0x4070fd0000000000,
            0xc073248000000000,
            0x4083583800000000,
            0x4083778800000000,
            0xc08004f000000000,
            0xc07bd96000000000,
            0x407ed90000000000,
            0x40618c4000000000,
            0xc080619800000000,
            0xc060828000000000,
            0x408b060800000000,
            0x40471e0000000000,
            0x4062de4000000000,
            0xc08887b800000000,
            0x408a583800000000,
            0xc0802bf000000000,
            0xc087ea7000000000,
            0xc06170a000000000,
            0xc06fbec000000000,
            0x40819f9000000000,
            0xc088bf6800000000,
            0x408f63c800000000,
            0xc08d96e800000000,
            0xc083855000000000,
            0xc070bc5000000000,
            0x40843dd000000000,
            0xc084f4c800000000,
            0xc08e843000000000,
            0xc083600000000000,
            0x408b1a7800000000,
            0x408485a800000000,
            0xc036d60000000000,
            0x4077627000000000,
            0x4065a6c000000000,
            0xc08c7ba000000000,
            0xc08fe6a000000000,
            0xc08e4b4800000000,
            0x4061864000000000,
            0x4077fa8000000000,
            0xc069576000000000,
            0x4075d6d000000000,
            0x407cec6000000000,
            0xc051328000000000,
        ],
    ]
}

fn bulk_summary(values: &[u64], failed: u64, offset: u64) -> ricemath_core::bulk::RunningSummary {
    let mut s = ricemath_core::bulk::RunningSummary::new();
    for (i, bits) in values.iter().enumerate() {
        s.push(offset + i as u64, f64::from_bits(*bits));
    }
    for _ in 0..failed {
        s.push_failed();
    }
    s
}
fn bulk_state(s: ricemath_core::bulk::RunningSummary) -> String {
    format!("{},{},{}", s.count(), s.failed(), bulk_mean(s.mean()))
}
fn bulk_mean(m: Option<f64>) -> String {
    m.map_or_else(|| "None".into(), |v| format!("{:016x}", v.to_bits()))
}
fn bulk_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::bulk::RunningSummary;
    // The decimal identifier distinguishes repeated zero-argument constructor calls.
    for id in 0..3 {
        writeln!(out, "bulk.new\t{id}\t{}", bulk_state(RunningSummary::new()))?;
    }
    for values in bulk_inputs() {
        let input = values
            .iter()
            .map(|v| format!("{v:016x}"))
            .collect::<Vec<_>>()
            .join(",");
        for failed in [0, 2] {
            let s = bulk_summary(&values, failed, 0);
            let head = format!("{input}\t{failed}");
            writeln!(out, "bulk.count\t{head}\t{}", s.count())?;
            writeln!(out, "bulk.failed\t{head}\t{}", s.failed())?;
            writeln!(out, "bulk.mean\t{head}\t{}", bulk_mean(s.mean()))?;
            let mut reset = s;
            reset.reset();
            writeln!(out, "bulk.reset\t{head}\t{}", bulk_state(reset))?;
            let mut failure = s;
            failure.push_failed();
            writeln!(out, "bulk.push_failed\t{head}\t{}", bulk_state(failure))?;
            for value in [
                1.5,
                -0.0,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::from_bits(1),
                f64::MAX,
            ] {
                let mut pushed = s;
                pushed.push(7, value);
                writeln!(
                    out,
                    "bulk.push\t{head}\t7\t{:016x}\t{}",
                    value.to_bits(),
                    bulk_state(pushed)
                )?;
            }
            for value in [
                0.1f32,
                -0.0,
                f32::NAN,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::from_bits(1),
                f32::MAX,
            ] {
                let mut pushed = s;
                pushed.push_f32(7, value);
                writeln!(
                    out,
                    "bulk.push_f32\t{head}\t7\t{:08x}\t{}",
                    value.to_bits(),
                    bulk_state(pushed)
                )?;
            }
            let mut cuts = vec![0, values.len() / 2, values.len()];
            cuts.dedup();
            for cut in cuts {
                let mut a = bulk_summary(&values[..cut], failed, 0);
                let b = bulk_summary(&values[cut..], 1, cut as u64);
                a.merge(&b);
                writeln!(out, "bulk.merge\t{head}\t{cut}\t{}", bulk_state(a))?;
            }
        }
    }
    Ok(())
}
