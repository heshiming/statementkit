//! `holdings`: the `Open Position Summary` snapshot, one record per
//! position row.
//!
//! `as_of` is the section's own `As Of` date (normalized ISO), stamped
//! on every record. Real exports print `Value` in the position's OWN
//! currency (non-base rows match `Quantity × ClosePrice` exactly, and
//! base rows print `FXRateToBase` 1.0), so `market_value` is derived:
//! `Value × FXRateToBase`, exact decimal — the base-currency mark.
//! Derivative rows carry a vendor base valuation that already folds
//! contract multipliers; multiplying their rate (1.0) leaves it
//! untouched. `cost_basis` and `unrealized_pnl` echo the printed
//! cells in the row currency; blank cells render null. Instrument
//! subtotal rows print `Total` in the Date column and are excluded
//! and counted.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTION: &str = "Open Position Summary";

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

fn text(row: &RowRef, col: &str) -> String {
    row.cell(col).unwrap_or("").trim().to_string()
}

#[derive(Default)]
pub struct Holdings {
    as_of: Option<String>,
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    totals_excluded: usize,
    bad_cells: usize,
}

impl Holdings {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for Holdings {
    fn name(&self) -> &'static str {
        "holdings"
    }

    fn on_section_meta(&mut self, section: &str, key: &str, value: &str) {
        if section == SECTION && self.as_of.is_none() && key == "As Of" {
            self.as_of = dates::stated_to_iso(value);
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title != SECTION {
            return;
        }
        let date = text(row, "Date");
        if date.eq_ignore_ascii_case("total") || date.eq_ignore_ascii_case("totals") {
            self.totals_excluded += 1;
            return;
        }
        let mut bad = false;
        let value = cell_dec(row, "Value", &mut bad);
        let fx = cell_dec(row, "FXRateToBase", &mut bad);
        let market_value = match (value, fx) {
            (Some(v), Some(r)) => Some(v * r),
            _ => None,
        };
        let as_of = self
            .as_of
            .clone()
            .or_else(|| dates::stated_to_iso(&date))
            .or_else(|| dates::compact_to_iso(&date));
        self.records.push(Value::Obj(vec![
            pair("as_of", as_of.map(Value::Str).unwrap_or(Value::Null)),
            pair("symbol", Value::Str(text(row, "Symbol"))),
            pair("description", Value::Str(text(row, "Description"))),
            pair("instrument", Value::Str(text(row, "FinancialInstrument"))),
            pair("sector", Value::Str(text(row, "Sector"))),
            pair("currency", Value::Str(text(row, "Currency"))),
            pair("quantity", opt_num(cell_dec(row, "Quantity", &mut bad))),
            pair(
                "close_price",
                opt_num(cell_dec(row, "ClosePrice", &mut bad)),
            ),
            pair("market_value", opt_num(market_value)),
            pair("cost_basis", opt_num(cell_dec(row, "Cost Basis", &mut bad))),
            pair(
                "unrealized_pnl",
                opt_num(cell_dec(row, "UnrealizedP&L", &mut bad)),
            ),
            pair("fx_rate_to_base", opt_num(fx)),
        ]));
        self.bad_cells += usize::from(bad);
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
        let mut notes = vec![
            "market_value is derived: Value x FXRateToBase (the export \
             prints Value in the position's own currency)"
                .to_string(),
            "cost_basis and unrealized_pnl echo the printed cells in the \
             row currency; blanks render null"
                .to_string(),
        ];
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
