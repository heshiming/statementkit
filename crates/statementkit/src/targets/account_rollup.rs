//! `account-rollup`: the per-account rollup of the
//! `Breakdown of Accounts` section.
//!
//! Records echo the file's dollar columns verbatim (withdrawals and
//! fees print negative in the export; signs are never flipped) and
//! add the derived `flows_net = deposits + withdrawals`. The entity
//! the `Introduction` names — the family's statement subject — is
//! rendered once per fragment; records are never account-stamped
//! (D19): this fragment IS the account-scoped view. The vendor
//! prints per-account `Beginning NAV` as 0 when the analysis window
//! predates the account, so absurd `Return` percents are echoed and
//! counted in a note, not repaired — repair is arithmetic on a
//! missing base. `Total` subtotal rows are excluded. A
//! non-numeric money cell renders `null` and is counted; it never
//! enters arithmetic.

use crate::dec::Dec;
use crate::json::Value;
use crate::target::{RowRef, Target};

use super::perf_summary::{opt_num, opt_str, pair};

/// Breakdown column -> output key, in export order.
const COLUMNS: [(&str, &str); 8] = [
    ("Beginning NAV", "opening_nav"),
    ("Ending NAV", "closing_nav"),
    ("Return", "return_pct"),
    ("Deposits", "deposits"),
    ("Withdrawals", "withdrawals"),
    ("Dividends", "dividends"),
    ("Interest", "interest"),
    ("Fees", "fees"),
];

#[derive(Default)]
pub struct AccountRollup {
    entity: Option<String>,
    records: Vec<Value>,
    invalid_cells: usize,
    zero_opening: usize,
    totals_excluded: usize,
}

impl AccountRollup {
    pub fn new() -> Self {
        Self::default()
    }

    fn money(row: &RowRef, col: &str, bad: &mut usize) -> Option<Dec> {
        let raw = match row.cell(col) {
            Some(s) if !s.is_empty() => s,
            _ => return None,
        };
        match Dec::parse(raw) {
            Ok(d) => Some(d),
            Err(_) => {
                *bad += 1;
                None
            }
        }
    }
}

impl Target for AccountRollup {
    fn name(&self) -> &'static str {
        "account-rollup"
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Introduction" => {
                if self.entity.is_none() {
                    self.entity = row
                        .cell("Name")
                        .filter(|n| !n.is_empty())
                        .map(|n| n.to_string());
                }
            }
            "Breakdown of Accounts" => {
                let account = row.cell("Account").unwrap_or("").trim();
                if account.is_empty() {
                    return;
                }
                if account.eq_ignore_ascii_case("total") || account.eq_ignore_ascii_case("totals") {
                    self.totals_excluded += 1;
                    return;
                }
                let mut bad = 0usize;
                let mut vals: Vec<(&str, Option<Dec>)> = Vec::with_capacity(8);
                for (col, key) in COLUMNS {
                    vals.push((key, Self::money(row, col, &mut bad)));
                }
                self.invalid_cells += bad;
                let opening = vals[0].1;
                if opening == Some(Dec::ZERO) {
                    self.zero_opening += 1;
                }
                // flows_net derives only when at least one side exists
                let deposits = vals[3].1;
                let withdrawals = vals[4].1;
                let flows_net = match (deposits, withdrawals) {
                    (Some(a), Some(b)) => Some(a + b),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                let mut rec = vec![pair("account", Value::Str(account.to_string()))];
                for (key, v) in &vals {
                    rec.push(pair(key, opt_num(*v)));
                }
                rec.push(pair("flows_net", opt_num(flows_net)));
                self.records.push(Value::Obj(rec));
            }
            _ => {}
        }
    }

    fn report(&self) -> Value {
        let mut notes = vec![
            "dollar columns echo the export verbatim; withdrawals and fees print negative"
                .to_string(),
            "absurd returns are echoed, not repaired: per-account Beginning NAV can print 0"
                .to_string(),
        ];
        if self.zero_opening > 0 {
            notes.push(format!(
                "records with zero Beginning NAV: {}",
                self.zero_opening
            ));
        }
        if self.totals_excluded > 0 {
            notes.push(format!(
                "Total subtotal rows excluded: {}",
                self.totals_excluded
            ));
        }
        if self.invalid_cells > 0 {
            notes.push(format!(
                "non-numeric money cells rendered null: {}",
                self.invalid_cells
            ));
        }
        Value::Obj(vec![
            pair("entity", opt_str(self.entity.clone())),
            pair("records", Value::Arr(self.records.clone())),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
