//! `economics`: Decision-table activity keys per account-year.
//!
//! One record per (leg, year), the leg keyed as in `capital-base`
//! (row `Account`, else the file's Account ID). Every key divides by
//! `avg_nav`, the mean of the file `Ending Value` NAVs in the group
//! (month-average basis; min/max disclosed — one deposit dilutes).
//!
//! - `turnover_pct` = min(gross buys, gross sells) / avg_nav x 100 —
//!   PERCENT scale, the SEC-prospectus convention; gross is
//!   |Quantity x Trade Price| on base-ccy `Trades` rows.
//! - `cost_ratio` = (|commissions| + |borrow fees|) / avg_nav.
//! - `income_yield` = gross_div / avg_nav, gross_div = Dividends
//!   postings − Withholding Tax postings (wwt is negative), so
//!   `tax_efficiency` = 1 − |wwt| / gross_div is on the gross basis.
//! - `effective_borrow_rate` = |debit interest| / mean negative Cash
//!   Report balance, null without a negative day; the Cash Report is
//!   a month-average, so the rate reads over the statement year.
//! - `win_rate`, `payoff_ratio`, `expectancy` on the file-grain
//!   ledger series (realized + carry, same rows as `capital-base`).
//!
//! Sign classification decides debit vs credit interest, never the
//! description wording; rows in a foreign currency are counted and
//! dropped, never mixed.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json;
use crate::json::Value;
use crate::target::{RowRef, Target};
use crate::targets::metrics::{Ledger, bare_id, leg_of, leg_pnl, opt_num};

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

fn absd(d: Dec) -> Dec {
    if d < Dec::ZERO { -d } else { d }
}

#[derive(Default)]
struct Group {
    navs: Vec<Dec>,
    cashes: Vec<Dec>,
    buys: Dec,
    sells: Dec,
    commissions: Dec,
    borrow_fees: Dec,
    dividends: Dec,
    wwt: Dec,
    debit_interest: Dec,
    sums: BTreeMap<(String, String), Dec>,
    non_usd: usize,
}

pub struct Economics {
    year: String,
    period: Option<(String, String)>,
    base_ccy: String,
    file_account: Option<String>,
    file_ending: Option<Dec>,
    file_cash: Option<Dec>,
    groups: BTreeMap<(String, String), Group>,
}

impl Economics {
    pub fn new() -> Self {
        Economics {
            year: String::new(),
            period: None,
            base_ccy: String::new(),
            file_account: None,
            file_ending: None,
            file_cash: None,
            groups: BTreeMap::new(),
        }
    }

    fn add_pnl(&mut self, row: &RowRef, leg: &str) {
        let Some(pnl) = leg_pnl(row) else {
            return;
        };
        let Some((from, to)) = self.period.clone() else {
            return;
        };
        let g = self
            .groups
            .entry((self.year.clone(), leg.to_string()))
            .or_default();
        let e = g.sums.entry((from, to)).or_default();
        *e = *e + pnl;
    }
}

