//! `tail-risk`: VaR/CVaR levels per frequency on the shared curve.
//!
//! Excess returns `x_i = r_i - rf/freq`; quantiles are type-7 linear
//! interpolation; `z(a)` is the Acklam rational approximation plus two
//! Halley refinements on a series-computed standard normal CDF
//! (exact to ~1e-12 here). Levels default to {0.95, 0.99}; the
//! `alpha` knob adds one. `horizon` scales magnitude ratios by
//! sqrt(h) (iid assumption); `tail_ratio`, `skew` and
//! `excess_kurtosis` are shape measures and unscaled. Amounts are
//! ratios x final de-flowed equity, statement base currency. A
//! measure below its point-count floor renders null.

use crate::json::Value;
use crate::target::{Params, RowRef, Target};
use crate::targets::curve::{self, sorted_dedup};

pub struct TailRisk {
    rf: f64,
    rf_given: bool,
    horizon: f64,
    horizon_given: bool,
    alphas: Vec<f64>,
    curve: curve::Curve,
}

impl TailRisk {
    pub fn new(params: &mut Params) -> Option<Self> {
        let rf = params.take_f64("rf", -0.5, 0.5).ok()?;
        let alpha = params.take_f64("alpha", 0.5, 0.999).ok()?;
        if alpha.is_some_and(|a| a <= 0.5 || a >= 0.999) {
            return None;
        }
        let horizon = params.take_f64("horizon", 1.0, 252.0).ok()?;
        if horizon.is_some_and(|h| h.fract() != 0.0) {
            return None;
        }
        let mut alphas = vec![0.95, 0.99];
        if let Some(a) = alpha {
            if !alphas.contains(&a) {
                alphas.push(a);
                alphas.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
            }
        }
        Some(TailRisk {
            rf: rf.unwrap_or(0.0),
            rf_given: rf.is_some(),
            horizon: horizon.unwrap_or(1.0),
            horizon_given: horizon.is_some(),
            alphas,
            curve: curve::Curve::new(),
        })
    }
}

/// Standard normal CDF via the erf Maclaurin series (converges well
/// past the range this module needs; |x| <= 4 in practice).
fn phi(x: f64) -> f64 {
    if x < 0.0 {
        return 1.0 - phi(-x);
    }
    let z = x / std::f64::consts::SQRT_2;
    let mut term = z;
    let mut sum = z;
    let mut k = 1usize;
    while k < 200 {
        term *= -z * z / k as f64;
        let add = term / (2 * k + 1) as f64;
        sum += add;
        if add.abs() < 1e-18 * sum.abs() {
            break;
        }
        k += 1;
    }
    let erf = sum * 2.0 / std::f64::consts::PI.sqrt();
    0.5 * (1.0 + erf)
}

// Acklam published coefficients, kept at full published precision.
#[allow(clippy::excessive_precision)]
const A: [f64; 6] = [
    -3.969181010049740e+01,
    2.209460984245210e+02,
    -2.759285104469690e+02,
    1.383577518672690e+02,
    -3.066479806614720e+01,
    2.506628277459240e+00,
];
#[allow(clippy::excessive_precision)]
const B: [f64; 5] = [
    -5.447609879822410e+01,
    1.615858368580410e+02,
    -1.556989798598870e+02,
    6.680131188771970e+01,
    -1.328068155288570e+01,
];
#[allow(clippy::excessive_precision)]
const C: [f64; 6] = [
    -7.784894002430293e-03,
    -3.223964580411365e-01,
    -2.400758277161838e+00,
    -2.549732539343734e+00,
    4.374664141464968e+00,
    2.938163982698783e+00,
];
#[allow(clippy::excessive_precision)]
const D: [f64; 4] = [
    7.784695709041462e-03,
    3.224671290700398e-01,
    2.445134137142996e+00,
    3.754408661907416e+00,
];

