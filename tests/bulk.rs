//! Tests of the bulk statistics types: summary, limits, histogram, groups and options.
use ricemath_core::Fraction;
use ricemath_core::bulk::{
    BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};

/// Deterministic test data: a fixed 64-bit generator, values in -50 .. 50 with some failed rows.
fn data(n: usize) -> Vec<Option<f64>> {
    let mut state = 12345_u64;
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let x = f64::from(u32::try_from((state >> 11) % 100_000).unwrap()) / 1000.0 - 50.0;
            if state % 17 == 0 { None } else { Some(x) }
        })
        .collect()
}

fn summarize(rows: &[Option<f64>], first_row: u64) -> RunningSummary {
    let mut s = RunningSummary::new();
    for (i, v) in rows.iter().enumerate() {
        match v {
            Some(x) => s.push(first_row + i as u64, *x),
            None => s.push_failed(),
        }
    }
    s
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs()).max(1e-300)
}

#[test]
fn one_two_three_and_one_failed_row() {
    let mut s = RunningSummary::new();
    s.push(0, 1.0);
    s.push(1, 2.0);
    s.push_failed();
    s.push(2, 3.0);
    assert_eq!((s.count(), s.failed()), (3, 1));
    assert_eq!(s.mean(), Some(2.0));
    assert_eq!(s.variance(), Some(1.0));
    assert_eq!(s.std_dev(), Some(1.0));
    assert_eq!(s.max(), Some((2, 3.0)));
    assert_eq!(s.min(), Some((0, 1.0)));
}

#[test]
fn rows_start_at_0_and_the_largest_has_row_2_in_bulk_statistics() {
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    for (row, v) in [Some(1.0), Some(2.0), None, Some(3.0)]
        .into_iter()
        .enumerate()
    {
        stats.record(row as u64, v).unwrap();
    }
    // The failed row 2 has no value; 3.0 sits in row 3 here.
    assert_eq!((s.count(), s.failed()), (3, 1));
    assert_eq!(s.max(), Some((3, 3.0)));
}

#[test]
fn chunk_size_does_not_change_one_bit() {
    let rows = data(1000);
    let whole = {
        let mut s = RunningSummary::new();
        let mut h_bins = [0_u64; 10];
        let mut h = Histogram::new(-50.0, 50.0, &mut h_bins).unwrap();
        let mut lim = [LimitCount::new(0.0)];
        let mut stats = BulkStatistics {
            summary: Some(&mut s),
            limits: &mut lim,
            histogram: Some(&mut h),
            groups: None,
        };
        for (i, v) in rows.iter().enumerate() {
            stats.record(i as u64, *v).unwrap();
        }
        (s, h_bins, lim[0])
    };
    for size in [1, 7, 64, 999] {
        let mut s = RunningSummary::new();
        let mut h_bins = [0_u64; 10];
        let mut h = Histogram::new(-50.0, 50.0, &mut h_bins).unwrap();
        let mut lim = [LimitCount::new(0.0)];
        let mut stats = BulkStatistics {
            summary: Some(&mut s),
            limits: &mut lim,
            histogram: Some(&mut h),
            groups: None,
        };
        for (c, chunk) in rows.chunks(size).enumerate() {
            for (i, v) in chunk.iter().enumerate() {
                stats.record((c * size + i) as u64, *v).unwrap();
            }
        }
        assert_eq!(s.mean().map(f64::to_bits), whole.0.mean().map(f64::to_bits));
        assert_eq!(
            s.variance().map(f64::to_bits),
            whole.0.variance().map(f64::to_bits)
        );
        assert_eq!(s, whole.0);
        assert_eq!(h_bins, whole.1);
        assert_eq!(lim[0], whole.2);
    }
}

#[test]
fn merge_agrees_with_one_pass() {
    let rows = data(1000);
    let one = summarize(&rows, 0);
    for cut in [0, 1, 2, 333, 999, 1000] {
        let mut a = summarize(&rows[..cut], 0);
        let b = summarize(&rows[cut..], cut as u64);
        a.merge(&b);
        assert_eq!(a.count(), one.count());
        assert_eq!(a.failed(), one.failed());
        assert_eq!(a.min(), one.min());
        assert_eq!(a.max(), one.max());
        assert!(close(a.mean().unwrap(), one.mean().unwrap(), 1e-12));
        assert!(close(a.variance().unwrap(), one.variance().unwrap(), 1e-12));
    }
}

#[test]
fn merge_of_empty_parts() {
    let mut a = RunningSummary::new();
    a.merge(&RunningSummary::new());
    assert_eq!(a, RunningSummary::new());
    let mut b = RunningSummary::new();
    b.push(3, 2.5);
    b.push_failed();
    let mut c = RunningSummary::new();
    c.merge(&b);
    assert_eq!(c, b);
    b.merge(&RunningSummary::new());
    assert_eq!(b, c);
    let mut f = RunningSummary::new();
    f.push_failed();
    f.merge(&c);
    assert_eq!((f.count(), f.failed(), f.mean()), (1, 2, Some(2.5)));
}

