//! `risk-ratios`: annualized risk-adjusted return ratios per frequency.
//!
//! Points come from the shared [`curve`] ingest; returns are `r_i`.
//! `n` counts returns, `freq` is [`curve::annual_freq`], and
//! `rf_pp = rf/freq` is the per-period risk-free rate. Ratios are
//! f64 rounded to 6 decimals; a measure below its point-count floor
//! renders null, never a confident number from a thin sample. The
//! sample sd is the `risk-series` engine ÷(n−1), reused verbatim.

use crate::dates;
use crate::json::Value;
use crate::target::{Params, RowRef, Target};
use crate::targets::curve::{self, sorted_dedup, volatility};

pub struct RiskRatios {
    rf: f64,
    rf_given: bool,
    curve: curve::Curve,
}

impl RiskRatios {
    pub fn new(params: &mut Params) -> Option<Self> {
        let rf = params.take_f64("rf", -0.5, 0.5).ok()?;
        Some(RiskRatios {
            rf: rf.unwrap_or(0.0),
            rf_given: rf.is_some(),
            curve: curve::Curve::new(),
        })
    }
}

impl Target for RiskRatios {
    fn name(&self) -> &'static str {
        "risk-ratios"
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
        let mut series = Vec::new();
        let mut notes = vec![Value::Str(
            "ratios are f64 rounded to 6 decimals; a measure below its point-count floor is null"
                .to_string(),
        )];
        let mut duplicates = 0usize;
        for (frequency, raw) in &self.curve.points {
            let pts = sorted_dedup(raw);
            duplicates += raw.len() - pts.len();
            let mut members = vec![
                ("frequency".to_string(), Value::Str(frequency.to_string())),
                ("points".to_string(), Value::Num(pts.len().to_string())),
                ("from".to_string(), Value::Str(pts[0].date.clone())),
                (
                    "to".to_string(),
                    Value::Str(pts[pts.len() - 1].date.clone()),
                ),
            ];
            members.extend(self.ratios(frequency, &pts));
            series.push(Value::Obj(members));
        }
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

/// Drawdown episode depths (negative peak-to-trough ratios); an
/// episode that never recovers contributes its trough depth.
fn episodes(pts: &[curve::Point]) -> Vec<f64> {
    let mut out = Vec::new();
    let Some(first) = pts.first() else {
        return out;
    };
    let mut peak = first.equity;
    let mut below = false;
    let mut trough = first.equity;
    for p in pts.iter().skip(1) {
        if p.equity < peak {
            below = true;
            trough = trough.min(p.equity);
        } else if below {
            out.push(trough.to_f64() / peak.to_f64() - 1.0);
            below = false;
        }
        if p.equity > peak {
            peak = p.equity;
        }
    }
    if below {
        out.push(trough.to_f64() / peak.to_f64() - 1.0);
    }
    out
}

impl RiskRatios {
    fn ratios(&self, frequency: &str, pts: &[curve::Point]) -> Vec<(String, Value)> {
        use crate::json::ratio;
        let freq = curve::annual_freq(frequency, pts);
        let rets: Vec<f64> = pts
            .windows(2)
            .map(|w| w[1].equity.to_f64() / w[0].equity.to_f64() - 1.0)
            .collect();
        let n = rets.len();
        let rf_pp = self.rf / freq;
        let cum: f64 = rets.iter().map(|r| 1.0 + r).product();
        let big: f64 = (1.0 + self.rf).powf(n as f64 / freq);
        let n_ok = n >= 2;
        let ra = n_ok.then_some(cum.powf(freq / n as f64) - 1.0);
        let vol = volatility(pts, freq);
        let sharpe = match (ra, vol) {
            (Some(a), Some(v)) if v > 0.0 => Some((a - self.rf) / v),
            _ => None,
        };
        let devs: Vec<f64> = rets.iter().map(|r| (r - rf_pp).min(0.0)).collect();
        let dn1 = n.saturating_sub(1).max(1) as f64;
        let dsd = (devs.iter().map(|d| d * d).sum::<f64>() / dn1).sqrt() * freq.sqrt();
        let sortino = match ra {
            Some(a) if n_ok && devs.iter().filter(|d| **d < 0.0).count() >= 2 && dsd > 0.0 => {
                Some((a - self.rf) / dsd)
            }
            _ => None,
        };
        let num: f64 = rets.iter().map(|r| (r - rf_pp).max(0.0)).sum();
        let den: f64 = rets.iter().map(|r| (rf_pp - r).max(0.0)).sum();
        let omega = (den > 0.0).then_some(num / den);
        let deps = episodes(pts);
        let max_dd = deps.iter().cloned().fold(f64::NAN, f64::min).abs();
        let mean_dd = if deps.is_empty() {
            0.0
        } else {
            deps.iter().map(|d| d.abs()).sum::<f64>() / deps.len() as f64
        };
        let calmar = match ra {
            Some(a) if a > 0.0 && !deps.is_empty() && max_dd > 0.0 => Some(a / max_dd),
            _ => None,
        };
        let sterling = match ra {
            Some(a) if !deps.is_empty() => Some(a / ((max_dd + mean_dd) / 2.0)),
            _ => None,
        };
        let burke = match ra {
            Some(a) if !deps.is_empty() => {
                Some(a / (deps.iter().map(|d| d * d).sum::<f64>() / deps.len() as f64).sqrt())
            }
            _ => None,
        };
        let mut k_ratio = None;
        let mut ulcer = None;
        let mut tus = None;
        if n >= 2 && pts.len() >= 2 {
            let mut peak = pts[0].equity;
            let mut under_days = 0i64;
            let mut below = 0usize;
            for w in pts.windows(2) {
                if w[1].equity < peak {
                    let (a, b) = (
                        dates::iso_to_days(&w[0].date).unwrap_or_default(),
                        dates::iso_to_days(&w[1].date).unwrap_or_default(),
                    );
                    under_days += (b - a).max(0);
                    below += 1;
                }
                peak = peak.max(w[1].equity);
            }
            let span = dates::iso_to_days(&pts[pts.len() - 1].date).unwrap_or_default()
                - dates::iso_to_days(&pts[0].date).unwrap_or_default();
            if under_days > 0 && span > 0 {
                if let Some(a) = ra {
                    k_ratio = Some(a / (under_days as f64 / span as f64));
                }
            }
            peak = pts[0].equity;
            let mut sq = Vec::with_capacity(pts.len());
            for p in pts {
                peak = peak.max(p.equity);
                let u = p.equity.to_f64() / peak.to_f64() - 1.0;
                sq.push(u * u);
            }
            ulcer = Some((sq.iter().sum::<f64>() / sq.len() as f64).sqrt() * freq.sqrt());
            tus = Some(below as f64 / (pts.len() - 1) as f64);
        }
        let upr = match (ra, ulcer) {
            (Some(a), Some(u)) if u > 0.0 => Some((a - self.rf) / u),
            _ => None,
        };
        let sse = if n_ok {
            let mean = rets.iter().sum::<f64>() / n as f64;
            let sd =
                (rets.iter().map(|r| (r - mean) * (r - mean)).sum::<f64>() / (n - 1) as f64).sqrt();
            if sd > 0.0 {
                let sp = (mean - rf_pp) / sd;
                Some(freq.sqrt() * ((1.0 + 0.5 * sp * sp) / (n - 1) as f64).sqrt())
            } else {
                None
            }
        } else {
            None
        };
        let years = n as f64 / freq;
        let (erc, era) = if n >= 1 && years > 0.0 {
            (
                Some(cum - big),
                Some(cum.powf(1.0 / years) - (1.0 + self.rf).powf(1.0 / years)),
            )
        } else {
            (None, None)
        };
        vec![
            ("return_annualized".to_string(), ratio(ra)),
            ("volatility_annualized".to_string(), ratio(vol)),
            ("sharpe_annualized".to_string(), ratio(sharpe)),
            ("sortino_annualized".to_string(), ratio(sortino)),
            ("omega".to_string(), ratio(omega)),
            ("calmar".to_string(), ratio(calmar)),
            ("sterling".to_string(), ratio(sterling)),
            ("burke".to_string(), ratio(burke)),
            ("k_ratio".to_string(), ratio(k_ratio)),
            ("ulcer_index".to_string(), ratio(ulcer)),
            ("ulcer_performance_ratio".to_string(), ratio(upr)),
            ("time_under_water".to_string(), ratio(tus)),
            ("sharpe_std_error".to_string(), ratio(sse)),
            ("excess_return_cum".to_string(), ratio(erc)),
            ("excess_return_annualized".to_string(), ratio(era)),
        ]
    }
}
