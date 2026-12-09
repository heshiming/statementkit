//! `perf-summary`: the file-wide rollup of the Key Statistics section.
//!
//! The Key Statistics dollar block is the period Change-in-NAV
//! summary: components render under the generic component keys
//! `nav-series` ships, so one reader consumes both families (D11).
//! Return columns print at the statement's own scale and echo as
//! `_pct`; their date columns (`YYYYMM`, `YYYYMM - YYYYMM`) normalize
//! to `YYYY-MM` / `YYYY-MM - YYYY-MM`; daily exports additionally
//! print `5Day`/`10Day` columns whose ranges normalize to
//! `YYYY-MM-DD - YYYY-MM-DD`. The file-wide measure word
//! (`Introduction.PerformanceMeasure`, a TWR-class word) echoes once
//! per fragment. Non-numeric money cells render `null` and are
//! counted in a note — they never enter arithmetic.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

/// Key Statistics column -> generic Change-in-NAV component key.
const COMPONENTS: [(&str, &str); 7] = [
    ("MTM", "Mark-to-Market"),
    ("Deposits & Withdrawals", "Deposits & Withdrawals"),
    ("Dividends", "Dividends"),
    ("Interest", "Interest"),
    ("Fees & Commissions", "Commissions"),
    ("Other", "Other"),
    ("ChangeInNAV", "Change in NAV"),
];

/// Percent-scale return column -> `_pct` key.
const RETURNS: [(&str, &str); 5] = [
    ("CumulativeReturn", "return_cumulative_pct"),
    ("1MonthReturn", "return_1m_pct"),
    ("3MonthReturn", "return_3m_pct"),
    ("BestReturn", "best_return_pct"),
    ("WorstReturn", "worst_return_pct"),
];

/// Return date column -> normalized period key.
const RETURN_PERIODS: [(&str, &str); 4] = [
    ("1MonthReturnDateRange", "return_1m_period"),
    ("3MonthReturnDateRange", "return_3m_period"),
    ("BestReturnDate", "best_return_period"),
    ("WorstReturnDate", "worst_return_period"),
];

/// Columns only daily exports print; the keys render only when the
/// section header carries the column, so monthly records stay put.
const DAILY_RETURNS: [(&str, &str); 2] = [
    ("5DayReturn", "return_5day_pct"),
    ("10DayReturn", "return_10day_pct"),
];

const DAILY_RETURN_PERIODS: [(&str, &str); 2] = [
    ("5DayReturnDateRange", "return_5day_period"),
    ("10DayReturnDateRange", "return_10day_period"),
];

pub(crate) fn pair(k: &str, v: Value) -> (String, Value) {
    (k.to_string(), v)
}

pub(crate) fn opt_str(v: Option<String>) -> Value {
    match v {
        Some(v) => Value::Str(v),
        None => Value::Null,
    }
}

pub(crate) fn opt_num(v: Option<Dec>) -> Value {
    match v {
        Some(d) => Value::num(&d),
        None => Value::Null,
    }
}

#[derive(Default)]
pub struct PerfSummary {
    measure: Option<String>,
    period: Option<(Option<String>, Option<String>)>,
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    invalid_cells: usize,
    identities_failed: usize,
}

impl PerfSummary {
    pub fn new() -> Self {
        Self::default()
    }

    /// `YYYYMM` -> `YYYY-MM`; `YYYYMM - YYYYMM` -> `YYYY-MM - YYYY-MM`.
    fn month_range(t: &str) -> Option<String> {
        match t.split_once(['-', '–']) {
            Some((a, b)) if !a.trim().is_empty() && !b.trim().is_empty() => Some(format!(
                "{} - {}",
                dates::month_key(a.trim())?,
                dates::month_key(b.trim())?
            )),
            _ => dates::month_key(t),
        }
    }

    /// `M/D/YY` -> `YYYY-MM-DD`; `M/D/YY - M/D/YY` normalizes both
    /// ends: the daily KS date-range grammar.
    fn day_range(t: &str) -> Option<String> {
        let day =
            |s: &str| dates::slash_to_iso(s.trim()).or_else(|| dates::compact_to_iso(s.trim()));
        match t.split_once(['-', '–']) {
            Some((a, b)) => Some(format!("{} - {}", day(a)?, day(b)?)),
            None => day(t.trim()),
        }
    }

    /// Money cell: parsed, or `None` with the poison counted.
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

impl Target for PerfSummary {
    fn name(&self) -> &'static str {
        "perf-summary"
    }

