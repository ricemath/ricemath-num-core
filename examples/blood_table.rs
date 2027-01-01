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
const BULK_INPUTS: &[&[u64]] = &[
    &[],
    &[0x0000_0000_0000_0000],
    &[0x8000_0000_0000_0000],
    &[0x3ff0_0000_0000_0000, 0x4008_0000_0000_0000],
    &[
        0x7ff8_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
    ],
    &[0x7ff8_0000_0000_0042],
    &[0x0000_0000_0000_0001, 0x0010_0000_0000_0000],
    &[0x7fef_ffff_ffff_ffff],
    &[0x7fef_ffff_ffff_ffff, 0xffef_ffff_ffff_ffff],
    &[
        0x5f13_8d35_2e50_96af,
        0x5f23_8d35_2e50_96af,
        0x5f2d_53cf_c578_e207,
    ],
    &[
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
    ],
    &[0xc000_0000_0000_0000],
    &[
        0x3fb9_9999_9999_999a,
        0x3fd0_0000_0000_0000,
        0x3fe0_0000_0000_0000,
    ],
    &[
        0x3ff0_0000_0000_0000,
        0x4000_0000_0000_0000,
        0x4008_0000_0000_0000,
    ],
    &[
        0x4014_0000_0000_0000,
        0x4014_0000_0000_0000,
        0x4014_0000_0000_0000,
        0x4014_0000_0000_0000,
    ],
    &[0xbff8_0000_0000_0000, 0x3ffc_0000_0000_0000],
    &[
        0xc053_4000_0000_0000,
        0xc053_4000_0000_0000,
        0xc058_c000_0000_0000,
        0xc04c_8000_0000_0000,
        0xc053_c000_0000_0000,
    ],
    &[
        0xc038_e000_0000_0000,
        0xc03b_8000_0000_0000,
        0x406c_4800_0000_0000,
        0xc050_4800_0000_0000,
        0x4021_8000_0000_0000,
        0x4061_f800_0000_0000,
        0x4030_2000_0000_0000,
        0x4041_4000_0000_0000,
        0x4021_8000_0000_0000,
        0x404e_a000_0000_0000,
    ],
    &[
        0xc0c6_2b3e_0000_0000,
        0x4094_25d0_0000_0000,
        0xc0c3_2d92_0000_0000,
        0x40aa_0268_0000_0000,
        0xc0ce_041c_0000_0000,
        0xc0b2_4468_0000_0000,
        0x40b4_80e4_0000_0000,
        0x40c0_0016_0000_0000,
        0x40c0_8818_0000_0000,
        0xc0cb_d850_0000_0000,
        0x40c7_854e_0000_0000,
        0x40ce_e032_0000_0000,
        0x40cf_ffe0_0000_0000,
        0x40b6_b9c0_0000_0000,
        0x40c7_75d6_0000_0000,
        0xc0c2_f88c_0000_0000,
        0xc0cb_315c_0000_0000,
        0x40a3_4648_0000_0000,
        0xc0a2_0c40_0000_0000,
        0x40b0_9b48_0000_0000,
    ],
    &[
        0xc08a_bc70_0000_0000,
        0xc082_5246_0000_0000,
        0xc083_29de_0000_0000,
        0x4072_2e18_0000_0000,
        0xc089_a8a4_0000_0000,
        0x4078_9a28_0000_0000,
        0x4079_a96c_0000_0000,
        0x404a_1600_0000_0000,
        0x407b_be50_0000_0000,
        0x4088_3328_0000_0000,
        0xc058_5e40_0000_0000,
        0x408b_5540_0000_0000,
        0xc07d_dc8c_0000_0000,
        0xc080_3f2c_0000_0000,
        0x4085_caec_0000_0000,
        0x407c_89c4_0000_0000,
        0xc065_3208_0000_0000,
        0xc082_e940_0000_0000,
        0x4050_74e0_0000_0000,
        0xc064_4140_0000_0000,
        0xc08d_a13c_0000_0000,
        0x406c_cfb0_0000_0000,
        0x4065_6ab0_0000_0000,
        0x407d_8cc0_0000_0000,
        0xc086_55fa_0000_0000,
        0xc07c_d1bc_0000_0000,
        0x4080_e77e_0000_0000,
        0x4084_ef84_0000_0000,
        0xc088_f0c6_0000_0000,
        0x4071_f0a8_0000_0000,
        0xc06a_6ae8_0000_0000,
        0x407c_f788_0000_0000,
        0x407a_f788_0000_0000,
    ],
    &[
        0x3ff8_0000_0000_0000,
        0xc022_0000_0000_0000,
        0xc00c_0000_0000_0000,
        0xc01c_0000_0000_0000,
        0xc022_8000_0000_0000,
        0x4000_0000_0000_0000,
        0x4026_8000_0000_0000,
        0xbff8_0000_0000_0000,
        0xc00e_0000_0000_0000,
        0x4000_0000_0000_0000,
        0x4017_0000_0000_0000,
        0xc029_0000_0000_0000,
        0x4020_0000_0000_0000,
        0x4014_0000_0000_0000,
        0xc017_0000_0000_0000,
        0xc010_0000_0000_0000,
        0xc028_0000_0000_0000,
        0x4012_0000_0000_0000,
        0xc022_0000_0000_0000,
        0x4025_0000_0000_0000,
        0x3ff8_0000_0000_0000,
        0x4014_0000_0000_0000,
        0x4020_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x3ff4_0000_0000_0000,
        0x4027_8000_0000_0000,
        0x401f_0000_0000_0000,
        0x4029_0000_0000_0000,
        0x4019_0000_0000_0000,
        0xc004_0000_0000_0000,
        0xc027_0000_0000_0000,
        0xc018_0000_0000_0000,
        0xbff8_0000_0000_0000,
        0xc022_0000_0000_0000,
        0x4026_8000_0000_0000,
        0x4022_0000_0000_0000,
        0x4019_0000_0000_0000,
        0x4010_0000_0000_0000,
        0x401e_0000_0000_0000,
        0x4004_0000_0000_0000,
        0x3ffc_0000_0000_0000,
        0x4022_8000_0000_0000,
        0x401a_0000_0000_0000,
        0x4022_0000_0000_0000,
        0xc026_8000_0000_0000,
        0xc01f_0000_0000_0000,
        0xc01b_0000_0000_0000,
        0x400c_0000_0000_0000,
        0xc022_8000_0000_0000,
        0xc01b_0000_0000_0000,
    ],
    &[
        0xc088_dad8_0000_0000,
        0x406f_0760_0000_0000,
        0x408f_2a80_0000_0000,
        0x4075_9960_0000_0000,
        0xc084_4c28_0000_0000,
        0x4084_8140_0000_0000,
        0xc07c_e170_0000_0000,
        0x408f_e578_0000_0000,
        0x4078_6140_0000_0000,
        0x4073_d9d0_0000_0000,
        0xc076_2be0_0000_0000,
        0xc064_1e80_0000_0000,
        0x4054_8cc0_0000_0000,
        0x406d_2900_0000_0000,
        0x4088_69c0_0000_0000,
        0x407f_d8c0_0000_0000,
        0x4087_3310_0000_0000,
        0x4070_fd00_0000_0000,
        0xc073_2480_0000_0000,
        0x4083_5838_0000_0000,
        0x4083_7788_0000_0000,
        0xc080_04f0_0000_0000,
        0xc07b_d960_0000_0000,
        0x407e_d900_0000_0000,
        0x4061_8c40_0000_0000,
        0xc080_6198_0000_0000,
        0xc060_8280_0000_0000,
        0x408b_0608_0000_0000,
        0x4047_1e00_0000_0000,
        0x4062_de40_0000_0000,
        0xc088_87b8_0000_0000,
        0x408a_5838_0000_0000,
        0xc080_2bf0_0000_0000,
        0xc087_ea70_0000_0000,
        0xc061_70a0_0000_0000,
        0xc06f_bec0_0000_0000,
        0x4081_9f90_0000_0000,
        0xc088_bf68_0000_0000,
        0x408f_63c8_0000_0000,
        0xc08d_96e8_0000_0000,
        0xc083_8550_0000_0000,
        0xc070_bc50_0000_0000,
        0x4084_3dd0_0000_0000,
        0xc084_f4c8_0000_0000,
        0xc08e_8430_0000_0000,
        0xc083_6000_0000_0000,
        0x408b_1a78_0000_0000,
        0x4084_85a8_0000_0000,
        0xc036_d600_0000_0000,
        0x4077_6270_0000_0000,
        0x4065_a6c0_0000_0000,
        0xc08c_7ba0_0000_0000,
        0xc08f_e6a0_0000_0000,
        0xc08e_4b48_0000_0000,
        0x4061_8640_0000_0000,
        0x4077_fa80_0000_0000,
        0xc069_5760_0000_0000,
        0x4075_d6d0_0000_0000,
        0x407c_ec60_0000_0000,
        0xc051_3280_0000_0000,
    ],
];
fn bulk_inputs() -> Vec<Vec<u64>> {
    let mut inputs: Vec<Vec<u64>> = BULK_INPUTS.iter().map(|v| v.to_vec()).collect();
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
    inputs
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
