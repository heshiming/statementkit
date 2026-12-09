//! `allocation-series`: per-period bucket mix and bucket returns from
//! the four `Allocation/Performance by Asset Class|Financial Instrument`
//! sections, merged per class and period (month or business day, per
//! the file's cadence).
//!
//! The Allocation sections print each bucket's NAV **amount** (the
//! bucket amounts sum to the row `NAV`, verified against real exports)
//! and the row `NAV` is the portfolio's own NAV chain. So `nav` and
//! the bucket returns echo the export, while `weights_pct` is derived:
//! `bucket_amount / row_nav * 100`, exact decimal, null when the row
//! NAV is zero or a cell is unparseable. Bucket columns are
//! data-driven from each section's header; the two classes keep
//! disjoint bucket sets. A month printed only in one of the paired
//! sections still renders one record with the other side's keys null.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{RowRef, Target};

use super::perf_summary::{opt_num, pair};

fn class_of(title: &str) -> Option<(usize, bool)> {
    match title {
        "Allocation by Asset Class" => Some((0, true)),
        "Performance by Asset Class" => Some((0, false)),
        "Allocation by Financial Instrument" => Some((1, true)),
        "Performance by Financial Instrument" => Some((1, false)),
        _ => None,
    }
}

const CLASS_NAMES: [&str; 2] = ["asset_class", "instrument"];

/// part / whole * 100, rounded to the 1e9 scale (half away from zero).
fn pct_of(part: Dec, whole: Dec) -> Option<Dec> {
    if whole == Dec::ZERO {
        return None;
    }
    let a = part.to_scaled().checked_mul(100)?;
    let w = whole.to_scaled();
    let neg = (a < 0) != (w < 0);
    let (ua, uw) = (a.unsigned_abs(), w.unsigned_abs());
    let q = ((ua * Dec::ONE.to_scaled() as u128 + uw / 2) / uw) as i128;
    Some(Dec::scaled(if neg { -q } else { q }))
}

#[derive(Default)]
struct Period {
    from: String,
    to: String,
    nav: Option<Dec>,
    weights: Vec<(String, Option<Dec>)>,
    returns: Vec<(String, Option<Dec>)>,
}

#[derive(Default)]
struct ClassState {
    alloc_buckets: Vec<String>,
    perf_buckets: Vec<String>,
    periods: Vec<Period>,
}

impl ClassState {
    fn period(&mut self, from: &str, to: &str) -> &mut Period {
        if let Some(i) = self.periods.iter().position(|m| m.from == from) {
            return &mut self.periods[i];
        }
        self.periods.push(Period {
            from: from.to_string(),
            to: to.to_string(),
            ..Default::default()
        });
        self.periods.last_mut().unwrap()
    }
}

#[derive(Default)]
pub struct AllocationSeries {
    classes: [ClassState; 2],
    totals_skipped: usize,
    other_skipped: usize,
    bad_cells: usize,
    saw_monthly: bool,
    saw_daily: bool,
}

impl AllocationSeries {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for AllocationSeries {
    fn name(&self) -> &'static str {
        "allocation-series"
    }

    fn on_row(&mut self, row: &RowRef) {
        let Some((ci, is_alloc)) = class_of(row.title) else {
            return;
        };
        let label = row.cell("Date").unwrap_or("").trim().to_string();
        let Some((from, to, grain)) = dates::series_date(&label) else {
            if label.eq_ignore_ascii_case("total") || label.eq_ignore_ascii_case("totals") {
                self.totals_skipped += 1;
            } else if !label.is_empty() {
                self.other_skipped += 1;
            }
            return;
        };
        match grain {
            "monthly" => self.saw_monthly = true,
            _ => self.saw_daily = true,
        }
        let buckets: Vec<String> = row
            .fields
            .iter()
            .skip(1)
            .filter(|f| *f != "NAV")
            .cloned()
            .collect();
        let mut bad = 0usize;
        let st = &mut self.classes[ci];
        if is_alloc {
            st.alloc_buckets = buckets.clone();
            let nav = row
                .cell("NAV")
                .filter(|s| !s.trim().is_empty())
                .and_then(|s| Dec::parse(s).ok());
            let m = st.period(&from, &to);
            m.nav = nav;
            m.weights = buckets
                .iter()
                .map(|b| {
                    let cell = row.cell(b).unwrap_or("").trim();
                    let amount = Dec::parse(cell).ok();
                    if amount.is_none() && !cell.is_empty() {
                        bad += 1;
                    }
                    let w = match (amount, nav) {
                        (Some(a), Some(n)) => pct_of(a, n),
                        _ => None,
                    };
                    (b.clone(), w)
                })
                .collect();
        } else {
            st.perf_buckets = buckets.clone();
            let m = st.period(&from, &to);
            m.returns = buckets
                .iter()
                .map(|b| {
                    let cell = row.cell(b).unwrap_or("").trim();
                    let v = Dec::parse(cell).ok();
                    if v.is_none() && !cell.is_empty() {
                        bad += 1;
                    }
                    (b.clone(), v)
                })
                .collect();
        }
        self.bad_cells += bad;
    }

    fn report(&self) -> Value {
        let mut records: Vec<Value> = Vec::new();
        for (ci, st) in self.classes.iter().enumerate() {
            for m in &st.periods {
                let mut weights = m.weights.clone();
                for b in &st.alloc_buckets {
                    if !weights.iter().any(|(k, _)| k == b) {
                        weights.push((b.clone(), None));
                    }
                }
                let mut returns = m.returns.clone();
                for b in &st.perf_buckets {
                    if !returns.iter().any(|(k, _)| k == b) {
                        returns.push((b.clone(), None));
                    }
                }
                records.push(Value::Obj(vec![
                    pair("period_from", Value::Str(m.from.clone())),
                    pair("period_to", Value::Str(m.to.clone())),
                    pair("class", Value::Str(CLASS_NAMES[ci].to_string())),
                    pair("nav", opt_num(m.nav)),
                    pair(
                        "weights_pct",
                        Value::Obj(
                            weights
                                .into_iter()
                                .map(|(k, v)| pair(&k, opt_num(v)))
                                .collect(),
                        ),
                    ),
                    pair(
                        "returns_pct",
                        Value::Obj(
                            returns
                                .into_iter()
                                .map(|(k, v)| pair(&k, opt_num(v)))
                                .collect(),
                        ),
                    ),
                ]));
            }
        }
        let mut notes = vec![
            "weights_pct is derived: bucket amount over the row NAV \
             (the export prints bucket amounts, not percents)"
                .to_string(),
        ];
        if self.totals_skipped > 0 {
            notes.push(format!(
                "Total subtotal rows skipped: {}",
                self.totals_skipped
            ));
        }
        if self.other_skipped > 0 {
            notes.push(format!(
                "rows with unparsable period labels skipped: {}",
                self.other_skipped
            ));
        }
        if self.bad_cells > 0 {
            notes.push(format!(
                "non-numeric cells rendered null: {}",
                self.bad_cells
            ));
        }
        let frequency = match (self.saw_monthly, self.saw_daily) {
            (true, true) => "irregular",
            (true, false) => "monthly",
            (false, true) => "daily",
            (false, false) => "unknown",
        };
        Value::Obj(vec![
            pair("frequency", Value::Str(frequency.to_string())),
            pair("records", Value::Arr(records)),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