impl Target for Economics {
    fn name(&self) -> &'static str {
        "economics"
    }

    fn on_file_begin(&mut self) {
        self.year = String::new();
        self.period = None;
        self.file_account = None;
        self.file_ending = None;
        self.file_cash = None;
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        match key {
            "Period" => {
                self.period = dates::stated_period(value).and_then(|(f, t, _)| Some((f?, t?)));
                self.year = self
                    .period
                    .as_ref()
                    .map(|(f, _)| f[..4].to_string())
                    .unwrap_or_default();
            }
            "Currency" => self.base_ccy = value.trim().to_string(),
            "Account ID" => self.file_account = Some(bare_id(value)),
            _ => {}
        }
    }

    fn on_file_end(&mut self) {
        if self.year.is_empty() {
            return;
        }
        let leg = self
            .file_account
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        let g = self.groups.entry((self.year.clone(), leg)).or_default();
        if let Some(v) = self.file_ending {
            g.navs.push(v);
        }
        if let Some(c) = self.file_cash {
            g.cashes.push(c);
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        if matches!(row.title, "Change in NAV" | "Change in Combined NAV") {
            let key = row.cell("Key").or_else(|| row.cell("Field"));
            if key == Some("Ending Value") {
                self.file_ending = dec(row.cell("Value"));
            }
            return;
        }
        if row.title == "Cash Report" {
            if row.cell("Category").unwrap_or("") == "Base Currency Summary" {
                self.file_cash = dec(row.cell("Total"));
            }
            return;
        }
        if self.year.is_empty() {
            return;
        }
        let leg = leg_of(row, &self.file_account);
        if let Some(ccy) = row.cell("Currency") {
            if !self.base_ccy.is_empty() && ccy != self.base_ccy {
                self.groups
                    .entry((self.year.clone(), leg))
                    .or_default()
                    .non_usd += 1;
                return;
            }
        }
        match row.title {
            "Trades" => {
                if let (Some(q), Some(p)) =
                    (dec(row.cell("Quantity")), dec(row.cell("Trade Price")))
                {
                    let gross = absd(q * p);
                    let g = self
                        .groups
                        .entry((self.year.clone(), leg.clone()))
                        .or_default();
                    match row.cell("Buy/Sell").map(|s| s.to_ascii_uppercase()) {
                        Some(bs) if bs == "BUY" => g.buys = g.buys + gross,
                        Some(bs) if bs == "SELL" => g.sells = g.sells + gross,
                        _ => {}
                    }
                }
                if let Some(c) = dec(row.cell("Comm/Fee")) {
                    let g = self
                        .groups
                        .entry((self.year.clone(), leg.clone()))
                        .or_default();
                    g.commissions = g.commissions + c;
                }
            }
            "Dividends" => {
                if let Some(v) = dec(row.cell("Amount")) {
                    let g = self
                        .groups
                        .entry((self.year.clone(), leg.clone()))
                        .or_default();
                    g.dividends = g.dividends + v;
                }
            }
            "Withholding Tax" => {
                if let Some(v) = dec(row.cell("Amount")) {
                    let g = self
                        .groups
                        .entry((self.year.clone(), leg.clone()))
                        .or_default();
                    g.wwt = g.wwt + v;
                }
            }
            "Interest" => {
                if let Some(v) = dec(row.cell("Amount")) {
                    if v < Dec::ZERO {
                        let g = self
                            .groups
                            .entry((self.year.clone(), leg.clone()))
                            .or_default();
                        g.debit_interest = g.debit_interest + v;
                    }
                }
            }
            "Borrow Fee Details" => {
                if let Some(v) = dec(row.cell("Borrow Fee")) {
                    let g = self
                        .groups
                        .entry((self.year.clone(), leg.clone()))
                        .or_default();
                    g.borrow_fees = g.borrow_fees + v;
                }
            }
            _ => {}
        }
        self.add_pnl(row, &leg);
    }

    fn report(&self) -> Value {
        let mut records: Vec<Value> = Vec::new();
        for ((year, leg), g) in &self.groups {
            let navs: Vec<f64> = g.navs.iter().map(|v| v.to_f64()).collect();
            let avg = if navs.is_empty() {
                None
            } else {
                Some(navs.iter().sum::<f64>() / navs.len() as f64)
            };
            let avg_pos = avg.filter(|a| *a > 0.0);
            let gross_div = g.dividends - g.wwt;
            let pnls: Vec<f64> = g.sums.values().map(|v| v.to_f64()).collect();
            let m = Ledger::new(&pnls);
            let neg: Vec<f64> = g
                .cashes
                .iter()
                .filter(|c| **c < Dec::ZERO)
                .map(|c| c.to_f64())
                .collect();
            let borrow_rate = if neg.is_empty() {
                None
            } else {
                let avg_neg = neg.iter().sum::<f64>() / neg.len() as f64;
                Some(absd(g.debit_interest).to_f64() / avg_neg.abs())
            };
            let turnover = match avg_pos {
                Some(a) if g.buys > Dec::ZERO && g.sells > Dec::ZERO => {
                    let gross_min = g.buys.min(g.sells);
                    Some(gross_min.to_f64() / a * 100.0)
                }
                _ => None,
            };
            let nav_min = g.navs.iter().min().map(Value::num).unwrap_or(Value::Null);
            let nav_max = g.navs.iter().max().map(Value::num).unwrap_or(Value::Null);
            records.push(Value::Obj(vec![
                ("account".to_string(), Value::Str(leg.clone())),
                ("year".to_string(), Value::Str(year.clone())),
                ("months".to_string(), Value::Num(g.navs.len().to_string())),
                (
                    "avg_nav".to_string(),
                    avg.map_or(Value::Null, |a| Value::Num(json::ratio_text(a))),
                ),
                ("nav_min".to_string(), nav_min),
                ("nav_max".to_string(), nav_max),
                (
                    "turnover_pct".to_string(),
                    match turnover {
                        Some(t) => Value::Num(json::ratio_text(t)),
                        None => Value::Null,
                    },
                ),
                (
                    "cost_ratio".to_string(),
                    avg_pos.map_or(Value::Null, |a| {
                        Value::Num(json::ratio_text(
                            (absd(g.commissions) + absd(g.borrow_fees)).to_f64() / a,
                        ))
                    }),
                ),
                (
                    "income_yield".to_string(),
                    avg_pos.map_or(Value::Null, |a| {
                        Value::Num(json::ratio_text(gross_div.to_f64() / a))
                    }),
                ),
                (
                    "tax_efficiency".to_string(),
                    if gross_div > Dec::ZERO {
                        Value::Num(json::ratio_text(
                            1.0 - absd(g.wwt).to_f64() / gross_div.to_f64(),
                        ))
                    } else {
                        Value::Null
                    },
                ),
                ("effective_borrow_rate".to_string(), opt_num(borrow_rate)),
                ("win_rate".to_string(), opt_num(m.win_rate())),
                ("payoff_ratio".to_string(), opt_num(m.payoff_ratio())),
                (
                    "expectancy".to_string(),
                    Value::Num(json::ratio_text(m.mean)),
                ),
                (
                    "non_usd_rows".to_string(),
                    Value::Num(g.non_usd.to_string()),
                ),
            ]));
        }
        Value::Obj(vec![
            ("records".to_string(), Value::Arr(records)),
            (
                "notes".to_string(),
                Value::Arr(vec![
                    Value::Str("avg_nav is the mean of the file Ending Values, month-average basis; min/max disclosed — one deposit dilutes the ratio".to_string()),
                    Value::Str("turnover_pct is PERCENT scale (35.0 = 35%), min(gross buys, gross sells): the SEC-prospectus convention".to_string()),
                    Value::Str("gross_div = Dividends postings − Withholding Tax postings (wwt negative), so tax_efficiency is on the gross basis".to_string()),
                    Value::Str("effective_borrow_rate reads over the statement year: the Cash Report carries month-average balances, not daily ones".to_string()),
                    Value::Str("win_rate/payoff_ratio/expectancy run on the file-grain ledger series (realized + carry), legs keyed as in capital-base".to_string()),
                ]),
            ),
        ])
    }
}
