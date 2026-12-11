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
//! Portfolio-analysis files carry no table 1/2: their monthly
//! `Time Period Benchmark Comparison` rows state the same fact at
//! percent scale (the account column: `Consolidated`, else the
//! `Introduction` account), and daily rows chain within the month.
//! Records then echo the `Allocation by …` NAV column as anchors,
//! seeded from the `Key Statistics` `BeginningNAV` for the file's
//! first month; sources are `stated_series` and `stated_chain`.
//! When the session spans accounts each record carries `account` (the
//! unit's primary account) as its first key.

use std::collections::{BTreeMap, BTreeSet};

use super::pa_nav::{AllocNav, ks_beginning_nav};
use super::return_series::portfolio_ret;
use crate::dates;
use crate::dec::Dec;
use crate::json::{self, Value};
use crate::target::{AcctStamp, RowRef, Target};

const NAV_SECTION: &str = "Change in Combined NAV";
const TWR_FIELD: &str = "Time Weighted Rate of Return";
const PA_KS: &str = "Key Statistics";
const PA_BENCH: &str = "Time Period Benchmark Comparison";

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
    // portfolio-analysis capture (accounts resolve at file end)
    pa_scope: Option<String>,
    pa_anchor: Option<Dec>,
    pa_stated: BTreeMap<String, Dec>, // month -> printed percent
    pa_chain: BTreeMap<String, Dec>,  // month -> chained (1+r) factor
}

/// One consolidated portfolio-analysis month.
#[derive(Default)]
struct PaMonth {
    stated: Option<Dec>, // decimal fraction; wins over factor
    factor: Option<Dec>, // chained (1+r) product
}

