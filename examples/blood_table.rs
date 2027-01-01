//! Fresh reference bits for the native Blood measured replay; no stored results or file inputs.
use ricemath_core::measured::{Measured, Unavailable, UncertainError};
use std::io::{self, Write};

// Dual::new, constant, variable, parts, value, chain and chain2 have no rows:
// the native const-generic receiver/result type is unavailable; see
// blood/core/dual.blood. No replay coverage is claimed for either precision.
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
    bulk_middle_cases(&mut out)?;
    bulk_histogram_cases(&mut out)?;
    bulk_final_cases(&mut out)?;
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
const BULK_INPUTS: &[&str] = &[
    "",
    "0000000000000000",
    "8000000000000000",
    "3ff0000000000000,4008000000000000",
    "7ff8000000000000,7ff0000000000000,fff0000000000000",
    "7ff8000000000042",
    "0000000000000001,0010000000000000",
    "7fefffffffffffff",
    "7fefffffffffffff,ffefffffffffffff",
    "5f138d352e5096af,5f238d352e5096af,5f2d53cfc578e207",
    "3ff0000000000000,3ff0000000000000,3ff0000000000000",
    "c000000000000000",
    "3fb999999999999a,3fd0000000000000,3fe0000000000000",
    "3ff0000000000000,4000000000000000,4008000000000000",
    "4014000000000000,4014000000000000,4014000000000000,4014000000000000",
    "bff8000000000000,3ffc000000000000",
    "c053400000000000,c053400000000000,c058c00000000000,c04c800000000000,c053c00000000000",
    "c038e00000000000,c03b800000000000,406c480000000000,c050480000000000,4021800000000000,4061f80000000000,4030200000000000,4041400000000000,4021800000000000,404ea00000000000",
    "c0c62b3e00000000,409425d000000000,c0c32d9200000000,40aa026800000000,c0ce041c00000000,c0b2446800000000,40b480e400000000,40c0001600000000,40c0881800000000,c0cbd85000000000,40c7854e00000000,40cee03200000000,40cfffe000000000,40b6b9c000000000,40c775d600000000,c0c2f88c00000000,c0cb315c00000000,40a3464800000000,c0a20c4000000000,40b09b4800000000",
    "c08abc7000000000,c082524600000000,c08329de00000000,40722e1800000000,c089a8a400000000,40789a2800000000,4079a96c00000000,404a160000000000,407bbe5000000000,4088332800000000,c0585e4000000000,408b554000000000,c07ddc8c00000000,c0803f2c00000000,4085caec00000000,407c89c400000000,c065320800000000,c082e94000000000,405074e000000000,c064414000000000,c08da13c00000000,406ccfb000000000,40656ab000000000,407d8cc000000000,c08655fa00000000,c07cd1bc00000000,4080e77e00000000,4084ef8400000000,c088f0c600000000,4071f0a800000000,c06a6ae800000000,407cf78800000000,407af78800000000",
    "3ff8000000000000,c022000000000000,c00c000000000000,c01c000000000000,c022800000000000,4000000000000000,4026800000000000,bff8000000000000,c00e000000000000,4000000000000000,4017000000000000,c029000000000000,4020000000000000,4014000000000000,c017000000000000,c010000000000000,c028000000000000,4012000000000000,c022000000000000,4025000000000000,3ff8000000000000,4014000000000000,4020000000000000,0000000000000000,3ff4000000000000,4027800000000000,401f000000000000,4029000000000000,4019000000000000,c004000000000000,c027000000000000,c018000000000000,bff8000000000000,c022000000000000,4026800000000000,4022000000000000,4019000000000000,4010000000000000,401e000000000000,4004000000000000,3ffc000000000000,4022800000000000,401a000000000000,4022000000000000,c026800000000000,c01f000000000000,c01b000000000000,400c000000000000,c022800000000000,c01b000000000000",
    "c088dad800000000,406f076000000000,408f2a8000000000,4075996000000000,c0844c2800000000,4084814000000000,c07ce17000000000,408fe57800000000,4078614000000000,4073d9d000000000,c0762be000000000,c0641e8000000000,40548cc000000000,406d290000000000,408869c000000000,407fd8c000000000,4087331000000000,4070fd0000000000,c073248000000000,4083583800000000,4083778800000000,c08004f000000000,c07bd96000000000,407ed90000000000,40618c4000000000,c080619800000000,c060828000000000,408b060800000000,40471e0000000000,4062de4000000000,c08887b800000000,408a583800000000,c0802bf000000000,c087ea7000000000,c06170a000000000,c06fbec000000000,40819f9000000000,c088bf6800000000,408f63c800000000,c08d96e800000000,c083855000000000,c070bc5000000000,40843dd000000000,c084f4c800000000,c08e843000000000,c083600000000000,408b1a7800000000,408485a800000000,c036d60000000000,4077627000000000,4065a6c000000000,c08c7ba000000000,c08fe6a000000000,c08e4b4800000000,4061864000000000,4077fa8000000000,c069576000000000,4075d6d000000000,407cec6000000000,c051328000000000",
];
fn bulk_inputs() -> io::Result<Vec<Vec<u64>>> {
    let mut inputs = Vec::new();
    for row in BULK_INPUTS {
        let mut values = Vec::new();
        for bits in row.split(',').filter(|bits| !bits.is_empty()) {
            values.push(u64::from_str_radix(bits, 16).map_err(io::Error::other)?);
        }
        inputs.push(values);
    }
    let mut state = 12345_u64;
    inputs.push(
        (0..1000)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let x =
                    f64::from(u32::try_from((state >> 11) % 100_000).unwrap_or(0)) / 1000.0 - 50.0;
                if state % 17 == 0 {
                    f64::NAN.to_bits()
                } else {
                    x.to_bits()
                }
            })
            .collect(),
    );
    Ok(inputs)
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
    for values in bulk_inputs()? {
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
            bulk_summary_middle(out, &head, s)?;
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
            if values.len() == 1000 {
                cuts.extend([1, 2, 333, 999]);
                cuts.sort_unstable();
            }
            cuts.dedup();
            for cut in cuts {
                let (left, right) = values
                    .split_at_checked(cut)
                    .ok_or_else(|| io::Error::other("invalid summary split"))?;
                let mut a = bulk_summary(left, failed, 0);
                let b = bulk_summary(right, 1, cut as u64);
                a.merge(&b);
                writeln!(out, "bulk.merge\t{head}\t{cut}\t{}", bulk_state(a))?;
            }
        }
    }
    Ok(())
}

