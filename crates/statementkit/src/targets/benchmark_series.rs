//! `benchmark-series`: per-day benchmark and account percent series
//! from the portfolio `Cumulative Benchmark Comparison` section.
//!
//! The benchmark columns print the CUMULATIVE return since file start;
//! `bench_return_pct` is the day difference (first row prints the
//! stated value), decimal throughout. The account side is PRIMARY from
//! `Time Period Performance Statistics` (the comparison section's own
//! account column is sentinel-dominated and never sourced): where that
//! column prints a level it must chain from its prior printed level at
//! the stated day percent within the cell's printed rounding, else the
//! account field nulls with a counted note. Missing account percent
//! for a dated row nulls with a counted note; sentinel or blank
//! account cells are expected and silent. An unparseable benchmark
//! cell is an anomaly (the column is clean as measured): null + note.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};
use super::return_series::is_portfolio_field;

const CBC: &str = "Cumulative Benchmark Comparison";
const TPPS: &str = "Time Period Performance Statistics";
const UNIT: i128 = 1_000_000_000;

fn fixed(v: i64) -> Dec {
    Dec::scaled(v as i128 * UNIT)
}

/// Quotient rounded half away from zero at the 1e9 scale.
fn div(a: Dec, b: Dec) -> Option<Dec> {
    if b == Dec::ZERO {
        return None;
    }
    let neg = (a.to_scaled() < 0) != (b.to_scaled() < 0);
    let (au, bu) = (a.to_scaled().unsigned_abs(), b.to_scaled().unsigned_abs());
    let q = ((au * UNIT as u128 + bu / 2) / bu) as i128;
    Some(Dec::scaled(if neg { -q } else { q }))
}

/// Half the printed precision of a numeric cell, as a Dec tolerance.
fn half_ulp(text: &str) -> Dec {
    let dp = text.split('.').nth(1).map_or(0, |f| f.chars().count());
    let mut scale = 1i128;
    for _ in 0..dp.min(9) {
        scale *= 10;
    }
    Dec::scaled(UNIT / scale / 2)
}

/// One column pair of a comparison row: name cell + cumulative cell.
struct Slot {
    is_account: bool,
    name: String,
    cell: String,
}

fn slots_of(row: &RowRef, scope: Option<&str>) -> Vec<Slot> {
    let mut out = Vec::new();
    let mut i = 1usize; // cells[0] is the Date value; pairs follow
    while i + 1 < row.fields.len() {
        let name = row.cells.get(i).cloned().unwrap_or_default();
        let cell = row.cells.get(i + 1).cloned().unwrap_or_default();
        let is_account =
            is_portfolio_field(&row.fields[i], scope) || scope.is_some_and(|s| name == s);
        out.push(Slot {
            is_account,
            name,
            cell,
        });
        i += 2;
    }
    out
}

pub struct BenchmarkSeries {
    stamp: AcctStamp,
    records: Vec<Value>,
    accts: Vec<Option<String>>,
    scope: Option<String>,
    // per file: stated daily percents by ISO date, printed prior
    // levels for the benchmark slots and the account column
    stated: BTreeMap<String, Dec>,
    prev_bm: Vec<Option<Dec>>,
    seen_bm: Vec<bool>,
    prev_acct: Option<Dec>,
    saw_monthly: bool,
    saw_daily: bool,
    bench_anomaly: usize,
    acct_missing: usize,
    acct_disagree: usize,
    unparsed_labels: usize,
}

impl BenchmarkSeries {
    pub fn new() -> Self {
        BenchmarkSeries {
            stamp: AcctStamp::default(),
            records: Vec::new(),
            accts: Vec::new(),
            scope: None,
            stated: BTreeMap::new(),
            prev_bm: Vec::new(),
            seen_bm: Vec::new(),
            prev_acct: None,
            saw_monthly: false,
            saw_daily: false,
            bench_anomaly: 0,
            acct_missing: 0,
            acct_disagree: 0,
            unparsed_labels: 0,
        }
    }

