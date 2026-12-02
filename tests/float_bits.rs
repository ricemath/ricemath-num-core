use ricemath_core::{BaseFloat, Float, Scalar};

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
    assert_eq!(
        f32::from_work(midpoint + f64::EPSILON).to_bits(),
        1.0_f32.to_bits() + 1
    );
    for x in [0.0_f64, -0.0, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY] {
        assert_eq!(x.to_work().to_bits(), x.to_bits());
        assert_eq!(f64::from_work(x).to_bits(), x.to_bits());
    }
}
