//! `twr`: IB's own time-weighted return per statement period.
//!
//! Every activity file can carry two `Net Asset Value` tables: table 1
//! (`Asset Class | Prior Total | Current Long | Current Short |
//! Current Total | Change`) and table 2 (`Asset Class | Time
//! Weighted Rate of Return`, same row order). The `Total` row is
//! the whole account. Where table 2 is absent, the fallback is the
//! NAV chain: (End - Start - Deposits & Withdrawals) / Start.
//! A unit emits a record when it states any rate or any NAV anchor;
//! with table 1 absent the `Change in Combined NAV` EAV values echo
//! into `opening_nav`/`closing_nav`. The Flex projection delivers the
//! stated rate as a `Time Weighted Rate of Return` EAV field at
//! percent scale (real-pull probed) — the CSV twin of that slot is
//! table 2, so the record sources from `table2` either way.
//! Periods chain multiplicatively; the TWR column is never averaged.
//! When the session spans accounts each record carries `account` (the
//! unit's primary account) as its first key.

use crate::dates;
use crate::dec::Dec;
use crate::json::{self, Value};
use crate::target::{AcctStamp, RowRef, Target};

const NAV_SECTION: &str = "Change in Combined NAV";
const TWR_FIELD: &str = "Time Weighted Rate of Return";

/// Percent-scale cell to decimal fraction, rounded at the Dec scale.
fn div100(d: Dec) -> Dec {
    let s = d.to_scaled();
    let q = ((s.unsigned_abs() + 50) / 100) as i128;
    Dec::scaled(if s < 0 { -q } else { q })
}

#[derive(Default)]
struct File {
    period: String,
    from: Option<String>,
    to: Option<String>,
    prior_total: Option<Dec>,
    current_total: Option<Dec>,
    stated: Option<Dec>,
    stated_rescaled: bool,
    starting: Option<Dec>,
    ending: Option<Dec>,
    flows: Dec,
}

pub struct Twr {
    file: File,
    stamp: AcctStamp,
    records: Vec<(Option<String>, Value)>,
    rates: Vec<(String, String, Option<f64>)>, // from, to, rate
    no_t2: usize,
    no_total: usize,
    rescaled: usize,
    bad_period: usize,
}

impl Twr {
    pub fn new() -> Self {
        Twr {
            file: File::default(),
            stamp: AcctStamp::default(),
            records: Vec::new(),
            rates: Vec::new(),
            no_t2: 0,
            no_total: 0,
            rescaled: 0,
            bad_period: 0,
        }
    }

    fn finish_file(&mut self) {
        let f = std::mem::take(&mut self.file);
        let fallback = match (f.starting, f.ending) {
            (Some(s), Some(e)) if s > Dec::ZERO => Some((e - s - f.flows).to_f64() / s.to_f64()),
            _ => None,
        };
        let rate = f.stated.map(|d| d.to_f64()).or(fallback);
        // Rate or anchor: a unit with neither printed anything to say.
        if rate.is_none()
            && f.prior_total.is_none()
            && f.current_total.is_none()
            && f.starting.is_none()
            && f.ending.is_none()
        {
            return;
        }
        if f.stated_rescaled {
            self.rescaled += 1;
        }
        let source = if f.stated.is_some() {
            "table2"
        } else if rate.is_some() {
            "nav_chain"
        } else {
            "none"
        };
        if source == "nav_chain" {
            self.no_t2 += 1;
        }
        // Stated period text wins; XML statements name a period kind
        // and carry the dates in the Period From/To meta.
        let stated = dates::stated_period(&f.period);
        let from = stated
            .as_ref()
            .and_then(|t| t.0.clone())
            .or_else(|| f.from.clone());
        let to = stated
            .as_ref()
            .and_then(|t| t.1.clone())
            .or_else(|| f.to.clone());
        let (from, to, frequency) = match (&from, &to) {
            (Some(a), Some(b)) => (a.clone(), b.clone(), dates::frequency(a, b)),
            _ => {
                self.bad_period += 1;
                (String::new(), String::new(), "unknown")
            }
        };
        // Anchor echo (printed cells, never arithmetic): table 1 wins;
        // without it the EAV starting/ending values stand.
        let opening = f.prior_total.or(f.starting);
        let closing = f.current_total.or(f.ending);
        if f.prior_total.is_some() && f.current_total.is_none() {
            self.no_total += 1;
        }
        let acct = self.stamp.current();
        self.records.push((
            acct,
            Value::Obj(vec![
                ("period".to_string(), Value::Str(f.period.clone())),
                (
                    "period_from".to_string(),
                    if from.is_empty() {
                        Value::Null
                    } else {
                        Value::Str(from.clone())
                    },
                ),
                (
                    "period_to".to_string(),
                    if to.is_empty() {
                        Value::Null
                    } else {
                        Value::Str(to.clone())
                    },
                ),
                ("frequency".to_string(), Value::Str(frequency.to_string())),
                (
                    "opening_nav".to_string(),
                    match opening {
                        Some(v) => Value::num(&v),
                        None => Value::Null,
                    },
                ),
                (
                    "closing_nav".to_string(),
                    match closing {
                        Some(v) => Value::num(&v),
                        None => Value::Null,
                    },
                ),
                (
                    "twr_stated".to_string(),
                    match f.stated {
                        Some(v) => Value::num(&v),
                        None => Value::Null,
                    },
                ),
                ("fallback".to_string(), json::ratio(fallback)),
                ("source".to_string(), Value::Str(source.to_string())),
            ]),
        ));
        if rate.is_some() && !from.is_empty() {
            self.rates.push((from, to, rate));
        }
    }
}