    /// The row's account percent: the stated percent, nulled and
    /// counted where the validation fails or the percent is missing.
    fn account_side(&mut self, row: &RowRef, date: &str) -> Option<Dec> {
        let stated = self.stated.get(date).copied();
        let cell = slots_of(row, self.scope.as_deref())
            .into_iter()
            .find(|s| s.is_account)
            .map(|s| s.cell)
            .unwrap_or_default();
        let cum = Dec::parse(&cell).ok();
        let prev = self.prev_acct.take();
        self.prev_acct = cum;
        let Some(t) = stated else {
            self.acct_missing += 1;
            return None;
        };
        // sentinel or blank account cells are expected: the stated
        // percent stands unvalidated
        let (Some(c), Some(p)) = (cum, prev) else {
            return Some(t);
        };
        // the printed level must chain from the printed prior level
        // at the stated percent, within the cell's printed rounding
        let expected = (fixed(100) + p) * (Dec::ONE + div(t, fixed(100)).unwrap_or(Dec::ZERO));
        if (fixed(100) + c - expected).to_scaled().abs() > half_ulp(&cell).to_scaled() {
            self.acct_disagree += 1;
            return None;
        }
        Some(t)
    }
}

impl Default for BenchmarkSeries {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for BenchmarkSeries {
    fn name(&self) -> &'static str {
        "benchmark-series"
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
        self.scope = None;
        self.stated.clear();
        self.prev_bm.clear();
        self.seen_bm.clear();
        self.prev_acct = None;
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title == "Introduction" && row.label == "Introduction" {
            if let Some(a) = row.cell("Account").map(str::trim).filter(|a| !a.is_empty()) {
                self.scope = Some(a.to_string());
            }
            return;
        }
        if row.title == TPPS {
            let Some((_, to, _)) = dates::series_date(row.cell("Date").unwrap_or("").trim()) else {
                return;
            };
            if let Some(v) = row.cell("Return").and_then(|r| Dec::parse(r).ok()) {
                self.stated.entry(to).or_insert(v);
            }
            return;
        }
        if row.title != CBC {
            return;
        }
        let Some((_, to, grain)) = dates::series_date(row.cell("Date").unwrap_or("").trim()) else {
            self.unparsed_labels += 1;
            return;
        };
        match grain {
            "monthly" => self.saw_monthly = true,
            _ => self.saw_daily = true,
        }
        let acct = self.account_side(row, &to);
        let mut slot = 0usize;
        for s in slots_of(row, self.scope.as_deref()) {
            if s.is_account {
                continue;
            }
            let cum = if s.cell.trim().is_empty() {
                None
            } else {
                match Dec::parse(&s.cell) {
                    Ok(v) => Some(v),
                    Err(_) => {
                        self.bench_anomaly += 1;
                        None
                    }
                }
            };
            while self.prev_bm.len() <= slot {
                self.prev_bm.push(None);
                self.seen_bm.push(false);
            }
            let ret = match (self.prev_bm[slot], cum) {
                (Some(p), Some(c)) => div((c - p) * fixed(100), fixed(100) + p),
                // only the file's true first row may print its
                // stated cumulative as the difference
                (None, Some(c)) if !self.seen_bm[slot] => Some(c),
                _ => None,
            };
            self.prev_bm[slot] = cum;
            self.seen_bm[slot] = true;
            slot += 1;
            self.records.push(Value::Obj(vec![
                pair("date", Value::Str(to.clone())),
                pair("benchmark", Value::Str(s.name)),
                pair("cum_return_pct", opt_num(cum)),
                pair("bench_return_pct", opt_num(ret)),
                pair("account_return_pct", opt_num(acct)),
            ]));
        }
    }

    fn on_file_end(&mut self) {
        let cur = self.stamp.current();
        while self.accts.len() < self.records.len() {
            self.accts.push(cur.clone());
        }
    }

    fn report(&self) -> Value {
        let mut notes = Vec::new();
        if self.bench_anomaly > 0 {
            notes.push(format!(
                "benchmark cumulative cells that did not parse: {}",
                self.bench_anomaly
            ));
        }
        if self.acct_missing > 0 {
            notes.push(format!(
                "dated rows without a {TPPS} percent: {}",
                self.acct_missing
            ));
        }
        if self.acct_disagree > 0 {
            notes.push(format!(
                "rows whose account cumulative column disagrees with the stated percent: {}",
                self.acct_disagree
            ));
        }
        if self.unparsed_labels > 0 {
            notes.push(format!(
                "rows with unparsed date labels: {}",
                self.unparsed_labels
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
            pair(
                "records",
                Value::Arr(self.stamp.render(&self.records, &self.accts)),
            ),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
