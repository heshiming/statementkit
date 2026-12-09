//! `return-series`: monthly portfolio and benchmark returns from the
//! `Time Period Benchmark Comparison` section.
//!
//! One record per printed month row: the month label names the period
//! (`Jan 2026` -> first/last day), `return_pct` is the Consolidated
//! column at statement scale, and each benchmark pair prints its row's
//! stated name beside its return. Benchmark name columns are stable
//! per column in the export; when a column's name drifts row-to-row
//! the drifted rows are counted in a note and each row keeps its
//! stated name — names are never coerced to one spelling (row wording
//! sub-categorises, never rewrites).

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTION: &str = "Time Period Benchmark Comparison";

#[derive(Default)]
pub struct ReturnSeries {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    drifted_rows: usize,
    unparsed_labels: usize,
    // first name seen per benchmark slot, for the drift note
    first_names: Vec<Option<String>>,
}

impl ReturnSeries {
    pub fn new() -> Self {
        Self::default()
    }

    /// (name cell, return cell) pairs: after Date, name/return columns
    /// alternate; the Consolidated pair is the portfolio side.
    pub(crate) fn export_pairs(row: &RowRef) -> Vec<(String, Option<Dec>)> {
        let mut out = Vec::new();
        let mut i = 1usize;
        while i + 1 < row.fields.len() {
            if row.fields[i] != "Consolidated" {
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
        if row.title != SECTION {
            return;
        }
        let label = row.cell("Date").unwrap_or("").trim();
        let Some((from, to)) = dates::month_bounds(label) else {
            self.unparsed_labels += 1;
            return;
        };
        let mut drifted = false;
        let mut bms: Vec<Value> = Vec::new();
        for (slot, (name, ret)) in Self::export_pairs(row).into_iter().enumerate() {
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
        let portfolio = row
            .cell("ConsolidatedReturn")
            .filter(|s| !s.is_empty())
            .and_then(|s| Dec::parse(s).ok());
        self.records.push(Value::Obj(vec![
            pair("period_from", Value::Str(from)),
            pair("period_to", Value::Str(to)),
            pair("return_pct", opt_num(portfolio)),
            pair("benchmarks", Value::Arr(bms)),
        ]));
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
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
        let frequency = if self.records.is_empty() {
            "unknown"
        } else {
            "monthly"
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
