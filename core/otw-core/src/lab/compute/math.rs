//! The little math the Lab adds where the quant module has none: the trend state of a close
//! series, the volatility regime word, standardised feature vectors and the distance between
//! two of them, and the score that ranks similar assets. Pure functions.

/// Where a close series stands against its moving averages.
#[derive(Debug, Clone, PartialEq)]
pub struct Trend {
    /// `up`, `down`, `range`, or `n/a` when the series is too short.
    pub state: &'static str,
    pub short_period: usize,
    pub long_period: usize,
    pub sma_short: Option<f64>,
    pub sma_long: Option<f64>,
    /// Last close over the long average, minus one.
    pub close_vs_long: Option<f64>,
}

fn sma_last(xs: &[f64], n: usize) -> Option<f64> {
    (n > 0 && xs.len() >= n).then(|| xs[xs.len() - n..].iter().sum::<f64>() / n as f64)
}

/// The trend of `closes`: averages of 50 and 200 periods, shorter on a short series (a
/// quarter and a half of it), none under 20 closes. `up` when the last close is above the
/// long average and the short one is above it too, `down` for the mirror, `range` otherwise.
pub fn trend(closes: &[f64]) -> Trend {
    let n = closes.len();
    let long = 200.min(n / 2);
    let short = 50.min(n / 4);
    if n < 20 || short < 5 {
        return Trend { state: "n/a", short_period: 0, long_period: 0, sma_short: None, sma_long: None, close_vs_long: None };
    }
    let last = closes[n - 1];
    let (s, l) = (sma_last(closes, short), sma_last(closes, long));
    let state = match (s, l) {
        (Some(s), Some(l)) if last > l && s > l => "up",
        (Some(s), Some(l)) if last < l && s < l => "down",
        _ => "range",
    };
    Trend {
        state,
        short_period: short,
        long_period: long,
        sma_short: s,
        sma_long: l,
        close_vs_long: l.filter(|l| *l > 0.0).map(|l| last / l - 1.0),
    }
}

/// The word for a volatility percentile rank (0..1) within its own history.
pub fn vol_regime(rank: Option<f64>) -> &'static str {
    match rank {
        Some(r) if r < 1.0 / 3.0 => "low",
        Some(r) if r < 2.0 / 3.0 => "normal",
        Some(_) => "high",
        None => "n/a",
    }
}

/// Each column of `rows` as z-scores across the rows that have it. A column with no spread
/// reads 0 everywhere it is present.
pub fn standardise(rows: &[Vec<Option<f64>>]) -> Vec<Vec<Option<f64>>> {
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut out: Vec<Vec<Option<f64>>> = rows.iter().map(|r| vec![None; r.len()]).collect();
    for j in 0..width {
        let vals: Vec<f64> = rows.iter().filter_map(|r| r.get(j).copied().flatten()).filter(|x| x.is_finite()).collect();
        if vals.is_empty() {
            continue;
        }
        let mean = vals.iter().sum::<f64>() / vals.len() as f64;
        let var = vals.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / vals.len() as f64;
        let sd = var.sqrt();
        for (i, r) in rows.iter().enumerate() {
            if let Some(Some(x)) = r.get(j).copied().filter(|v| v.is_some_and(f64::is_finite)) {
                out[i][j] = Some(if sd > 0.0 { (x - mean) / sd } else { 0.0 });
            }
        }
    }
    out
}

/// Root mean square difference between two standardised vectors over the features both
/// have; `None` under three shared features.
pub fn distance(a: &[Option<f64>], b: &[Option<f64>]) -> Option<f64> {
    let d: Vec<f64> = a.iter().zip(b).filter_map(|(x, y)| Some((x.as_ref()? - y.as_ref()?).powi(2))).collect();
    (d.len() >= 3).then(|| (d.iter().sum::<f64>() / d.len() as f64).sqrt())
}

