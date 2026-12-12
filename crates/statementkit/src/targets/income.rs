//! `income`: income statement by posting, account-year.
//!
//! Rows are IB's posted USD at posting time; product buckets live in
//! `Description`. The accrual records (`Change in Dividend Accruals`,
//! `Interest Accruals`) is a separate record set, reported beside the
//! postings and labeled, never merged into them.
//!
//! - `Dividends` / `Withholding Tax` sections: `Amount` rows.
//! - `Interest` rows bucketed by description: credit interest, debit
//!   interest, borrow fees, stock loan, insured deposit credit.
//! - `Trades` commissions (`Comm in USD`, else `Comm/Fee`).
//! - `Borrow Fee Details` rows counted: rows exist only where fees
//!   were charged; the fee itself stays in the borrow ledger.
//! - Stock loan customer amounts captured wherever posted.
//!
//! Yield-on-cost (dividends ÷ `Cost Basis`) is not computed: dividends
//! are flows over the period while Cost Basis is one snapshot date;
//! the ratio is indicative at best.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{RowRef, Target};
use crate::targets::metrics::{SectionTally, UnitAccount, footer_row};

#[derive(Default)]
struct Book {
    dividends: Dec,
    credit: Dec,
    debit: Dec,
    borrow_fees: Dec,
    stock_loan: Dec,
    insured: Dec,
    borrow_rows: usize,
    withholding: Dec,
    commissions: Dec,
}

#[derive(Default)]
struct Accruals {
    div_gross: Dec,
    div_tax: Dec,
    div_net: Dec,
    int_paid: Dec,
    int_received: Dec,
}

/// Sections whose detail rows carry an account-year book entry.
const BOOKED: [&str; 5] = [
    "Dividends",
    "Withholding Tax",
    "Interest",
    "Trades",
    "Borrow Fee Details",
];

pub struct Income {
    books: BTreeMap<(String, String), Book>,
    accruals: Accruals,
    unit: UnitAccount,
    tally: SectionTally,
    notes: Vec<String>,
    dropped: usize,
}

impl Income {
    pub fn new() -> Self {
        Income {
            books: BTreeMap::new(),
            accruals: Accruals::default(),
            unit: UnitAccount::default(),
            tally: SectionTally::default(),
            notes: Vec::new(),
            dropped: 0,
        }
    }
}

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

fn bucket(desc: &str) -> fn(&mut Book, Dec) {
    let d = desc.to_ascii_lowercase();
    if d.contains("borrow") {
        |b: &mut Book, v| b.borrow_fees = b.borrow_fees + v
    } else if d.contains("syep") || d.contains("yield enhancement") {
        |b: &mut Book, v| b.stock_loan = b.stock_loan + v
    } else if d.contains("insured") {
        |b: &mut Book, v| b.insured = b.insured + v
    } else if d.contains("debit") {
        |b: &mut Book, v| b.debit = b.debit + v
    } else {
        |b: &mut Book, v| b.credit = b.credit + v
    }
}