impl Target for Twr {
    fn name(&self) -> &'static str {
        "twr"
    }

    fn on_file_begin(&mut self) {
        self.file = File::default();
        self.stamp.begin_file();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        match key {
            "Period" => self.file.period = value.to_string(),
            "Period From" => self.file.from = Some(value.trim().to_string()),
            "Period To" => self.file.to = Some(value.trim().to_string()),
            _ => {}
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Net Asset Value" => {
                if row.cell("Asset Class") != Some("Total") {
                    return;
                }
                if let Some(raw) = row.cell("Prior Total") {
                    self.file.prior_total = Dec::parse(raw).ok();
                }
                if let Some(raw) = row.cell("Current Total") {
                    self.file.current_total = Dec::parse(raw).ok();
                }
                if let Some(raw) = row.cell(TWR_FIELD) {
                    self.file.stated = Dec::parse(raw).ok();
                }
            }
            NAV_SECTION => {
                let Some(field) = row.cell("Field") else {
                    return;
                };
                let Some(raw) = row.cell("Value") else {
                    return;
                };
                let Ok(v) = Dec::parse(raw) else {
                    return;
                };
                match field {
                    "Starting Value" => self.file.starting = Some(v),
                    "Ending Value" => self.file.ending = Some(v),
                    // The Flex projection prints this slot as
                    // `Deposits/Withdrawals`; the CSV twin spells it
                    // with `&`. Both readings are the same fact.
                    "Deposits & Withdrawals" | "Deposits/Withdrawals" => self.file.flows = v,
                    // The Flex projection's stated-rate field prints at
                    // percent scale (real-pull probed); ÷100 at Dec level.
                    TWR_FIELD => {
                        self.file.stated = Some(div100(v));
                        self.file.stated_rescaled = true;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn on_file_end(&mut self) {
        self.finish_file();
    }

    fn report(&self) -> Value {
        // chain in period order; overlapping statement periods are
        // chained anyway and reported.
        let mut rates = self.rates.clone();
        rates.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
        let mut overlaps = 0usize;
        let mut factor = 1.0f64;
        let mut broken = false;
        for (i, r) in rates.iter().enumerate() {
            if i > 0 && r.0 <= rates[i - 1].1 {
                overlaps += 1;
            }
            let f = 1.0 + r.2.unwrap_or(0.0);
            if f <= 0.0 {
                broken = true;
            }
            factor *= f;
        }
        let chain = if rates.is_empty() {
            Value::Null
        } else {
            let from = rates.iter().map(|r| r.0.as_str()).min().unwrap_or_default();
            let to = rates.iter().map(|r| r.1.as_str()).max().unwrap_or_default();
            let days = match (dates::iso_to_days(from), dates::iso_to_days(to)) {
                (Some(a), Some(b)) => (b - a).max(0) as f64,
                _ => 0.0,
            };
            let years = days / 365.25;
            let annualized = if !broken && factor > 0.0 && years > 0.0 {
                Some(factor.powf(1.0 / years) - 1.0)
            } else {
                None
            };
            Value::Obj(vec![
                ("periods".to_string(), Value::Num(rates.len().to_string())),
                ("from".to_string(), Value::Str(from.to_string())),
                ("to".to_string(), Value::Str(to.to_string())),
                ("years".to_string(), Value::Num(json::ratio_text(years))),
                (
                    "cumulative_return".to_string(),
                    if broken {
                        Value::Null
                    } else {
                        json::ratio(Some(factor - 1.0))
                    },
                ),
                ("return_annualized".to_string(), json::ratio(annualized)),
            ])
        };
        let mut notes = vec![Value::Str(
            "periods chain multiplicatively; the TWR column is never averaged".to_string(),
        )];
        if self.no_t2 > 0 {
            notes.push(Value::Str(format!(
                "files whose table 2 is absent, rate taken from the NAV chain: {}",
                self.no_t2
            )));
        }
        if self.no_total > 0 {
            notes.push(Value::Str(format!(
                "files whose NAV table 1 Total row is missing a parsed total: {}",
                self.no_total
            )));
        }
        if self.rescaled > 0 {
            notes.push(Value::Str(format!(
                "stated rates printed as percent and rescaled to fractions: {}",
                self.rescaled
            )));
        }
        if overlaps > 0 {
            notes.push(Value::Str(format!(
                "overlapping statement periods chained anyway: {overlaps}"
            )));
        }
        if self.bad_period > 0 {
            notes.push(Value::Str(format!(
                "files with an unparsable statement Period: {}",
                self.bad_period
            )));
        }
        Value::Obj(vec![
            (
                "records".to_string(),
                Value::Arr(self.stamp.records(&self.records)),
            ),
            ("chain".to_string(), chain),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}
