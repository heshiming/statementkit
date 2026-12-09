//! `window-performance`: region and sector window gains unfolded long
//! (D13) from the `Allocation and Performance by Region/Sector`
//! sections.
//!
//! Each section prints two tables. The Performance table's header
//! grammar is `<window> MTM` / `<window> %` pairs — a dollar period
//! gain and its percent per window — and unfolds to one record per
//! (dimension, name, window): `{dimension, name, window, pnl,
//! return_pct}`. The pair grammar is parsed, never hardcoded per
//! window; window names slug (`1Year`→`1y`, `3Year`→`3y`, the rest
//! lower-cased). The Allocation table (`<window> NAV` / `<window> %`)
//! prints allocation LEVELS and shares, not period gains, and is
//! skipped with a counted note. `Total` rows are excluded.

use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTIONS: [(&str, &str); 2] = [
    ("Allocation and Performance by Region", "region"),
    ("Allocation and Performance by Sector", "sector"),
];

/// `X MTM` -> window slug `x` (`1Year` -> `1y`).
fn window_of(col: &str) -> Option<String> {
    let base = col.trim().strip_suffix(" MTM")?;
    let w = match base {
        "1Year" => "1y".to_string(),
        "3Year" => "3y".to_string(),
        other => other.to_ascii_lowercase(),
    };
    Some(w)
}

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

#[derive(Default)]
pub struct WindowPerformance {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    totals_excluded: usize,
    allocation_skipped: usize,
    bad_cells: usize,
}

impl WindowPerformance {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for WindowPerformance {
    fn name(&self) -> &'static str {
        "window-performance"
    }

    fn on_row(&mut self, row: &RowRef) {
        let Some((_, dimension)) = SECTIONS.iter().find(|(t, _)| *t == row.title) else {
            return;
        };
        let name = row
            .cells
            .first()
            .map(String::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        // the Performance table is identified by its MTM pair grammar
        if !row.fields.iter().any(|f| f.ends_with(" MTM")) {
            self.allocation_skipped += 1;
            return;
        }
        if name.eq_ignore_ascii_case("total") || name.eq_ignore_ascii_case("totals") {
            self.totals_excluded += 1;
            return;
        }
        let mut bad = false;
        let mut i = 1;
        while i < row.fields.len() {
            if let Some(window) = window_of(&row.fields[i]) {
                let pnl = cell_dec(row, &row.fields[i], &mut bad);
                let pct_col = format!(
                    "{} %",
                    row.fields[i].trim().strip_suffix(" MTM").unwrap_or("")
                );
                let return_pct = cell_dec(row, &pct_col, &mut bad);
                self.records.push(Value::Obj(vec![
                    pair("dimension", Value::Str(dimension.to_string())),
                    pair("name", Value::Str(name.clone())),
                    pair("window", Value::Str(window)),
                    pair("pnl", opt_num(pnl)),
                    pair("return_pct", opt_num(return_pct)),
                ]));
            }
            i += 1;
        }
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
        let mut notes = Vec::new();
        if self.totals_excluded > 0 {
            notes.push(format!(
                "Total subtotal rows excluded: {}",
                self.totals_excluded
            ));
        }
        if self.allocation_skipped > 0 {
            notes.push(format!(
                "allocation-table rows skipped (NAV/share levels, not period gains): {}",
                self.allocation_skipped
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