#[test]
fn ties_go_to_the_first_row_also_in_a_merge() {
    let mut s = RunningSummary::new();
    s.push(5, 1.0);
    s.push(6, 1.0);
    assert_eq!((s.min(), s.max()), (Some((5, 1.0)), Some((5, 1.0))));
    let (mut a, mut b) = (RunningSummary::new(), RunningSummary::new());
    b.push(2, 1.0);
    a.push(9, 1.0);
    a.merge(&b);
    assert_eq!((a.min(), a.max()), (Some((2, 1.0)), Some((2, 1.0))));
    let mut late = RunningSummary::new();
    late.push(20, 1.0);
    a.merge(&late);
    assert_eq!(a.max(), Some((2, 1.0)));
}

#[test]
fn all_rows_failed_and_one_row() {
    let mut s = RunningSummary::new();
    s.push(0, f64::NAN);
    s.push(1, f64::INFINITY);
    s.push(2, f64::NEG_INFINITY);
    s.push_failed();
    assert_eq!((s.count(), s.failed()), (0, 4));
    assert_eq!(
        (s.mean(), s.variance(), s.std_dev(), s.min(), s.max()),
        (None, None, None, None, None)
    );
    s.push(7, -2.0);
    assert_eq!(
        (s.mean(), s.variance(), s.min(), s.max()),
        (Some(-2.0), None, Some((7, -2.0)), Some((7, -2.0)))
    );
    s.reset();
    assert_eq!(s, RunningSummary::default());
}

#[test]
fn f32_is_widened_exactly() {
    let mut s = RunningSummary::new();
    s.push_f32(0, 0.1_f32);
    assert_eq!(
        s.mean().map(f64::to_bits),
        Some(f64::from(0.1_f32).to_bits())
    );
}

#[test]
fn oracle_of_exact_fractions() {
    let mut rows = 0;
    for line in include_str!("fixtures/bulk_summary.tsv").lines() {
        if line.starts_with('#') || line.starts_with("n\t") {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let mut s = RunningSummary::new();
        for (i, hex) in f[1].split(',').enumerate() {
            s.push(
                i as u64,
                f64::from_bits(u64::from_str_radix(hex, 16).unwrap()),
            );
        }
        let frac = |n: &str, d: &str| {
            Fraction::new(n.parse().unwrap(), d.parse().unwrap())
                .unwrap()
                .to_float::<f64>()
                .unwrap()
        };
        assert_eq!(s.count(), f[0].parse::<u64>().unwrap());
        let (mean, var) = (frac(f[2], f[3]), frac(f[4], f[5]));
        assert!(close(s.mean().unwrap(), mean, 1e-13) || (s.mean().unwrap() - mean).abs() < 1e-13);
        assert!(
            close(s.variance().unwrap(), var, 1e-12) || (s.variance().unwrap() - var).abs() < 1e-12
        );
        rows += 1;
    }
    assert_eq!(rows, 9);
}

#[test]
fn values_near_1e150() {
    let mut s = RunningSummary::new();
    for (i, x) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        s.push(i as u64, x * 1e150);
    }
    assert!(close(s.mean().unwrap(), 2e150, 1e-15));
    assert!(close(s.variance().unwrap(), 1e300, 1e-14));
    assert!(close(s.std_dev().unwrap(), 1e150, 1e-14));
}

#[test]
fn limit_count_counts_and_refuses_another_limit() {
    let mut c = LimitCount::new(1.0);
    for x in [0.5, 1.0, 2.0, f64::NAN] {
        c.push(x);
    }
    assert_eq!((c.below, c.at_or_above), (1, 2));
    let mut d = LimitCount::new(1.0);
    d.push(-1.0);
    c.merge(&d).unwrap();
    assert_eq!((c.below, c.at_or_above), (2, 2));
    assert_eq!(
        c.merge(&LimitCount::new(1.5)),
        Err(BulkError::LimitMismatch)
    );
    assert_eq!((c.below, c.at_or_above), (2, 2));
}

