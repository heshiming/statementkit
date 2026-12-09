//! `nav-series`: the NAV chain. Activity/FLEX files contribute one
//! block record per statement block from the `Change in Combined NAV`
//! EAV (rows arrive tagged `Change in NAV` and are retagged by the
//! session). Portfolio-analysis files contribute point records: the
//! printed `NAV` column of the `Allocation by …` sections, one point
//! per period, deduped across the two sections, with same-day
//! `Deposits & Withdrawals` rows as `flows_net` (0 when a period has
//! no flow rows). A point carries only `period_from, period_to,
//! frequency, closing_nav, flows_net, identity_exact`.
//!
//! Per block record: period (raw and ISO), starting/ending value,
//! each change component, all-in P&L (`Ending - Starting - Deposits &
//! Withdrawals`) and the block's self-reconciliation (`Ending -
//! Starting` vs the sum of the other keys). An absent component is
//! reported `null` and counted as 0 in the identity; it is not a
//! printed zero.
//!
//! A point's `identity_exact` is tri-state: `NAV_t =
//! NAV_{t-1}·(1+return_t/100) + flows_t`, seeded from the file's
//! `Key Statistics` `BeginningNAV` anchor, with the account's own
//! printed benchmark-section return (`Consolidated` rollups, member
//! files their account id); `null` when the chain is unevaluable (no
//! seed, no printed return). Failures count in notes; printed values
//! are never adjusted. When the session spans accounts each record
//! carries `account` (the unit's primary account) as its first key.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::return_series::portfolio_ret;

const SECTION: &str = "Change in Combined NAV";
// XML and nav-only files carry the header under the raw tag; the
// session retitles the section for rows but fires on_section raw.
const RAW_SECTION: &str = "Change in NAV";
// Portfolio-analysis sections that feed the point records. The D&W
// title is shared with FLEX, so its harvest is gated on the file
// having shown a PA-only section first.
const PA_NAV_TITLES: [&str; 2] = [
    "Allocation by Asset Class",
    "Allocation by Financial Instrument",
];
const PA_BENCH: &str = "Time Period Benchmark Comparison";
const PA_FLOWS: &str = "Deposits & Withdrawals";
const PA_KS: &str = "Key Statistics";
type Period = (String, String);
type PointRow = (Dec, Option<Dec>);
type NavByPeriod = BTreeMap<Period, PointRow>;
const COMPONENTS: [&str; 10] = [
    "Mark-to-Market",
    "Interest",
    "Dividends",
    "Commissions",
    "Withholding Tax",
    "Change in Interest Accruals",
    "Change in Dividend Accruals",
    "Other FX Translations",
    "Position Transfers",
    "Deposits & Withdrawals",
];

#[derive(Default)]
struct Block {
    period: String,
    from: Option<String>,
    to: Option<String>,
    starting: Option<Dec>,
    ending: Option<Dec>,
    components: [Option<Dec>; COMPONENTS.len()],
}

pub struct NavSeries {
    period: String,
    file_from: Option<String>,
    file_to: Option<String>,
    blocks: Vec<Block>,
    stamp: AcctStamp,
    records: Vec<(Option<String>, Value)>,
    unparsed: usize,
    bad_identity: usize,
    bad_period: usize,
    // portfolio-analysis capture. Row-level values key on periods
    // only; accounts resolve at file end (`on_file_accounts` fires
    // there), so per-file buffers fold into account-keyed maps then.
    pa_file: bool,
    scope: Option<String>,
    anchor: Option<Dec>,
    file_navs: Vec<(Period, Dec)>,
    file_flows: BTreeMap<Period, Dec>,
    file_rets: BTreeMap<Period, Dec>,
    pa_navs: BTreeMap<Option<String>, NavByPeriod>,
    pa_flows: BTreeMap<(Option<String>, Period), Dec>,
    pa_rets: BTreeMap<(Option<String>, Period), Dec>,
    pa_bad: usize,
}

impl NavSeries {
    pub fn new() -> Self {
        NavSeries {
            period: String::new(),
            file_from: None,
            file_to: None,
            blocks: Vec::new(),
            stamp: AcctStamp::default(),
            records: Vec::new(),
            unparsed: 0,
            bad_identity: 0,
            bad_period: 0,
            pa_file: false,
            scope: None,
            anchor: None,
            file_navs: Vec::new(),
            file_flows: BTreeMap::new(),
            file_rets: BTreeMap::new(),
            pa_navs: BTreeMap::new(),
            pa_flows: BTreeMap::new(),
            pa_rets: BTreeMap::new(),
            pa_bad: 0,
        }
    }
}