fn bulk_extreme(value: Option<(u64, f64)>) -> String {
    value.map_or_else(
        || "None".into(),
        |(row, x)| format!("{row},{:016x}", x.to_bits()),
    )
}

// Inputs only: results are always computed by the Rust library at runtime.
fn bulk_middle_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::bulk::LimitCount;
    let values = [
        0.5,
        1.0,
        2.0,
        -1.0,
        -0.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        f64::MAX,
    ];
    let limits = [
        0.0,
        -0.0,
        1.0,
        1.5,
        f64::NAN,
        f64::from_bits(0x7ff8_0000_0000_0042),
        f64::INFINITY,
    ];
    for limit in limits {
        let c = LimitCount::new(limit);
        writeln!(
            out,
            "bulk.limit_new\t{:016x}\t{}",
            limit.to_bits(),
            limit_state(c)
        )?;
        for value in values {
            let mut c = c;
            c.push(value);
            writeln!(
                out,
                "bulk.limit_push\t{:016x}\t0,0\t{:016x}\t{}",
                limit.to_bits(),
                value.to_bits(),
                limit_state(c)
            )?;
        }
        for other in limits {
            for initial in [0, u64::MAX] {
                let mut c = LimitCount {
                    limit,
                    below: initial,
                    at_or_above: initial,
                };
                let d = LimitCount {
                    limit: other,
                    below: 1,
                    at_or_above: 2,
                };
                let result = match c.merge(&d) {
                    Ok(()) => "Ok".into(),
                    Err(e) => format!("{e:?}:{e}"),
                };
                writeln!(
                    out,
                    "bulk.limit_merge\t{:016x}\t{:016x}\t{initial},{initial}\t1,2\t{result},{}",
                    limit.to_bits(),
                    other.to_bits(),
                    limit_state(c)
                )?;
            }
        }
    }
    Ok(())
}
fn bulk_histogram_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::bulk::Histogram;
    for (low, high, n) in [
        (0.0, 4.0, 4),
        (0.0, 2.0, 2),
        (-50.0, 50.0, 10),
        (0.0, 1.0, 0),
        (1.0, 1.0, 1),
        (2.0, 1.0, 1),
        (f64::NAN, 1.0, 1),
        (0.0, f64::NAN, 1),
        (-f64::MAX, f64::MAX, 1),
        (f64::NEG_INFINITY, 1.0, 1),
        (0.0, f64::INFINITY, 1),
        (-0.0, f64::from_bits(1), 4),
    ] {
        for push in [false, true] {
            let mut counts = vec![9; n];
            let initial = counts
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let inputs = if push {
                format!(
                    "\t{}",
                    HISTOGRAM_VALUES
                        .iter()
                        .map(|x| format!("{:016x}", x.to_bits()))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            } else {
                String::new()
            };
            let result = match Histogram::new(low, high, &mut counts) {
                Ok(mut h) => {
                    if push {
                        for value in HISTOGRAM_VALUES {
                            h.push(value);
                        }
                    }
                    "Ok".into()
                }
                Err(e) => format!("{e:?}:{e}"),
            };
            let bins = counts
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let name = if push {
                "histogram_push"
            } else {
                "histogram_new"
            };
            writeln!(
                out,
                "bulk.{name}\t{:016x}\t{:016x}\t{n}\t{initial}{inputs}\t{result}:{bins}",
                low.to_bits(),
                high.to_bits()
            )?;
        }
    }
    Ok(())
}
fn limit_state(c: ricemath_core::bulk::LimitCount) -> String {
    format!("{:016x},{},{}", c.limit.to_bits(), c.below, c.at_or_above)
}

