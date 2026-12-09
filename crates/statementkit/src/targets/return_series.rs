//! `return-series`: portfolio and benchmark returns from the
//! `Time Period Benchmark Comparison` section, at either cadence.
//!
//! One record per printed row: a monthly row's label names the period
//! (`Jan 2026` -> first/last day), a daily row names one day
//! (`01/26/26` -> equal endpoints); the fragment's `frequency` follows
//! the parsed rows. `return_pct` is the portfolio column at statement
//! scale: rollups print it under `Consolidated`, per-account files
//! under their own account id (the `Introduction` scope cell). Each
//! benchmark pair prints its row's stated name beside its return.
//! Benchmark name columns are stable per column in the export; when a
//! column's name drifts row-to-row the drifted rows are counted in a
//! note and each row keeps its stated name — names are never coerced
//! to one spelling (row wording sub-categorises, never rewrites).

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTION: &str = "Time Period Benchmark Comparison";

/// Header field naming the portfolio column: the rollup literal, or
/// this unit's own account id.
fn is_portfolio_field(field: &str, scope: Option<&str>) -> bool {
    field == "Consolidated" || Some(field) == scope.filter(|s| !s.is_empty())
}

/// Portfolio return cell: `<field>Return` beside the portfolio field.
pub(crate) fn portfolio_ret(row: &RowRef, scope: Option<&str>) -> Option<Dec> {
    let cell = |field: String| {
        row.cell(&field)
            .filter(|s| !s.is_empty())
            .and_then(|s| Dec::parse(s).ok())
    };
    cell("ConsolidatedReturn".to_string())
        .or_else(|| scope.map(|s| cell(format!("{s}Return"))).and_then(|o| o))
}

#[derive(Default)]
pub struct ReturnSeries {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    drifted_rows: usize,
    unparsed_labels: usize,
    // first name seen per benchmark slot, for the drift note
    first_names: Vec<Option<String>>,
    // unit scope: the Introduction Account cell, per file
    scope: Option<String>,
    saw_monthly: bool,
    saw_daily: bool,
}

impl ReturnSeries {
    pub fn new() -> Self {
        Self::default()
    }

    /// (name cell, return cell) pairs: after Date, name/return columns
    /// alternate; the portfolio pair is excluded from the list.
    pub(crate) fn export_pairs(row: &RowRef, scope: Option<&str>) -> Vec<(String, Option<Dec>)> {
        let mut out = Vec::new();
        let mut i = 1usize;
        while i + 1 < row.fields.len() {
            if !is_portfolio_field(&row.fields[i], scope) {
                let name = row.cells.get(i).cloned().unwrap_or_default();
                let ret = row
                    .cells
                    .get(i + 1)
                    .filter(|s| !s.is_empty())
                    .and_then(|s| Dec::parse(s).ok());
                out.push((name, ret));
            }
            i += 2;
        }
        out
    }
}

impl Target for ReturnSeries {
    fn name(&self) -> &'static str {
        "return-series"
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
        for (slot, (name, ret)) in Self::export_pairs(row, scope).into_iter().enumerate() {
            match self.first_names.get(slot) {
                None => self.first_names.push(Some(name.clone())),
                Some(None) => self.first_names[slot] = Some(name.clone()),
                Some(Some(first)) if first != &name => drifted = true,
                _ => {}
            }
            bms.push(Value::Obj(vec![
                pair("name", Value::Str(name)),
                pair("return_pct", opt_num(ret)),
            ]));
        }
        if drifted {
            self.drifted_rows += 1;
        }
        let portfolio = portfolio_ret(row, scope);
        self.records.push(Value::Obj(vec![
            pair("period_from", Value::Str(from)),
            pair("period_to", Value::Str(to)),
            pair("return_pct", opt_num(portfolio)),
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
        let mut notes = vec!["returns echo the statement's own scale (percent)".to_string()];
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
