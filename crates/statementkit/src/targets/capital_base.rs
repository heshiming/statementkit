//! `capital-base`: express the ledger in percent of a declared K.
//!
//! The dollar ledger (`Account`-tagged USD rows: Trades realized +
//! commission, Dividends/Interest amounts, Borrow Fee) per leg per
//! file period, then percent levels against disclosed bases:
//!
//! - `notional`: the managed-futures convention (100k / 500k / 2M),
//!   applied identically to every leg so %-levels are at least
//!   comparable among themselves;
//! - `family-nav`: the collateral actually standing there — K is the
//!   time-average of the file `Ending Value` NAVs; watch outlier
//!   months (one deposit can multiply the base and silently dilute
//!   the ratio — the base min/max is disclosed);
//! - `vol-target`: K = realized annual $-vol ÷ target-vol (15%
//!   default, `?vol_target=` knob), the capital whose risk budget
//!   equals the risk actually taken.
//!
//! K is held constant and never compounded: levels annualize
//! additively (`return_annualized = mean(pnl)/K x periods/yr`) and the
//! level label is "cumulated % of notional capital", never CAGR.
//! Across every base Sharpe, Recovery and PF are identical — the
//! level is the convention, the ratios are the fact.
//!
//! Margin consumed — the cleanest economic base for a margin-funded
//! book — is invisible: no Flex export in this family carries any
//! margin field, so no base of that kind is offered.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json;
use crate::json::Value;
use crate::target::{Params, RowRef, Target};
use crate::targets::metrics::{
    DayKey, Ledger, NOTIONALS, bare_id, leg_of, leg_pnl, leg_series, levels, num, opt_num,
    period_spans, pp_year,
};

const VOL_TARGET: f64 = 0.15;

pub struct CapitalBase {
    vol_target: f64,
    base_ccy: String,
    period: Option<(String, String)>,
    file_account: Option<String>,
    sums: BTreeMap<DayKey, Dec>,
    navs: BTreeMap<String, Dec>,
    excluded_non_usd: usize,
}

impl CapitalBase {
    pub fn new(params: &mut Params) -> Option<Self> {
        let v = params.take_f64("vol_target", 0.0, 1.0).ok()?;
        let vol_target = match v {
            Some(v) if v > 0.0 => v,
            Some(_) => return None,
            None => VOL_TARGET,
        };
        Some(CapitalBase {
            vol_target,
            base_ccy: String::new(),
            period: None,
            file_account: None,
            sums: BTreeMap::new(),
            navs: BTreeMap::new(),
            excluded_non_usd: 0,
        })
    }
}

impl Target for CapitalBase {
    fn name(&self) -> &'static str {
        "capital-base"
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
        if matches!(row.title, "Change in NAV" | "Change in Combined NAV") {
            let key = row.cell("Key").or_else(|| row.cell("Field"));
            if key == Some("Ending Value") {
                if let (Some(v), Some((_, to))) = (dec(row.cell("Value")), &self.period) {
                    self.navs.insert(to.clone(), v);
                }
            }
            return;
        }
        let pnl = match leg_pnl(row) {
            Some(p) => p,
            None => return,
        };
        if let Some(ccy) = row.cell("Currency") {
            if !self.base_ccy.is_empty() && ccy != self.base_ccy {
                self.excluded_non_usd += 1;
                return;
            }
        }
        let leg = leg_of(row, &self.file_account);
        let (from, to) = match &self.period {
            Some(p) => p.clone(),
            None => return,
        };
        let e = self.sums.entry((leg, from, to)).or_default();
        *e = *e + pnl;
    }

    fn report(&self) -> Value {
        let legs = leg_series(&self.sums);
        let nav_vals: Vec<f64> = self.navs.values().map(|v| v.to_f64()).collect();
        let nav_mean = if nav_vals.is_empty() {
            None
        } else {
            Some(nav_vals.iter().sum::<f64>() / nav_vals.len() as f64)
        };
        let mut list: Vec<Value> = Vec::new();
        for (leg, mut series) in legs {
            series.sort_by(|a, b| a.0.cmp(&b.0));
            let pnls: Vec<f64> = series.iter().map(|(_, p)| p.to_f64()).collect();
            let m = Ledger::new(&pnls);
            let pp_year = pp_year(&period_spans(&series));
            let mut bases: Vec<Value> = Vec::new();
            for k in NOTIONALS {
                bases.push(levels("notional", k, &m, pp_year, Vec::new()));
            }
            if let Some(k) = nav_mean {
                if k > 0.0 {
                    let extra = vec![
                        ("nav_min".to_string(), min_v(&nav_vals)),
                        ("nav_max".to_string(), max_v(&nav_vals)),
                    ];
                    bases.push(levels("family-nav", k, &m, pp_year, extra));
                }
            }
            if m.sd > 0.0 {
                if let Some(pp) = pp_year {
                    let k = m.sd * pp.sqrt() / self.vol_target;
                    bases.push(levels("vol-target", k, &m, pp_year, Vec::new()));
                }
            }
            list.push(Value::Obj(vec![
                ("account".to_string(), Value::Str(leg)),
                (
                    "ratios".to_string(),
                    Value::Obj(vec![
                        (
                            "sharpe_annualized".to_string(),
                            opt_num(m.sharpe(0.0, Some(pp_year.unwrap_or(1.0)))),
                        ),
                        ("max_drawdown_usd".to_string(), num(m.max_dd)),
                        ("recovery".to_string(), opt_num(m.recovery())),
                        ("profit_factor".to_string(), opt_num(m.profit_factor())),
                    ]),
                ),
                ("bases".to_string(), Value::Arr(bases)),
            ]));
        }
        let mut notes = vec![
            Value::Str("K is constant and never compounded: levels annualize additively; the level label is cumulated % of notional capital, never CAGR".to_string()),
            Value::Str("across every base Sharpe, Recovery and PF are identical: the level is the convention, the ratios are the fact".to_string()),
            Value::Str("margin-consumed base not offered: no export in this statement family carries any margin field".to_string()),
        ];
        if self.excluded_non_usd > 0 {
            notes.push(Value::Str(format!(
                "non-USD ledger rows counted and dropped, never mixed: {}",
                self.excluded_non_usd
            )));
        }
        Value::Obj(vec![
            ("legs".to_string(), Value::Arr(list)),
            (
                "vol_target".to_string(),
                Value::Num(json::ratio_text(self.vol_target)),
            ),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

fn min_v(vals: &[f64]) -> Value {
    num(vals.iter().cloned().fold(f64::INFINITY, f64::min))
}

fn max_v(vals: &[f64]) -> Value {
    num(vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
}