fn bulk_summary_middle(
    out: &mut impl Write,
    head: &str,
    s: ricemath_core::bulk::RunningSummary,
) -> io::Result<()> {
    for (name, result) in [
        ("variance", bulk_mean(s.variance())),
        ("std_dev", bulk_mean(s.std_dev())),
        ("min", bulk_extreme(s.min())),
        ("max", bulk_extreme(s.max())),
    ] {
        writeln!(out, "bulk.{name}\t{head}\t{result}")?;
    }
    Ok(())
}

const HISTOGRAM_VALUES: [f64; 11] = [
    -1.0,
    0.0,
    0.99,
    1.0,
    3.999,
    4.0,
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    -0.0,
    f64::from_bits(1),
];

// Final bulk declarations: input identity is shared with the independent Blood inventory.
fn bulk_final_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::bulk::Histogram;
    let mut inputs = vec![
        vec![],
        vec![0.5, 1.5, 2.5],
        vec![-1.0, -2.0, 1.0],
        vec![-1.0, -2.0, 1.0, 5.0, 6.0],
        HISTOGRAM_VALUES.to_vec(),
        vec![-50.0, -49.0, 0.0, 49.0, 50.0, f64::from_bits(1)],
    ];
    for bits in bulk_inputs()? {
        if !inputs
            .iter()
            .any(|row| row.iter().map(|v| v.to_bits()).eq(bits.iter().copied()))
        {
            inputs.push(bits.into_iter().map(f64::from_bits).collect());
        }
    }
    inputs.push(bulk_quantile_rows());
    for (low, high, n) in [
        (0.0f64, 4.0f64, 4),
        (0.0f64, 2.0f64, 2),
        (-50.0f64, 50.0f64, 37),
        (-0.0, f64::from_bits(1), 4),
    ] {
        for values in &inputs {
            let input = values
                .iter()
                .map(|x| format!("{:016x}", x.to_bits()))
                .collect::<Vec<_>>()
                .join(",");
            let head = format!(
                "{:016x}\t{:016x}\t{n}\t{input}",
                low.to_bits(),
                high.to_bits()
            );
            let mut bins = vec![0; n];
            let mut h = Histogram::new(low, high, &mut bins).map_err(io::Error::other)?;
            for &value in values {
                h.push(value);
            }
            for (name, result) in [
                ("counts", bulk_bin_text(h.counts())),
                ("bins", h.bins().to_string()),
                ("below", h.below().to_string()),
                ("above", h.above().to_string()),
            ] {
                writeln!(out, "bulk.histogram_{name}\t{head}\t{result}")?;
            }
            for q in [
                0.0,
                -0.0,
                0.1,
                0.5,
                0.9,
                1.0,
                -0.1,
                1.1,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ] {
                let result = h.quantile_bounds(q).map_or_else(
                    || "None".into(),
                    |(a, b)| format!("{:016x},{:016x}", a.to_bits(), b.to_bits()),
                );
                writeln!(
                    out,
                    "bulk.histogram_quantile_bounds\t{head}\t{:016x}\t{result}",
                    q.to_bits()
                )?;
            }
            bulk_final_merge_cases(out, &head, values, low, high, n)?;
        }
    }
    bulk_group_cases(out)?;
    Ok(())
}
fn bulk_bin_text(bins: &[u64]) -> String {
    bins.iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn bulk_final_merge_cases(
    out: &mut impl Write,
    head: &str,
    values: &[f64],
    low: f64,
    high: f64,
    n: usize,
) -> io::Result<()> {
    use ricemath_core::bulk::Histogram;
    for (other_low, other_high, other_n) in [
        (low, high, n),
        (low, high, n + 1),
        (low, high + 1.0, n),
        (if low.to_bits() == 0 { -0.0 } else { 0.0 }, high, n),
    ] {
        let mut left_bins = vec![0; n];
        let mut left = Histogram::new(low, high, &mut left_bins).map_err(io::Error::other)?;
        for &value in values {
            left.push(value);
        }
        let mut right_bins = vec![0; other_n];
        let mut right =
            Histogram::new(other_low, other_high, &mut right_bins).map_err(io::Error::other)?;
        for value in [2.5, 10.0] {
            right.push(value);
        }
        let status = left
            .merge(&right)
            .map_or_else(|e| format!("{e:?}:{e}"), |()| "Ok".into());
        writeln!(
            out,
            "bulk.histogram_merge\t{head}\t{:016x}\t{:016x}\t{other_n}\t4004000000000000,4024000000000000\t{status}:{},{},{}",
            other_low.to_bits(),
            other_high.to_bits(),
            bulk_bin_text(left.counts()),
            left.below(),
            left.above()
        )?;
    }
    Ok(())
}
fn bulk_group_cases(out: &mut impl Write) -> io::Result<()> {
    use ricemath_core::bulk::{BulkStatistics, Groups, RunningSummary};
    for (present, ids, n) in [
        (false, vec![], 0),
        (true, vec![], 0),
        (true, vec![0, 1, 0, 1], 2),
        (true, vec![0, 1, 2], 2),
        (true, vec![0], 0),
        (true, vec![u32::MAX, 0], 2),
    ] {
        let mut summaries = vec![RunningSummary::new(); n];
        let mut stats = BulkStatistics::default();
        if present {
            stats.groups = Some(Groups {
                ids: &ids,
                summaries: &mut summaries,
            });
        }
        let result = stats
            .check()
            .map_or_else(|e| format!("{e:?}:{e}"), |()| "Ok".into());
        let input = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        writeln!(
            out,
            "bulk.statistics_check\t{}\t{input}\t{n}\t{result}",
            u8::from(present)
        )?;
    }
    Ok(())
}

fn bulk_quantile_rows() -> Vec<f64> {
    let mut state = 12345_u64;
    (0..1001)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            if state % 17 == 0 {
                f64::NAN
            } else {
                f64::from(u32::try_from((state >> 11) % 100_000).unwrap_or(0)) / 1000.0 - 50.0
            }
        })
        .collect()
}
