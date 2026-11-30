//! `subaccount-ledger`: dollars per attributed account, before
//! any convention.
//!
//! Sums `Account`-tagged USD rows per leg per file period:
//! `Trades` `Realized P/L` + `Comm/Fee`, `Dividends` `Amount`,
//! `Interest` `Amount`, `Borrow Fee Details` `Borrow Fee`. Rows
//! whose `Currency` differs from the base currency are counted
//! and dropped, never mixed. Files sharing one (leg, period) key
//! overwrite instead of double-adding.
//!
//! Then the metrics that never divide by capital:
//!
//! ```text
//! $MaxDD   = min over t of (cum_t - max_{s<=t} cum_s)
//! Sharpe   = mean(PnL_t) / sd(PnL_t) x sqrt(periods/year),
//!            population sd; annualized by the median spacing
//!            of the period series
//! Recovery = sum PnL / |$MaxDD|
//! PF       = sum PnL_t>0 / |sum PnL_t<0|
//! ```
//!
//! Sharpe here IS the ratio, not a proxy: for any constant
//! capital K, mean(PnL/K)/sd(PnL/K) = mean/sd — K cancels. What
//! dies without a base is only the level (%-return, %-vol).
//!
//! The ledger is realized + carry: `Open Positions` has no
//! `Account` column, so open marks are unattributable and across
//! window ends the ledger misses the unrealized delta — reconcile
//! with `Change in Combined NAV` before labelling it P&L.
//! Dividend accruals stay out (postings only). `Deposits &
//! Withdrawals` never names a member, so "cumulative ledger =
//! sub's balance" holds only if its master never funded it.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{RowRef, Target};
use crate::targets::metrics::{
    DayKey, Ledger, bare_id, leg_of, leg_pnl, leg_series, metrics_value, period_spans, pp_year,
};

pub struct SubaccountLedger {
    base_ccy: String,
    period: Option<(String, String)>,
    file_account: Option<String>,
    sums: BTreeMap<DayKey, Dec>,
    excluded: BTreeMap<String, BTreeMap<String, usize>>,
}

impl SubaccountLedger {
    pub fn new() -> Self {
        SubaccountLedger {
            base_ccy: String::new(),
            period: None,
            file_account: None,
            sums: BTreeMap::new(),
            excluded: BTreeMap::new(),
        }
    }
}

impl SubaccountLedger {
    fn add(&mut self, leg: &str, pnl: Dec) {
        let (from, to) = match &self.period {
            Some(p) => p.clone(),
            None => return,
        };
        let e = self.sums.entry((leg.to_string(), from, to)).or_default();
        *e = *e + pnl;
    }

    fn exclude(&mut self, leg: &str, section: &str) {
        *self
            .excluded
            .entry(leg.to_string())
            .or_default()
            .entry(format!("{section}: non-USD"))
            .or_default() += 1;
    }
}

impl Target for SubaccountLedger {
    fn name(&self) -> &'static str {
        "subaccount-ledger"
    }

    fn on_file_begin(&mut self) {
        self.period = None;
        self.file_account = None;
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        match key {
            "Period" => {
                self.period = dates::stated_period(value).and_then(|(f, t, _)| Some((f?, t?)));
            }
            "Currency" => self.base_ccy = value.trim().to_string(),
            "Account ID" => self.file_account = Some(bare_id(value)),
            _ => {}
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        let pnl = match leg_pnl(row) {
            Some(p) => p,
            None => return,
        };
        let leg = leg_of(row, &self.file_account);
        if let Some(ccy) = row.cell("Currency") {
            if !self.base_ccy.is_empty() && ccy != self.base_ccy {
                self.exclude(&leg, row.title);
                return;
            }
        }
        self.add(&leg, pnl);
    }

    fn report(&self) -> Value {
        let legs = leg_series(&self.sums);
        let mut list: Vec<Value> = Vec::new();
        for (leg, mut series) in legs {
            series.sort_by(|a, b| a.0.cmp(&b.0));
            let pnls: Vec<f64> = series.iter().map(|(_, p)| p.to_f64()).collect();
            let m = Ledger::new(&pnls);
            let pp_year = pp_year(&period_spans(&series));
            let series_v: Vec<Value> = series
                .iter()
                .map(|((from, to), pnl)| {
                    Value::Obj(vec![
                        ("period_from".to_string(), Value::Str(from.clone())),
                        ("period_to".to_string(), Value::Str(to.clone())),
                        ("pnl".to_string(), Value::num(pnl)),
                    ])
                })
                .collect();
            let excluded_v = self
                .excluded
                .get(&leg)
                .map(|m| {
                    Value::Arr(
                        m.iter()
                            .map(|(k, c)| {
                                Value::Obj(vec![
                                    ("reason".to_string(), Value::Str(k.clone())),
                                    ("rows".to_string(), Value::Num(c.to_string())),
                                ])
                            })
                            .collect(),
                    )
                })
                .unwrap_or_else(|| Value::Arr(Vec::new()));
            list.push(Value::Obj(vec![
                ("account".to_string(), Value::Str(leg)),
                ("series".to_string(), Value::Arr(series_v)),
                ("metrics".to_string(), metrics_value(&m, pp_year)),
                ("excluded_rows".to_string(), excluded_v),
            ]));
        }
        Value::Obj(vec![
            ("legs".to_string(), Value::Arr(list)),
            (
                "notes".to_string(),
                Value::Arr(vec![
                    Value::Str("realized + carry only: Open Positions has no Account column, open marks are unattributable; reconcile with Change in Combined NAV before labelling it P&L".to_string()),
                    Value::Str("Sharpe is the ratio itself, not a proxy: a constant capital base cancels; only %-level dies without one".to_string()),
                    Value::Str("postings only: dividend accruals stay out; non-USD rows counted and dropped, never mixed".to_string()),
                    Value::Str("Deposits & Withdrawals never name a member: cumulative ledger equals a sub's balance only if its master never funded it".to_string()),
                    Value::Str("population sd; annualized by the median spacing of the period series".to_string()),
                ]),
            ),
        ])
    }
}