    fn on_section_meta(&mut self, section: &str, key: &str, value: &str) {
        if section == "Key Statistics" && key == "Analysis Period" {
            if let Some((from, to, _)) = dates::stated_period(value) {
                self.period = Some((from, to));
            }
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Introduction" => {
                if self.measure.is_none() {
                    self.measure = row
                        .cell("PerformanceMeasure")
                        .filter(|m| !m.is_empty())
                        .map(|m| m.to_lowercase());
                }
            }
            "Key Statistics" => {
                let mut bad = 0usize;
                let opening = Self::money(row, "BeginningNAV", &mut bad);
                let closing = Self::money(row, "EndingNAV", &mut bad);
                let mut comps: Vec<(&str, Option<Dec>)> = Vec::with_capacity(7);
                for (col, key) in COMPONENTS {
                    comps.push((key, Self::money(row, col, &mut bad)));
                }
                let mut rets: Vec<(&str, Option<Dec>)> = Vec::with_capacity(5);
                for (col, key) in RETURNS {
                    rets.push((key, Self::money(row, col, &mut bad)));
                }
                let has = |col: &str| row.fields.iter().any(|f| f == col);
                let drets: Vec<(&str, Option<Dec>)> = DAILY_RETURNS
                    .iter()
                    .filter(|(col, _)| has(col))
                    .map(|(col, key)| (*key, Self::money(row, col, &mut bad)))
                    .collect();
                self.invalid_cells += bad;

                // Change in NAV is the stated total; the rest must
                // add up to it. An unparsable side proves nothing.
                let total = comps
                    .iter()
                    .find(|(k, _)| *k == "Change in NAV")
                    .and_then(|(_, v)| *v);
                let sum: Option<Dec> = comps
                    .iter()
                    .filter(|(k, _)| *k != "Change in NAV")
                    .try_fold(Dec::ZERO, |acc, (_, v)| v.as_ref().map(|d| acc + *d));
                let identity = match (total, sum) {
                    (Some(t), Some(s)) => {
                        let ok = s == t;
                        if !ok {
                            self.identities_failed += 1;
                        }
                        Some(ok)
                    }
                    _ => None,
                };

                let (from, to) = self.period.clone().unwrap_or((None, None));
                let mut rec: Vec<(String, Value)> = vec![
                    pair("period_from", opt_str(from)),
                    pair("period_to", opt_str(to)),
                    pair("opening_nav", opt_num(opening)),
                    pair("closing_nav", opt_num(closing)),
                ];
                for (key, v) in rets {
                    rec.push(pair(key, opt_num(v)));
                }
                for (key, v) in drets {
                    rec.push(pair(key, opt_num(v)));
                }
                for (date_col, key) in RETURN_PERIODS {
                    let v = row
                        .cell(date_col)
                        .filter(|s| !s.is_empty())
                        .and_then(Self::month_range)
                        .map(Value::Str)
                        .unwrap_or(Value::Null);
                    rec.push(pair(key, v));
                }
                for (date_col, key) in DAILY_RETURN_PERIODS {
                    if !has(date_col) {
                        continue;
                    }
                    let v = row
                        .cell(date_col)
                        .filter(|s| !s.is_empty())
                        .and_then(Self::day_range)
                        .map(Value::Str)
                        .unwrap_or(Value::Null);
                    rec.push(pair(key, v));
                }
                rec.push(pair(
                    "components",
                    Value::Obj(comps.iter().map(|(k, v)| pair(k, opt_num(*v))).collect()),
                ));
                if let Some(ok) = identity {
                    rec.push(pair("identity_exact", Value::Bool(ok)));
                }
                self.records.push(Value::Obj(rec));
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
        let cur = self.stamp.current();
        while self.accts.len() < self.records.len() {
            self.accts.push(cur.clone());
        }
    }

    fn report(&self) -> Value {
        let (from, to) = self.period.clone().unwrap_or((None, None));
        let mut notes = vec![
            "returns echo the statement's own scale (percent); date columns normalized to YYYY-MM"
                .to_string(),
        ];
        if self.invalid_cells > 0 {
            notes.push(format!(
                "non-numeric money cells rendered null: {}",
                self.invalid_cells
            ));
        }
        if self.identities_failed > 0 {
            notes.push(format!(
                "components do not sum to Change in NAV: {} records",
                self.identities_failed
            ));
        }
        Value::Obj(vec![
            pair("measure", opt_str(self.measure.clone())),
            pair(
                "frequency",
                Value::Str(dates::frequency_or_unknown(from.as_deref(), to.as_deref()).to_string()),
            ),
            pair(
                "records",
                Value::Arr(self.stamp.render(&self.records, &self.accts)),
            ),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