/// Lower-tail rational approximation (Acklam), refined twice by
/// Halley on `phi`.
fn z(p: f64) -> f64 {
    if p > 0.5 {
        return -z(1.0 - p);
    }
    let mut x = if p < 0.02425 {
        let q = (-2.0 * p.ln()).sqrt();
        let n = ((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5];
        let d = ((D[0] * q + D[1]) * q + D[2]) * q + D[3];
        n / (d * q + 1.0)
    } else {
        let q = p - 0.5;
        let r = q * q;
        let n = ((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5];
        let d = (((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4];
        n * q / (d * r + 1.0)
    };
    for _ in 0..2 {
        let e = phi(x) - p;
        let u = e * (2.0 * std::f64::consts::PI).sqrt() * (0.5 * x * x).exp();
        x -= u / (1.0 + x * u / 2.0);
    }
    x
}

/// Type-7 (R default, numpy default) linear-interpolated quantile.
fn q7(xs: &[f64], p: f64) -> f64 {
    let n = xs.len();
    let i = p * (n - 1) as f64;
    let lo = i.floor() as usize;
    if lo + 1 >= n {
        return xs[n - 1];
    }
    xs[lo] + (i - lo as f64) * (xs[lo + 1] - xs[lo])
}

impl Target for TailRisk {
    fn name(&self) -> &'static str {
        "tail-risk"
    }

    fn on_file_begin(&mut self) {
        self.curve.file_begin();
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        self.curve.meta(key, value);
    }

    fn on_row(&mut self, row: &RowRef) {
        self.curve.row(row);
    }

    fn on_file_end(&mut self) {
        self.curve.file_end();
    }

    fn report(&self) -> Value {
        use crate::json::ratio;
        let mut series = Vec::new();
        let mut duplicates = 0usize;
        for (frequency, raw) in &self.curve.points {
            let pts = sorted_dedup(raw);
            duplicates += raw.len() - pts.len();
            let freq = curve::annual_freq(frequency, &pts);
            let rf_pp = self.rf / freq;
            let x: Vec<f64> = pts
                .windows(2)
                .map(|w| w[1].equity.to_f64() / w[0].equity.to_f64() - 1.0 - rf_pp)
                .collect();
            let n = x.len();
            let sh = self.horizon.sqrt();
            let mean = if n > 0 {
                x.iter().sum::<f64>() / n as f64
            } else {
                0.0
            };
            let sd = if n >= 2 {
                (x.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1) as f64).sqrt()
            } else {
                0.0
            };
            let (skew, kurt) = shape(x.as_slice(), n);
            let mut xs = x.clone();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let tail_ratio = if n >= 20 && q7(&xs, 0.05) != 0.0 {
                Some((q7(&xs, 0.95) / q7(&xs, 0.05)).abs())
            } else {
                None
            };
            let equity_last = pts.last().map(|p| p.equity.to_f64()).unwrap_or(0.0);
            let mut levels = Vec::new();
            for &alpha in &self.alphas {
                let p = 1.0 - alpha;
                let qa = if n >= 20 { q7(&xs, p) } else { f64::NAN };
                let hist = (n >= 20).then_some(-qa * sh);
                let chist = (n >= 20).then(|| {
                    let below: Vec<f64> = x.iter().cloned().filter(|v| *v <= qa).collect();
                    -below.iter().sum::<f64>() / below.len() as f64 * sh
                });
                let norm = (n >= 2 && sd > 0.0).then_some(-(mean + z(p) * sd) * sh);
                let cf = match (skew, kurt) {
                    (Some(g1), Some(g2)) if n >= 30 && sd > 0.0 => {
                        let zz = z(p);
                        let zcf =
                            zz + (zz * zz - 1.0) * g1 / 6.0 + (zz.powi(3) - 3.0 * zz) * g2 / 24.0
                                - (2.0 * zz.powi(3) - 5.0 * zz) * g1 * g1 / 36.0;
                        Some(-(mean + sd * zcf) * sh)
                    }
                    _ => None,
                };
                levels.push(Value::Obj(vec![
                    (
                        "alpha".to_string(),
                        Value::Num(crate::json::ratio_text(alpha)),
                    ),
                    ("var_hist_ratio".to_string(), ratio(hist)),
                    ("cvar_hist_ratio".to_string(), ratio(chist)),
                    ("var_norm_ratio".to_string(), ratio(norm)),
                    ("var_cf_ratio".to_string(), ratio(cf)),
                    (
                        "var_amount".to_string(),
                        ratio(hist.map(|v| v * equity_last)),
                    ),
                    (
                        "cvar_amount".to_string(),
                        ratio(chist.map(|v| v * equity_last)),
                    ),
                ]));
            }
            let mut members = vec![
                ("frequency".to_string(), Value::Str(frequency.to_string())),
                ("points".to_string(), Value::Num(pts.len().to_string())),
                ("from".to_string(), Value::Str(pts[0].date.clone())),
                (
                    "to".to_string(),
                    Value::Str(pts[pts.len() - 1].date.clone()),
                ),
            ];
            if self.horizon_given {
                members.push((
                    "horizon".to_string(),
                    Value::Num(crate::json::ratio_text(self.horizon)),
                ));
            }
            members.extend(vec![
                ("skew".to_string(), ratio(skew)),
                ("excess_kurtosis".to_string(), ratio(kurt)),
                ("tail_ratio".to_string(), ratio(tail_ratio)),
                ("levels".to_string(), Value::Arr(levels)),
            ]);
            series.push(Value::Obj(members));
        }
        let mut notes = vec![
            Value::Str(
                "amounts are ratios x final de-flowed equity, statement base currency".to_string(),
            ),
            Value::Str(
                "sqrt(horizon) scaling assumes iid; tail_ratio, skew and excess_kurtosis are shape measures and unscaled"
                    .to_string(),
            ),
            Value::Str("measures below the point-count floor are null".to_string()),
        ];
        if self.curve.skipped > 0 {
            notes.push(Value::Str(format!(
                "files skipped (no Ending Value, bad Period, unparsable value, or non-positive equity): {}",
                self.curve.skipped
            )));
        }
        if duplicates > 0 {
            notes.push(Value::Str(format!(
                "same-date points within a frequency, last kept: {duplicates}"
            )));
        }
        let mut frag = Vec::new();
        if self.rf_given {
            frag.push((
                "rf".to_string(),
                Value::Num(crate::json::ratio_text(self.rf)),
            ));
        }
        frag.push(("series".to_string(), Value::Arr(series)));
        frag.push(("notes".to_string(), Value::Arr(notes)));
        Value::Obj(frag)
    }
}

/// Adjusted Fisher-Pearson skew G1 (n>=3) and excess kurtosis G2 (n>=4).
fn shape(x: &[f64], n: usize) -> (Option<f64>, Option<f64>) {
    if n < 3 {
        return (None, None);
    }
    let mean = x.iter().sum::<f64>() / n as f64;
    let m2 = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n as f64;
    let m3 = x.iter().map(|v| (v - mean).powi(3)).sum::<f64>() / n as f64;
    if m2 <= 0.0 {
        return (None, None);
    }
    let g1 = m3 / m2.powi(3).sqrt();
    let skew = Some(g1 * ((n as f64 * (n as f64 - 1.0)).sqrt()) / (n as f64 - 2.0));
    let kurt = if n < 4 {
        None
    } else {
        let m4 = x.iter().map(|v| (v - mean).powi(4)).sum::<f64>() / n as f64;
        let g2 = m4 / (m2 * m2) - 3.0;
        Some(
            (n as f64 - 1.0) / ((n as f64 - 2.0) * (n as f64 - 3.0))
                * ((n as f64 + 1.0) * g2 + 6.0),
        )
    };
    (skew, kurt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acklam_z_matches_tables() {
        assert_eq!(crate::json::ratio_text(z(0.05)), "-1.644854");
        assert_eq!(crate::json::ratio_text(z(0.01)), "-2.326348");
        assert_eq!(crate::json::ratio_text(z(0.025)), "-1.959964");
        assert_eq!(crate::json::ratio_text(z(0.5)), "0");
    }

    #[test]
    fn q7_interpolates() {
        let xs = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(q7(&xs, 0.0), 1.0);
        assert_eq!(q7(&xs, 0.5), 2.5);
        assert_eq!(q7(&xs, 0.25), 1.75);
        assert_eq!(q7(&xs, 1.0), 4.0);
    }
}