impl Target for Income {
    fn name(&self) -> &'static str {
        "income"
    }

    fn on_file_begin(&mut self) {
        self.unit.begin_file();
        self.tally = SectionTally::default();
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        self.unit.on_meta(key, value);
    }

    fn on_file_end(&mut self) {
        for n in self.tally.footer_only_notes() {
            if !self.notes.contains(&n) {
                self.notes.push(n);
            }
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        self.unit.on_row(row);
        if matches!(
            row.title,
            "Dividends"
                | "Withholding Tax"
                | "Interest"
                | "Change in Dividend Accruals"
                | "Borrow Fee Details"
        ) {
            let foot = footer_row(row);
            self.tally.seen(row.title, foot);
            if foot {
                return;
            }
        }
        match row.title {
            "Change in Dividend Accruals" => {
                let a = &mut self.accruals;
                if let Some(v) = dec(row.cell("Gross Amount")) {
                    a.div_gross = a.div_gross + v;
                }
                if let Some(v) = dec(row.cell("Tax")) {
                    a.div_tax = a.div_tax + v;
                }
                if let Some(v) = dec(row.cell("Net Amount")) {
                    a.div_net = a.div_net + v;
                }
                return;
            }
            "Interest Accruals" => {
                let a = &mut self.accruals;
                if let Some(v) = dec(row.cell("Accrued Interest Paid")) {
                    a.int_paid = a.int_paid + v;
                }
                if let Some(v) = dec(row.cell("Accrued Interest Received")) {
                    a.int_received = a.int_received + v;
                }
                return;
            }
            _ => {}
        }
        let Some(year) = row.posting_date().and_then(dates::year) else {
            if BOOKED.contains(&row.title) || row.title.contains("Yield Enhancement Program") {
                self.dropped += 1;
            }
            return;
        };
        let key = (self.unit.account_of(row), year);
        match row.title {
            "Dividends" => {
                if let Some(v) = dec(row.cell("Amount")) {
                    let b = self.books.entry(key.clone()).or_default();
                    b.dividends = b.dividends + v;
                }
            }
            "Withholding Tax" => {
                if let Some(v) = dec(row.cell("Amount")) {
                    let b = self.books.entry(key.clone()).or_default();
                    b.withholding = b.withholding + v;
                }
            }
            "Interest" => {
                let (Some(v), desc) = (
                    dec(row.cell("Amount")),
                    row.cell("Description").unwrap_or(""),
                ) else {
                    return;
                };
                bucket(desc)(self.books.entry(key.clone()).or_default(), v);
            }
            "Trades" => {
                if let Some(v) = dec(row.cell("Comm in USD")).or_else(|| dec(row.cell("Comm/Fee")))
                {
                    let b = self.books.entry(key.clone()).or_default();
                    b.commissions = b.commissions + v;
                }
            }
            "Borrow Fee Details" => {
                if row.cell("Symbol").map(|s| s.trim() != "Total") == Some(true) {
                    self.books.entry(key.clone()).or_default().borrow_rows += 1;
                }
            }
            _ => {
                if row.title.contains("Yield Enhancement Program") {
                    let v = dec(row.cell("Interest Paid to Customer")).unwrap_or(Dec::ZERO)
                        + dec(row.cell("Fee Earned by Customer")).unwrap_or(Dec::ZERO)
                        + dec(row.cell("SYEP Fee Earned by Customer")).unwrap_or(Dec::ZERO);
                    if v != Dec::ZERO {
                        let b = self.books.entry(key.clone()).or_default();
                        b.stock_loan = b.stock_loan + v;
                    }
                }
            }
        }
    }

    fn report(&self) -> Value {
        let rows: Vec<Value> = self
            .books
            .iter()
            .map(|((account, year), b)| {
                Value::Obj(vec![
                    ("account".to_string(), Value::Str(account.clone())),
                    ("year".to_string(), Value::Str(year.clone())),
                    ("dividends".to_string(), Value::num(&b.dividends)),
                    ("credit_interest".to_string(), Value::num(&b.credit)),
                    ("debit_interest".to_string(), Value::num(&b.debit)),
                    ("borrow_fees".to_string(), Value::num(&b.borrow_fees)),
                    ("stock_loan".to_string(), Value::num(&b.stock_loan)),
                    ("insured_deposit".to_string(), Value::num(&b.insured)),
                    (
                        "borrow_fee_rows".to_string(),
                        Value::Num(b.borrow_rows.to_string()),
                    ),
                    ("withholding_tax".to_string(), Value::num(&b.withholding)),
                    ("commissions".to_string(), Value::num(&b.commissions)),
                ])
            })
            .collect();
        let a = &self.accruals;
        let mut notes = vec![
            "rows are IB's posted USD at posting time; accruals are a separate record set, never merged".to_string(),
        ];
        notes.extend(self.notes.iter().cloned());
        if self.dropped > 0 {
            notes.push(format!(
                "rows dropped for missing or unparseable date: {}",
                self.dropped
            ));
        }
        Value::Obj(vec![
            ("account_years".to_string(), Value::Arr(rows)),
            (
                "accruals".to_string(),
                Value::Obj(vec![
                    ("dividend_gross".to_string(), Value::num(&a.div_gross)),
                    ("dividend_withholding".to_string(), Value::num(&a.div_tax)),
                    ("dividend_net".to_string(), Value::num(&a.div_net)),
                    ("interest_accrued_paid".to_string(), Value::num(&a.int_paid)),
                    (
                        "interest_accrued_received".to_string(),
                        Value::num(&a.int_received),
                    ),
                ]),
            ),
            (
                "notes".to_string(),
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
