//! `cash-books`: the cash ledgers exactly as the statement prints
//! them — one record per file/unit, zero derived values.
//!
//! Three printed numbers answer three different questions, so they
//! carry three honest names:
//!
//! - `cash_base_ccy`: the base currency's own cash block. On an FX
//!   book this is the borrowed-or-lent balance of the base currency;
//!   it is only meaningful when the file discloses its base.
//! - `cash_all_ccy`: all-currency cash converted to base — the
//!   ledger printed as `Base Currency Summary` (CSV) or the
//!   `BASE_SUMMARY` block (Flex). Measured equal to the NAV cash
//!   class to the cent across the probed corpus.
//! - `forex_balances_usd`: the already-USD market value of currency
//!   positions. Legs only; an `Asset Category` `Total` subtotal row
//!   is counted once, never with its legs.
//!
//! Ratios are the consumer's one division. No rates derive money.
//! An undisclosed base currency stays null, never guessed.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

#[derive(Default)]
struct FileState {
    base: String,
    end: Option<String>,
    acct: Option<String>,
    seq: usize,
    base_ccy: Option<Dec>,
    all_ccy: Option<Dec>,
    fx_usd: Dec,
    has_fx: bool,
}

pub struct CashBooks {
    files: Vec<FileState>,
    cur: FileState,
    seq: usize,
    stamp: AcctStamp,
}

impl CashBooks {
    pub fn new() -> Self {
        CashBooks {
            files: Vec::new(),
            cur: FileState::default(),
            seq: 0,
            stamp: AcctStamp::default(),
        }
    }
}

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

/// The all-currency marker prints under different column names per
/// export template; the value column is always `Total`.
fn is_summary(row: &RowRef) -> bool {
    ["Currency Summary", "Category", "Currency"]
        .iter()
        .any(|col| {
            matches!(
                row.cell(col),
                Some("Base Currency Summary") | Some("BASE_SUMMARY")
            )
        })
}

impl Target for CashBooks {
    fn name(&self) -> &'static str {
        "cash-books"
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        match key {
            "Currency" => self.cur.base = value.trim().to_string(),
            "Period" => {
                if let Some((_, end, _)) = dates::stated_period(value) {
                    self.cur.end = end;
                }
            }
            _ => {}
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Cash Report" => {
                if is_summary(row) {
                    if let Some(v) = dec(row.cell("Total")) {
                        self.cur.all_ccy = Some(v);
                    }
                    return; // the marker row also prints a row label
                }
                let label = row
                    .cell("Currency Summary")
                    .or_else(|| row.cell("Category"))
                    .unwrap_or("");
                if !(label.contains("Total Cash") || label == "Ending Cash") {
                    return;
                }
                let Some(total) = dec(row.cell("Total")) else {
                    return;
                };
                let ccy = row.cell("Currency").unwrap_or(&self.cur.base).to_string();
                if !self.cur.base.is_empty() && ccy == self.cur.base {
                    self.cur.base_ccy = Some(total);
                }
            }
            "Forex Balances" => {
                if row.cell("Asset Category").map(|c| c.trim()) == Some("Total") {
                    self.cur.has_fx = true; // subtotal row, counted once below
                    return;
                }
                if let Some(v) = dec(row.cell("Value in USD")) {
                    self.cur.fx_usd = self.cur.fx_usd + v;
                    self.cur.has_fx = true;
                }
            }
            _ => {}
        }
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_file_end(&mut self) {
        self.cur.seq = self.seq;
        self.cur.acct = self.stamp.current();
        self.seq += 1;
        let done = std::mem::take(&mut self.cur);
        if done.base_ccy.is_some() || done.all_ccy.is_some() || done.has_fx {
            self.files.push(done);
        }
    }

    fn report(&self) -> Value {
        let mut files: Vec<&FileState> = self.files.iter().collect();
        files.sort_by_key(|f| f.seq);
        let mut out: Vec<(Option<String>, Value)> = Vec::new();
        for f in files {
            let mut notes: Vec<Value> = Vec::new();
            if f.base_ccy.is_none() {
                notes.push(Value::Str(
                    if f.base.is_empty() {
                        "cash_base_ccy: base currency not disclosed"
                    } else {
                        "cash_base_ccy: no base-currency cash row"
                    }
                    .to_string(),
                ));
            }
            if f.all_ccy.is_none() {
                notes.push(Value::Str(
                    "cash_all_ccy: no base-currency-summary cash row".to_string(),
                ));
            }
            let mut rec = vec![
                (
                    "as_of".to_string(),
                    match &f.end {
                        Some(d) => Value::Str(d.clone()),
                        None => Value::Null,
                    },
                ),
                (
                    "base_currency".to_string(),
                    if f.base.is_empty() {
                        Value::Null
                    } else {
                        Value::Str(f.base.clone())
                    },
                ),
                (
                    "cash_base_ccy".to_string(),
                    match f.base_ccy {
                        Some(c) => Value::num(&c),
                        None => Value::Null,
                    },
                ),
                (
                    "cash_all_ccy".to_string(),
                    match f.all_ccy {
                        Some(c) => Value::num(&c),
                        None => Value::Null,
                    },
                ),
            ];
            if f.has_fx {
                rec.push(("forex_balances_usd".to_string(), Value::num(&f.fx_usd)));
            }
            rec.push(("notes".to_string(), Value::Arr(notes)));
            out.push((f.acct.clone(), Value::Obj(rec)));
        }
        Value::Obj(vec![(
            "books".to_string(),
            Value::Arr(self.stamp.records(&out)),
        )])
    }
}
