//! Shared equity-curve ingest: one de-flowed point per statement file,
//! grouped by frequency (derived from the file's Period); frequencies never mix.
//! Equity = `Ending Value` minus `Deposits & Withdrawals`, so funded
//! days are de-flowed before the walk. Moved verbatim from
//! `risk_series` for reuse by the measure targets.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::target::RowRef;

pub(crate) const SECTION: &str = "Change in Combined NAV";

#[derive(Clone)]
pub(crate) struct Point {
    pub date: String,
    pub equity: Dec,
}

/// Per-file accumulator feeding the frequency point map.
pub(crate) struct Curve {
    period: String,
    ending: Option<Dec>,
    flows: Dec,
    pub points: BTreeMap<&'static str, Vec<Point>>,
    pub skipped: usize,
}

impl Curve {
    pub fn new() -> Self {
        Curve {
            period: String::new(),
            ending: None,
            flows: Dec::ZERO,
            points: BTreeMap::new(),
            skipped: 0,
        }
    }

    pub fn file_begin(&mut self) {
        self.period.clear();
        self.ending = None;
        self.flows = Dec::ZERO;
    }

    pub fn meta(&mut self, key: &str, value: &str) {
        if key == "Period" {
            self.period = value.to_string();
        }
    }

    pub fn row(&mut self, row: &RowRef) {
        if row.title != SECTION {
            return;
        }
        let Some(field) = row.cell("Field") else {
            return;
        };
        if field != "Ending Value" && field != "Deposits & Withdrawals" {
            return;
        }
        let Some(raw) = row.cell("Value") else {
            return;
        };
        let Ok(v) = Dec::parse(raw) else {
            self.skipped += 1;
            return;
        };
        if field == "Ending Value" {
            self.ending = Some(v);
        } else {
            self.flows = v;
        }
    }

    pub fn file_end(&mut self) {
        let Some(ending) = self.ending else {
            self.skipped += 1;
            return;
        };
        let date = match dates::stated_period(&self.period) {
            Some((Some(d), _, false)) => ("daily", d),
            Some((Some(f), Some(t), true)) => (dates::frequency(&f, &t), t),
            _ => {
                self.skipped += 1;
                return;
            }
        };
        let equity = ending - self.flows;
        if equity <= Dec::ZERO {
            self.skipped += 1;
            return;
        }
        let (frequency, date) = date;
        self.points
            .entry(frequency)
            .or_default()
            .push(Point { date, equity });
    }
}

/// ISO dates sort lexicographically; stable sort keeps file order for
/// equal dates, of which the last one is kept.
pub(crate) fn sorted_dedup(raw: &[Point]) -> Vec<Point> {
    let mut pts = raw.to_vec();
    pts.sort_by(|a, b| a.date.cmp(&b.date));
    let mut out: Vec<Point> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.last().is_some_and(|q| q.date == p.date) {
            let n = out.len() - 1;
            out[n] = p;
        } else {
            out.push(p);
        }
    }
    out
}

/// Periods per year: 252 for daily points, else from the mean
/// calendar gap between consecutive point dates.
pub(crate) fn annual_freq(frequency: &str, pts: &[Point]) -> f64 {
    if frequency == "daily" {
        return 252.0;
    }
    let gaps: Vec<i64> = pts
        .windows(2)
        .filter_map(|w| {
            let (a, b) = (
                dates::iso_to_days(&w[0].date)?,
                dates::iso_to_days(&w[1].date)?,
            );
            (b > a).then_some(b - a)
        })
        .collect();
    if gaps.is_empty() {
        return 1.0;
    }
    let mean = gaps.iter().sum::<i64>() as f64 / gaps.len() as f64;
    365.25 / mean
}

/// Sample stdev of simple returns times sqrt(freq); None below 2 returns.
pub(crate) fn volatility(pts: &[Point], freq: f64) -> Option<f64> {
    let rets: Vec<f64> = pts
        .windows(2)
        .map(|w| w[1].equity.to_f64() / w[0].equity.to_f64() - 1.0)
        .collect();
    if rets.len() < 2 {
        return None;
    }
    let mean = rets.iter().sum::<f64>() / rets.len() as f64;
    let var = rets.iter().map(|r| (r - mean) * (r - mean)).sum::<f64>() / (rets.len() - 1) as f64;
    Some(var.sqrt() * freq.sqrt())
}