#[test]
fn histogram_bins_merge_and_errors() {
    let mut empty: [u64; 0] = [];
    assert_eq!(
        Histogram::new(0.0, 1.0, &mut empty).unwrap_err(),
        BulkError::BadHistogram
    );
    let mut one = [0_u64; 1];
    assert!(Histogram::new(1.0, 1.0, &mut one).is_err());
    assert!(Histogram::new(f64::NAN, 1.0, &mut one).is_err());
    assert!(Histogram::new(-f64::MAX, f64::MAX, &mut one).is_err());
    let (mut x, mut y, mut z) = ([9_u64; 4], [0_u64; 4], [0_u64; 5]);
    let mut a = Histogram::new(0.0, 4.0, &mut x).unwrap();
    let mut b = Histogram::new(0.0, 4.0, &mut y).unwrap();
    let c = Histogram::new(0.0, 4.0, &mut z).unwrap();
    for v in [-1.0, 0.0, 0.99, 1.0, 3.999, 4.0, f64::NAN] {
        a.push(v);
    }
    b.push(2.5);
    b.push(10.0);
    assert_eq!(a.merge(&c), Err(BulkError::EdgesMismatch));
    assert_eq!(
        a.merge(&Histogram::new(0.0, 5.0, &mut [0; 4]).unwrap()),
        Err(BulkError::EdgesMismatch)
    );
    a.merge(&b).unwrap();
    assert_eq!(a.counts(), &[2, 1, 1, 1]);
    assert_eq!((a.below(), a.above(), a.bins()), (1, 2, 4));
}

#[test]
fn quantile_bounds_hold_the_exact_median() {
    let rows = data(1001);
    let mut values: Vec<f64> = rows.iter().flatten().copied().collect();
    let mut bins = [0_u64; 37];
    let mut h = Histogram::new(-50.0, 50.0, &mut bins).unwrap();
    for v in &values {
        h.push(*v);
    }
    values.sort_by(f64::total_cmp);
    for permille in [0_u32, 100, 500, 900, 1000] {
        let q = f64::from(permille) / 1000.0;
        let rank = (usize::try_from(permille).unwrap() * values.len())
            .div_ceil(1000)
            .clamp(1, values.len());
        let exact = values.get(rank - 1).copied().unwrap();
        let (lo, hi) = h.quantile_bounds(q).unwrap();
        assert!(
            lo <= exact && exact < hi.max(lo + f64::MIN_POSITIVE),
            "q {q}: {lo} {exact} {hi}"
        );
    }
    assert_eq!(h.quantile_bounds(-0.1), None);
    assert_eq!(h.quantile_bounds(1.1), None);
    assert_eq!(h.quantile_bounds(f64::NAN), None);
}

#[test]
fn quantile_bounds_outside_the_bins_and_empty() {
    let mut bins = [0_u64; 2];
    let mut h = Histogram::new(0.0, 2.0, &mut bins).unwrap();
    assert_eq!(h.quantile_bounds(0.5), None);
    h.push(-1.0);
    h.push(-2.0);
    h.push(1.0);
    assert_eq!(h.quantile_bounds(0.5), None);
    assert_eq!(h.quantile_bounds(1.0), Some((1.0, 2.0)));
    h.push(5.0);
    h.push(6.0);
    assert_eq!(h.quantile_bounds(1.0), None);
}

#[test]
fn default_options_store_nothing_and_never_fail() {
    let mut stats = BulkStatistics::default();
    assert!(stats.check().is_ok());
    for row in 0..5_u32 {
        let row = u64::from(row);
        assert_eq!(stats.record(row, Some(1.5)), Ok(()));
        assert_eq!(stats.record(row, None), Ok(()));
        assert_eq!(stats.record(row, Some(f64::NAN)), Ok(()));
    }
}

#[test]
fn groups_fill_and_a_bad_group_number_is_found_before_the_run() {
    let ids = [0_u32, 1, 0, 1];
    let mut sums = [RunningSummary::new(); 2];
    let mut all = RunningSummary::new();
    {
        let mut stats = BulkStatistics {
            summary: Some(&mut all),
            groups: Some(Groups {
                ids: &ids,
                summaries: &mut sums,
            }),
            ..Default::default()
        };
        assert!(stats.check().is_ok());
        for (row, v) in [Some(1.0), Some(10.0), Some(3.0), None]
            .into_iter()
            .enumerate()
        {
            stats.record(row as u64, v).unwrap();
        }
        assert_eq!(
            stats.record(4, Some(1.0)),
            Err(BulkError::RowOutOfRange { row: 4 })
        );
    }
    assert_eq!((sums[0].count(), sums[0].mean()), (2, Some(2.0)));
    assert_eq!((sums[1].count(), sums[1].failed()), (1, 1));
    assert_eq!(all.count(), 3);
    let mut sums = [RunningSummary::new(); 2];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &[0, 1, 2],
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    assert_eq!(stats.check(), Err(BulkError::GroupOutOfRange { row: 2 }));
    assert_eq!(
        stats.record(2, Some(1.0)),
        Err(BulkError::GroupOutOfRange { row: 2 })
    );
}

#[test]
fn error_text_is_stable() {
    assert_eq!(format!("{}", BulkError::LimitMismatch), "limit_mismatch");
    assert_eq!(
        format!("{}", BulkError::GroupOutOfRange { row: 3 }),
        "group_out_of_range: row 3"
    );
}