impl Target for NavSeries {
    fn name(&self) -> &'static str {
        "nav-series"
    }

    fn on_file_begin(&mut self) {
        self.blocks.clear();
        self.file_from = None;
        self.file_to = None;
        self.pa_file = false;
        self.scope = None;
        self.anchor = None;
        self.file_navs.clear();
        self.file_flows.clear();
        self.file_rets.clear();
        self.stamp.begin_file();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        match key {
            "Period" => self.period = value.to_string(),
            "Period From" => self.file_from = Some(value.trim().to_string()),
            "Period To" => self.file_to = Some(value.trim().to_string()),
            _ => {}
        }
    }

    fn on_section(&mut self, title: &str, _fields: &[String]) {
        if title == SECTION || title == RAW_SECTION {
            self.blocks.push(Block {
                period: self.period.clone(),
                from: self.file_from.clone(),
                to: self.file_to.clone(),
                ..Default::default()
            });
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title == "Introduction" && row.label == "Introduction" {
            // Only rows LABELED Introduction carry scope: headerless
            // Profile rows ride the open section with shifted cells.
            self.pa_file = true;
            if let Some(a) = row.cell("Account").map(str::trim).filter(|a| !a.is_empty()) {
                self.scope = Some(a.to_string());
            }
            return;
        }
        if row.title == PA_KS {
            self.pa_file = true;
            if self.anchor.is_none() {
                self.anchor = row
                    .cell("BeginningNAV")
                    .filter(|s| !s.is_empty())
                    .and_then(|s| Dec::parse(s).ok());
            }
            return;
        }
        if PA_NAV_TITLES.contains(&row.title) {
            self.pa_file = true;
            if let Some((from, to, _)) = dates::series_date(row.cell("Date").unwrap_or("").trim()) {
                if let Some(raw) = row.cell("NAV").filter(|s| !s.is_empty()) {
                    match Dec::parse(raw) {
                        Ok(v) => self.file_navs.push(((from, to), v)),
                        Err(_) => self.pa_bad += 1,
                    }
                }
            }
            return;
        }
        if row.title == PA_BENCH {
            self.pa_file = true;
            if let Some((from, to, _)) = dates::series_date(row.cell("Date").unwrap_or("").trim()) {
                if let Some(r) = portfolio_ret(row, self.scope.as_deref()) {
                    self.file_rets.insert((from, to), r);
                }
            }
            return;
        }
        if row.title == PA_FLOWS && self.pa_file {
            // the projection renames this section's Date to Settle Date
            let raw_date = row
                .cell("Settle Date")
                .or_else(|| row.cell("Date"))
                .unwrap_or("")
                .trim();
            let key = dates::series_date(raw_date);
            let amount =
                row.cell("Amount")
                    .filter(|s| !s.is_empty())
                    .and_then(|s| match Dec::parse(s) {
                        Ok(v) => Some(v),
                        Err(_) => {
                            self.pa_bad += 1;
                            None
                        }
                    });
            if let (Some((from, to, _)), Some(v)) = (key, amount) {
                let entry = self.file_flows.entry((from, to)).or_insert(Dec::ZERO);
                *entry = *entry + v;
            }
            return;
        }
        if row.title != SECTION {
            return;
        }
        let Some(field) = row.cell("Field") else {
            return;
        };
        let Some(raw) = row.cell("Value") else { return };
        let Some(block) = self.blocks.last_mut() else {
            return;
        };
        let parsed = match Dec::parse(raw) {
            Ok(v) => Some(v),
            Err(_) => {
                self.unparsed += 1;
                None
            }
        };
        match field {
            "Starting Value" => block.starting = parsed,
            "Ending Value" => block.ending = parsed,
            _ => {
                if let Some(i) = COMPONENTS.iter().position(|k| *k == field) {
                    block.components[i] = parsed;
                }
            }
        }
    }

    fn on_file_end(&mut self) {
        for block in self.blocks.drain(..) {
            let acct = self.stamp.current();
            self.records.push((
                acct,
                record_json(block, &mut self.bad_identity, &mut self.bad_period),
            ));
        }
        let acct = self.stamp.current();
        for ((from, to), nav) in self.file_navs.drain(..) {
            let anchor = self.anchor;
            self.pa_navs
                .entry(acct.clone())
                .or_default()
                .entry((from, to))
                .or_insert((nav, anchor));
        }
        for (period, v) in self.file_flows.iter() {
            *self
                .pa_flows
                .entry((acct.clone(), period.clone()))
                .or_insert(Dec::ZERO) = *self
                .pa_flows
                .get(&(acct.clone(), period.clone()))
                .unwrap_or(&Dec::ZERO)
                + *v;
        }
        for (period, v) in self.file_rets.iter() {
            self.pa_rets.insert((acct.clone(), period.clone()), *v);
        }
    }

    fn report(&self) -> Value {
        let mut notes = Vec::new();
        notes.push(Value::Str(
            "absent component keys are null and count as 0 in the identity".to_string(),
        ));
        if self.unparsed > 0 {
            notes.push(Value::Str(format!(
                "EAV values that failed to parse: {}",
                self.unparsed
            )));
        }
        if self.bad_identity > 0 {
            notes.push(Value::Str(format!(
                "blocks failing the End-Start = sum(keys) identity: {}",
                self.bad_identity
            )));
        }
        if self.bad_period > 0 {
            notes.push(Value::Str(format!(
                "blocks with an unparsable statement Period: {}",
                self.bad_period
            )));
        }
        let mut recs = self.records.clone();
        let mut points = 0usize;
        let mut residuals = 0usize;
        for (acct, periods) in &self.pa_navs {
            let mut prev: Option<Dec> = None;
            for (period, (nav, anchor)) in periods {
                points += 1;
                let flows = self
                    .pa_flows
                    .get(&(acct.clone(), period.clone()))
                    .copied()
                    .unwrap_or(Dec::ZERO);
                let ret = self.pa_rets.get(&(acct.clone(), period.clone()));
                let exact = match (prev.or(*anchor), ret) {
                    (Some(p), Some(&r)) => {
                        let unit = Dec::ONE.to_scaled();
                        let pred = Dec::scaled(p.to_scaled() * (unit + r.to_scaled() / 100) / unit)
                            + flows;
                        let d = (pred.to_scaled() - nav.to_scaled()).abs();
                        let scale = pred.to_scaled().abs().max(nav.to_scaled().abs());
                        let ok = d <= scale / 10000;
                        if !ok {
                            residuals += 1;
                        }
                        Some(ok)
                    }
                    _ => None,
                };
                prev = Some(*nav);
                recs.push((acct.clone(), point_json(period, *nav, flows, exact)));
            }
        }
        if points > 0 {
            notes.push(Value::Str(format!(
                "NAV chain residuals against printed returns: {}",
                residuals
            )));
        }
        if self.pa_bad > 0 {
            notes.push(Value::Str(format!(
                "portfolio NAV and flow cells that failed to parse: {}",
                self.pa_bad
            )));
        }
        Value::Obj(vec![
            ("records".to_string(), Value::Arr(self.stamp.records(&recs))),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

fn point_json(period: &Period, nav: Dec, flows: Dec, exact: Option<bool>) -> Value {
    let (from, to) = period;
    Value::Obj(vec![
        ("period_from".to_string(), Value::Str(from.clone())),
        ("period_to".to_string(), Value::Str(to.clone())),
        (
            "frequency".to_string(),
            Value::Str(dates::frequency_or_unknown(Some(from), Some(to)).to_string()),
        ),
        ("closing_nav".to_string(), Value::num(&nav)),
        ("flows_net".to_string(), Value::num(&flows)),
        (
            "identity_exact".to_string(),
            match exact {
                Some(b) => Value::Bool(b),
                None => Value::Null,
            },
        ),
    ])
}

fn record_json(block: Block, bad_identity: &mut usize, bad_period: &mut usize) -> Value {
    // Stated period text wins; XML statements name a period kind and
    // carry the dates in the Period From/To meta.
    let stated = dates::stated_period(&block.period);
    let from = stated
        .as_ref()
        .and_then(|t| t.0.clone())
        .or_else(|| block.from.clone());
    let to = stated
        .as_ref()
        .and_then(|t| t.1.clone())
        .or_else(|| block.to.clone());
    let known = from.is_some() && to.is_some();
    if !known {
        *bad_period += 1;
    }
    let frequency = dates::frequency_or_unknown(from.as_deref(), to.as_deref());
    let dw = || {
        block.components[COMPONENTS
            .iter()
            .position(|k| *k == "Deposits & Withdrawals")
            .unwrap()]
    };
    let identity_ok = match (block.starting, block.ending) {
        (Some(s), Some(e)) => {
            let mut sum = Dec::ZERO;
            for c in block.components.iter().flatten() {
                sum = sum + *c;
            }
            s + sum == e
        }
        _ => false,
    };
    if !identity_ok {
        *bad_identity += 1;
    }
    let day_pnl = match (block.starting, block.ending) {
        (Some(s), Some(e)) => Some(e - s - dw().unwrap_or(Dec::ZERO)),
        _ => None,
    };
    let mut comps = Vec::new();
    for (i, name) in COMPONENTS.iter().enumerate() {
        comps.push((
            (*name).to_string(),
            match block.components[i] {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ));
    }
    Value::Obj(vec![
        ("period".to_string(), Value::Str(block.period.clone())),
        (
            "period_from".to_string(),
            match from {
                Some(v) => Value::Str(v),
                None => Value::Null,
            },
        ),
        (
            "period_to".to_string(),
            match to {
                Some(v) => Value::Str(v),
                None => Value::Null,
            },
        ),
        ("frequency".to_string(), Value::Str(frequency.to_string())),
        (
            "opening_nav".to_string(),
            match block.starting {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
        (
            "closing_nav".to_string(),
            match block.ending {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
        (
            "period_pnl".to_string(),
            match day_pnl {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
        ("components".to_string(), Value::Obj(comps)),
        ("identity_exact".to_string(), Value::Bool(identity_ok)),
    ])
}
