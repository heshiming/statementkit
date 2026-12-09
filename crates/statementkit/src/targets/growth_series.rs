//! `growth-series`: index-level growth series from the
//! `Cumulative Benchmark Comparison` section, at either cadence.
//!
//! The section prints cumulative-to-date percent per column (verified
//! against the monthly series by recompute: chaining the monthly
//! percents reproduces this column). Levels echo that percent on a
//! base of 100 — the VAMI form (`level = 100 + cumulative_percent`),
//! GIPS-comparable and never renormalized. Labels parse as in
//! `return-series` (month bounds or one day), and the portfolio column
//! is located the same way. Benchmark name columns behave as in
//! `return-series`: drift is echoed per row and counted, never
//! coerced.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};
use super::return_series::{ReturnSeries, portfolio_ret};

const SECTION: &str = "Cumulative Benchmark Comparison";

fn hundred() -> Dec {
    Dec::scaled(Dec::ONE.to_scaled() * 100)
}

#[derive(Default)]
pub struct GrowthSeries {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    drifted_rows: usize,
    unparsed_labels: usize,
    first_names: Vec<Option<String>>,
    scope: Option<String>,
    saw_monthly: bool,
    saw_daily: bool,
}

impl GrowthSeries {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for GrowthSeries {
    fn name(&self) -> &'static str {
        "growth-series"
    }

    fn on_row(&mut self, row: &RowRef) {
        // Only rows LABELED Introduction carry scope: headerless
        // Profile rows ride the open section with shifted cells.
        if row.title == "Introduction" && row.label == "Introduction" {
            if let Some(a) = row.cell("Account").map(str::trim).filter(|a| !a.is_empty()) {
                self.scope = Some(a.to_string());
            }
            return;
        }
        if row.title != SECTION {
            return;
        }
        let label = row.cell("Date").unwrap_or("").trim();
        let Some((from, to, grain)) = dates::series_date(label) else {
            self.unparsed_labels += 1;
            return;
        };
        match grain {
            "monthly" => self.saw_monthly = true,
            _ => self.saw_daily = true,
        }
        let scope = self.scope.as_deref();
        let mut drifted = false;
        let mut bms: Vec<Value> = Vec::new();
        // reuse the pair scan, then lift percents to base-100 levels
        for (slot, (name, pct)) in ReturnSeries::export_pairs(row, scope)
            .into_iter()
            .enumerate()
        {
            match self.first_names.get(slot) {
                None => self.first_names.push(Some(name.clone())),
                Some(None) => self.first_names[slot] = Some(name.clone()),
                Some(Some(first)) if first != &name => drifted = true,
                _ => {}
            }
            let level = pct.map(|p| hundred() + p);
            bms.push(Value::Obj(vec![
                pair("name", Value::Str(name)),
                pair("level", opt_num(level)),
            ]));
        }
        if drifted {
            self.drifted_rows += 1;
        }
        let vami = portfolio_ret(row, scope).map(|p| hundred() + p);
        self.records.push(Value::Obj(vec![
            pair("period_from", Value::Str(from)),
            pair("period_to", Value::Str(to)),
            pair("vami", opt_num(vami)),
            pair("benchmarks", Value::Arr(bms)),
        ]));
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
        self.scope = None;
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_file_end(&mut self) {
        let cur = self.stamp.current();
        while self.accts.len() < self.records.len() {
            self.accts.push(cur.clone());
        }
    }

    fn report(&self) -> Value {
        let mut notes =
            vec!["levels are VAMI on base 100: 100 + the stated cumulative percent".to_string()];
        if self.drifted_rows > 0 {
            notes.push(format!(
                "rows whose benchmark names differ from the column's first name: {}",
                self.drifted_rows
            ));
        }
        if self.unparsed_labels > 0 {
            notes.push(format!(
                "rows with unparsed month labels: {}",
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
