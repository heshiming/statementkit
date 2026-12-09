//! `trade-summary`: the period buy/sell roll-up (distinct from the
//! `trades` target's per-event rows) from the `Trade Summary` section.
//!
//! One record per (instrument, currency, symbol): `{instrument,
//! currency, symbol, description, sector, bought: {quantity,
//! avg_price, proceeds, proceeds_base}, sold: {…}}`. The two sides
//! are the section's eight printed columns split by their `… Bought`
//! / `… Sold` suffix; `… in Base` names the base-currency proceeds
//! column. Proceeds echo the export's signs (buys negative, sells
//! positive); nothing is derived. Non-numeric cells render null and
//! are counted.

use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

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

fn side(row: &RowRef, side: &str, bad: &mut bool) -> Value {
    Value::Obj(vec![
        pair(
            "quantity",
            opt_num(cell_dec(row, &format!("Quantity {}", side), bad)),
        ),
        pair(
            "avg_price",
            opt_num(cell_dec(row, &format!("Average Price {}", side), bad)),
        ),
        pair(
            "proceeds",
            opt_num(cell_dec(row, &format!("Proceeds {}", side), bad)),
        ),
        pair(
            "proceeds_base",
            opt_num(cell_dec(row, &format!("Proceeds {} in Base", side), bad)),
        ),
    ])
}

#[derive(Default)]
pub struct TradeSummary {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    bad_cells: usize,
}

impl TradeSummary {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for TradeSummary {
    fn name(&self) -> &'static str {
        "trade-summary"
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title != "Trade Summary" {
            return;
        }
        if row.cell("Symbol").unwrap_or("").trim().is_empty() {
            return;
        }
        let mut bad = false;
        let bought = side(row, "Bought", &mut bad);
        let sold = side(row, "Sold", &mut bad);
        self.bad_cells += usize::from(bad);
        self.records.push(Value::Obj(vec![
            pair("instrument", text(row, "Financial Instrument")),
            pair("currency", text(row, "Currency")),
            pair(
                "symbol",
                Value::Str(row.cell("Symbol").unwrap_or("").trim().to_string()),
            ),
            pair("description", text(row, "Description")),
            pair("sector", text(row, "Sector")),
            pair("bought", bought),
            pair("sold", sold),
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
        let mut notes = Vec::new();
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
