//! `contribution`: per-security contribution roll-ups (D12) from the
//! `Performance by Symbol` and `Performance by Long Short` sections.
//!
//! Both tables print one row per security: `{symbol, description,
//! instrument, sector, [side,] avg_weight_pct, return_pct,
//! contribution_pct, unrealized_pnl, realized_pnl, still_open}`.
//! The Long/Short table leads with a `Long/Short` column that becomes
//! `side`; the symbol table has no side. `Open` prints `Yes`/`No` and
//! maps to `still_open` (anything else — blank, `-` — renders null).
//! The vendor guard-cells the Return column with `< -x` / `> x`
//! markers and leaves cells blank or `-`; those render null and are
//! counted, never truncated into a number. `Total` and `Total <group>`
//! subtotal rows are excluded and counted.

use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTIONS: [&str; 2] = ["Performance by Symbol", "Performance by Long Short"];

fn cell_dec(row: &RowRef, col: &str, bad: &mut bool) -> Option<Dec> {
    let text = row.cell(col).unwrap_or("").trim();
    if text.is_empty() {
        return None;
    }
    match Dec::parse(text) {
        Ok(d) => Some(d),
        Err(_) => {
            *bad = true;
            None
        }
    }
}

fn text(row: &RowRef, col: &str) -> Value {
    match row.cell(col).map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => Value::Str(t.to_string()),
        None => Value::Null,
    }
}

fn still_open(row: &RowRef) -> Value {
    match row.cell("Open").map(str::trim) {
        Some("Yes") => Value::Bool(true),
        Some("No") => Value::Bool(false),
        _ => Value::Null,
    }
}

#[derive(Default)]
pub struct Contribution {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    totals_excluded: usize,
    bad_cells: usize,
}

impl Contribution {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for Contribution {
    fn name(&self) -> &'static str {
        "contribution"
    }

    fn on_row(&mut self, row: &RowRef) {
        if !SECTIONS.contains(&row.title) {
            return;
        }
        let symbol = row.cell("Symbol").unwrap_or("").trim().to_string();
        let group = row
            .cell(if row.title == "Performance by Long Short" {
                "Long/Short"
            } else {
                "Symbol"
            })
            .unwrap_or("")
            .trim()
            .to_string();
        // subtotal rows print `Total` or `Total <group>` in the leading column
        if group.eq_ignore_ascii_case("total") || group.to_ascii_lowercase().starts_with("total ") {
            self.totals_excluded += 1;
            return;
        }
        if symbol.is_empty() {
            return;
        }
        let mut bad = false;
        let mut rec = vec![
            pair("symbol", Value::Str(symbol)),
            pair("description", text(row, "Description")),
            pair("instrument", text(row, "FinancialInstrument")),
            pair("sector", text(row, "Sector")),
        ];
        if row.title == "Performance by Long Short" {
            rec.push(pair("side", text(row, "Long/Short")));
        }
        rec.push(pair(
            "avg_weight_pct",
            opt_num(cell_dec(row, "AvgWeight", &mut bad)),
        ));
        rec.push(pair(
            "return_pct",
            opt_num(cell_dec(row, "Return", &mut bad)),
        ));
        rec.push(pair(
            "contribution_pct",
            opt_num(cell_dec(row, "Contribution", &mut bad)),
        ));
        rec.push(pair(
            "unrealized_pnl",
            opt_num(cell_dec(row, "Unrealized_P&L", &mut bad)),
        ));
        rec.push(pair(
            "realized_pnl",
            opt_num(cell_dec(row, "Realized_P&L", &mut bad)),
        ));
        rec.push(pair("still_open", still_open(row)));
        self.bad_cells += usize::from(bad);
        self.records.push(Value::Obj(rec));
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
        let mut notes = Vec::new();
        if self.totals_excluded > 0 {
            notes.push(format!(
                "Total subtotal rows excluded: {}",
                self.totals_excluded
            ));
        }
        if self.bad_cells > 0 {
            notes.push(format!("rows with non-numeric cells: {}", self.bad_cells));
        }
        Value::Obj(vec![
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
