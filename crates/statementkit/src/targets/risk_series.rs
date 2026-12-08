//! `risk-series`: equity curve per frequency with volatility and drawdown.
//!
//! Points come from the shared [`curve`] ingest (one de-flowed point
//! per file, frequency-grouped). Volatility = sample stdev of simple
//! returns annualized by sqrt(periods per year): 252 for daily, mean
//! calendar spacing otherwise. Drawdown walks the same curve: peak
//! tracking, trough = min ratio, recovery = first point back at the
//! peak. Ratios are f64; equity stays exact decimal.

use crate::dates;
use crate::json::Value;
use crate::target::{RowRef, Target};
use crate::targets::curve::{self, sorted_dedup, volatility};

pub struct RiskSeries {
    curve: curve::Curve,
}

impl RiskSeries {
    pub fn new() -> Self {
        RiskSeries {
            curve: curve::Curve::new(),
        }
    }
}

impl Target for RiskSeries {
    fn name(&self) -> &'static str {
        "risk-series"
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
        let mut duplicates = 0usize;
        let mut notes = vec![Value::Str(
            "volatility and drawdown are f64 ratios rounded to 6 decimals".to_string(),
        )];
        for (frequency, raw) in &self.curve.points {
            let pts = sorted_dedup(raw);
            duplicates += raw.len() - pts.len();
            let vol = volatility(&pts, curve::annual_freq(frequency, &pts));
            let dd = drawdown(&pts);
            let mut members = vec![
                ("frequency".to_string(), Value::Str(frequency.to_string())),
                ("points".to_string(), Value::Num(pts.len().to_string())),
                ("from".to_string(), Value::Str(pts[0].date.clone())),
                (
                    "to".to_string(),
                    Value::Str(pts[pts.len() - 1].date.clone()),
                ),
                (
                    "equity".to_string(),
                    Value::Arr(
                        pts.iter()
                            .map(|p| {
                                Value::Obj(vec![
                                    ("date".to_string(), Value::Str(p.date.clone())),
                                    ("equity".to_string(), Value::num(&p.equity)),
                                ])
                            })
                            .collect(),
                    ),
                ),
                ("volatility_annualized".to_string(), crate::json::ratio(vol)),
                ("max_drawdown".to_string(), crate::json::ratio(dd.ratio)),
                (
                    "peak_date".to_string(),
                    match &dd.peak_date {
                        Some(d) => Value::Str(d.clone()),
                        None => Value::Null,
                    },
                ),
                (
                    "trough_date".to_string(),
                    match &dd.trough_date {
                        Some(d) => Value::Str(d.clone()),
                        None => Value::Null,
                    },
                ),
                (
                    "recovery_date".to_string(),
                    match &dd.recovery_date {
                        Some(d) => Value::Str(d.clone()),
                        None => Value::Null,
                    },
                ),
                (
                    "drawdown_duration_days".to_string(),
                    match dd.duration_days {
                        Some(d) => Value::Num(d.to_string()),
                        None => Value::Null,
                    },
                ),
            ];
            if *frequency != "daily" {
                members.push((
                    "note".to_string(),
                    Value::Str(format!(
                        "frequency {frequency} cannot see intra-period drawdown"
                    )),
                ));
            }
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
        Value::Obj(vec![
            ("series".to_string(), Value::Arr(series)),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

struct Dd {
    ratio: Option<f64>,
    peak_date: Option<String>,
    trough_date: Option<String>,
    recovery_date: Option<String>,
    duration_days: Option<i64>,
}

/// Walk the curve: track the running peak; worst equity/peak - 1 is
/// the trough; recovery is the first later point back at that peak.
fn drawdown(pts: &[curve::Point]) -> Dd {
    let empty = || Dd {
        ratio: None,
        peak_date: None,
        trough_date: None,
        recovery_date: None,
        duration_days: None,
    };
    if pts.len() < 2 {
        return empty();
    }
    let mut peak_idx = 0usize;
    let mut best: Option<(f64, usize, usize)> = None; // ratio, peak, trough
    for (i, p) in pts.iter().enumerate().skip(1) {
        if p.equity > pts[peak_idx].equity {
            peak_idx = i;
            continue;
        }
        let ratio = p.equity.to_f64() / pts[peak_idx].equity.to_f64() - 1.0;
        if best.is_none_or(|(b, _, _)| ratio < b) {
            best = Some((ratio, peak_idx, i));
        }
    }
    let Some((ratio, peak, trough)) = best else {
        return empty();
    };
    if ratio >= 0.0 {
        return empty();
    }
    let recovery = pts[trough + 1..]
        .iter()
        .find(|p| p.equity >= pts[peak].equity);
    let duration = recovery.map(|r| {
        dates::iso_to_days(&r.date).unwrap_or_default()
            - dates::iso_to_days(&pts[trough].date).unwrap_or_default()
    });
    Dd {
        ratio: Some(ratio),
        peak_date: Some(pts[peak].date.clone()),
        trough_date: Some(pts[trough].date.clone()),
        recovery_date: recovery.map(|r| r.date.clone()),
        duration_days: duration,
    }
}
