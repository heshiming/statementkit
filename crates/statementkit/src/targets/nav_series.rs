//! `nav-series`: the NAV chain one record per statement block, from the
//! `Change in Combined NAV` EAV (rows arrive tagged `Change in NAV` and
//! are retagged by the session).
//!
//! Per record: period (raw and ISO), starting/ending value, each change
//! component, all-in P&L (`Ending - Starting - Deposits & Withdrawals`)
//! and the block's self-reconciliation (`Ending - Starting` vs the sum
//! of the other keys). An absent component is reported `null` and
//! counted as 0 in the identity; it is not a printed zero. When the
//! session spans accounts each record carries `account` (the unit's
//! primary account) as its first key.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

const SECTION: &str = "Change in Combined NAV";
// XML and nav-only files carry the header under the raw tag; the
// session retitles the section for rows but fires on_section raw.
const RAW_SECTION: &str = "Change in NAV";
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
        Value::Obj(vec![
            (
                "records".to_string(),
                Value::Arr(self.stamp.records(&self.records)),
            ),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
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
    let is_range = known && from != to;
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
        (
            "grain".to_string(),
            Value::Str(
                if !known {
                    "unknown"
                } else if is_range {
                    "range"
                } else {
                    "day"
                }
                .to_string(),
            ),
        ),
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