pub struct Twr {
    file: File,
    stamp: AcctStamp,
    records: Vec<(Option<String>, Value)>,
    rates: Vec<(String, String, Option<f64>)>, // from, to, rate
    alloc: AllocNav,
    pa_months: BTreeMap<(Option<String>, String), PaMonth>,
    pa_anchors: BTreeMap<(Option<String>, String), Dec>,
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
            alloc: AllocNav::default(),
            pa_months: BTreeMap::new(),
            pa_anchors: BTreeMap::new(),
            no_t2: 0,
            no_total: 0,
            rescaled: 0,
            bad_period: 0,
        }
    }

    /// Fold one file's portfolio-analysis capture into account-keyed
    /// month state. The first file stating a month's rate wins.
    fn fold_pa(&mut self, f: &File, acct: Option<String>) {
        let navs = self.alloc.fold(acct.clone(), f.pa_anchor);
        let mut months: BTreeSet<String> = BTreeSet::new();
        months.extend(f.pa_stated.keys().cloned());
        months.extend(f.pa_chain.keys().cloned());
        months.extend(navs.iter().map(|((from, _), _)| from[..7].to_string()));
        for m in &months {
            let e = self.pa_months.entry((acct.clone(), m.clone())).or_default();
            if let Some(s) = f.pa_stated.get(m) {
                if e.stated.is_none() {
                    e.stated = Some(div100(*s));
                }
            }
            if let Some(c) = f.pa_chain.get(m) {
                e.factor = Some(match e.factor {
                    Some(p) => p * *c,
                    None => *c,
                });
            }
        }
        if let Some(a) = f.pa_anchor {
            if let Some(first) = months.iter().min() {
                self.pa_anchors
                    .entry((acct.clone(), first.clone()))
                    .or_insert(a);
            }
        }
    }

    fn finish_file(&mut self) {
        let f = std::mem::take(&mut self.file);
        let acct = self.stamp.current();
        self.fold_pa(&f, acct.clone());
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
        // Only rows LABELED Introduction carry scope: headerless
        // Profile rows ride the open section with shifted cells.
        if row.title == "Introduction" && row.label == "Introduction" {
            if let Some(a) = row.cell("Account").map(str::trim).filter(|a| !a.is_empty()) {
                self.file.pa_scope = Some(a.to_string());
            }
            return;
        }
        if row.title == PA_KS {
            if self.file.pa_anchor.is_none() {
                self.file.pa_anchor = ks_beginning_nav(row);
            }
            return;
        }
        if self.alloc.row(row) {
            return;
        }
        if row.title == PA_BENCH {
            let Some((from, _to, grain)) =
                dates::series_date(row.cell("Date").unwrap_or("").trim())
            else {
                return;
            };
            let Some(r) = portfolio_ret(row, self.file.pa_scope.as_deref()) else {
                return;
            };
            let month = from[..7].to_string();
            if grain == "monthly" {
                self.file.pa_stated.entry(month).or_insert(r);
            } else {
                let step = Dec::ONE + div100(r);
                let e = self.file.pa_chain.entry(month).or_insert(Dec::ONE);
                *e = *e * step;
            }
            return;
        }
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
        // Portfolio-analysis months, consolidated and ordered.
        let mut pa_records: Vec<(Option<String>, Value)> = Vec::new();
        let mut pa_rates: Vec<(String, String, Option<f64>)> = Vec::new();
        let mut pa_rescaled = 0usize;
        for ((acct, month), pm) in &self.pa_months {
            let Some((from, to)) = dates::month_bounds(&month.replace('-', "")) else {
                continue;
            };
            let (stated, fallback, source, rate) = match (pm.stated, pm.factor) {
                (Some(s), _) => {
                    pa_rescaled += 1;
                    (
                        Value::num(&s),
                        Value::Null,
                        "stated_series",
                        Some(s.to_f64()),
                    )
                }
                (None, Some(c)) => {
                    pa_rescaled += 1;
                    let d = c - Dec::ONE;
                    (
                        Value::Null,
                        Value::num(&d),
                        "stated_chain",
                        Some(d.to_f64()),
                    )
                }
                (None, None) => (Value::Null, Value::Null, "none", None),
            };
            // Anchor echo (printed cells, never arithmetic): the last
            // NAV before the month and the last NAV printed within it.
            let mut opening: Option<Dec> = None;
            let mut closing: Option<Dec> = None;
            if let Some(points) = self.alloc.by_acct.get(acct) {
                for (p, (nav, _)) in points {
                    if p.1 < from {
                        opening = Some(*nav);
                    }
                    if p.0 >= from && p.1 <= to {
                        closing = Some(*nav);
                    }
                }
            }
            if opening.is_none() {
                opening = self.pa_anchors.get(&(acct.clone(), month.clone())).copied();
            }
            pa_records.push((
                acct.clone(),
                Value::Obj(vec![
                    ("period".to_string(), Value::Str(month.clone())),
                    ("period_from".to_string(), Value::Str(from.clone())),
                    ("period_to".to_string(), Value::Str(to.clone())),
                    (
                        "frequency".to_string(),
                        Value::Str(dates::frequency(&from, &to).to_string()),
                    ),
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
                    ("twr_stated".to_string(), stated),
                    ("fallback".to_string(), fallback),
                    ("source".to_string(), Value::Str(source.to_string())),
                ]),
            ));
            if let Some(r) = rate {
                pa_rates.push((from, to, Some(r)));
            }
        }
        // chain in period order; overlapping statement periods are
        // chained anyway and reported.
        let mut rates = self.rates.clone();
        rates.extend(pa_rates);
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
        let rescaled = self.rescaled + pa_rescaled;
        if rescaled > 0 {
            notes.push(Value::Str(format!(
                "stated rates printed as percent and rescaled to fractions: {rescaled}"
            )));
        }
        if self.alloc.bad > 0 {
            notes.push(Value::Str(format!(
                "portfolio NAV cells that failed to parse: {}",
                self.alloc.bad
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
        let mut all_records = self.records.clone();
        all_records.extend(pa_records);
        Value::Obj(vec![
            (
                "records".to_string(),
                Value::Arr(self.stamp.records(&all_records)),
            ),
            ("chain".to_string(), chain),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}