/// The similarity score, higher is closer: correlation mapped to 0..1, `1 / (1 + distance)`,
/// or the mean of both. `None` when the method's inputs are missing.
pub fn score(method: &str, correlation: Option<f64>, distance: Option<f64>) -> Option<f64> {
    let c = correlation.map(|c| (c + 1.0) / 2.0);
    let d = distance.map(|d| 1.0 / (1.0 + d));
    match method {
        "correlation" => c,
        "features" => d,
        _ => match (c, d) {
            (Some(c), Some(d)) => Some((c + d) / 2.0),
            (one, other) => one.or(other),
        },
    }
}

/// The median of the finite values, `None` for none.
pub fn median(xs: &[f64]) -> Option<f64> {
    let mut v: Vec<f64> = xs.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

pub fn mean(xs: &[f64]) -> Option<f64> {
    let v: Vec<f64> = xs.iter().copied().filter(|x| x.is_finite()).collect();
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rising_series_trends_up_a_falling_one_down() {
        let up: Vec<f64> = (0..300).map(|i| 100.0 + i as f64).collect();
        let t = trend(&up);
        assert_eq!(t.state, "up");
        assert_eq!((t.short_period, t.long_period), (50, 150));
        // Long average of the last 150 closes 250..399 is 324.5; last close 399.
        assert!((t.sma_long.unwrap() - 324.5).abs() < 1e-9);
        assert!((t.close_vs_long.unwrap() - (399.0 / 324.5 - 1.0)).abs() < 1e-12);
        let down: Vec<f64> = up.iter().rev().copied().collect();
        assert_eq!(trend(&down).state, "down");
        // A bounce above the long average while the short one is still below it.
        let bounce: Vec<f64> = (0..100).map(|i| if i < 60 { 120.0 } else if i < 99 { 100.0 } else { 115.0 }).collect();
        let t = trend(&bounce);
        assert_eq!(t.state, "range");
        assert!((t.sma_long.unwrap() - 104.3).abs() < 1e-9 && (t.sma_short.unwrap() - 100.6).abs() < 1e-9);
        assert_eq!(trend(&[1.0; 10]).state, "n/a");
    }

    #[test]
    fn regimes_split_the_rank_in_thirds() {
        assert_eq!(vol_regime(Some(0.1)), "low");
        assert_eq!(vol_regime(Some(0.5)), "normal");
        assert_eq!(vol_regime(Some(0.9)), "high");
        assert_eq!(vol_regime(None), "n/a");
    }

    #[test]
    fn standardised_columns_have_zero_mean_and_unit_spread() {
        let rows = vec![vec![Some(1.0), Some(5.0)], vec![Some(3.0), Some(5.0)], vec![Some(5.0), None]];
        let z = standardise(&rows);
        // Column 0: mean 3, population sd sqrt(8/3).
        let sd = (8.0f64 / 3.0).sqrt();
        assert!((z[0][0].unwrap() + 2.0 / sd).abs() < 1e-12);
        assert_eq!(z[1][0], Some(0.0));
        // Column 1 has no spread: 0 where present, absent stays absent.
        assert_eq!(z[0][1], Some(0.0));
        assert_eq!(z[2][1], None);
    }

    #[test]
    fn distance_is_rms_over_shared_features() {
        let a = [Some(0.0), Some(0.0), Some(0.0), None];
        let b = [Some(1.0), Some(-1.0), Some(1.0), Some(9.0)];
        assert!((distance(&a, &b).unwrap() - 1.0).abs() < 1e-12);
        assert_eq!(distance(&[Some(0.0), None, None], &[Some(1.0), Some(1.0), None]), None);
        assert_eq!(distance(&b, &b), Some(0.0));
    }

    #[test]
    fn scores_map_into_zero_one() {
        assert_eq!(score("correlation", Some(1.0), Some(3.0)), Some(1.0));
        assert_eq!(score("correlation", Some(-1.0), None), Some(0.0));
        assert_eq!(score("features", Some(0.2), Some(0.0)), Some(1.0));
        assert_eq!(score("features", Some(0.2), Some(1.0)), Some(0.5));
        assert_eq!(score("both", Some(0.0), Some(1.0)), Some(0.5));
        assert_eq!(score("both", None, Some(1.0)), Some(0.5));
        assert_eq!(score("both", None, None), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), Some(2.5));
        assert_eq!(mean(&[]), None);
    }
}
