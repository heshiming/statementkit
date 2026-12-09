//! `risk-measures`: the `Risk Measures Benchmark Comparison` section.
//!
//! The section prints two tables under one title: the measure table
//! (measure, benchmark pairs, Account pair) and the relative table
//! (measure, benchmark pairs only; those measures are only defined
//! against a benchmark and carry `basis: "benchmark_relative"`).
//! Row labels map to the frozen D10 keys; scale conversions are exact
//! decimal moves verified by recompute against the export's own
//! monthly returns: Ending VAMI prints on base 1000 and re-emerges on
//! the library's base 100 (growth-series' scale); Max Drawdown prints
//! as percent and enters the shipped ratio key. Printed forms that
//! are not plain numbers keep their shape honestly: `N (P)` becomes
//! an `n_*` count plus the stated percent; `YYYYMMDD - YYYYMMDD`
//! becomes a normalized `value_range` string. Sharpe and Sortino
//! could not be reproduced from the export's own series at any
//! annualization (their printed sign contradicts the file's own
//! positive mean), so they echo verbatim under slug keys with a note
//! instead of claiming the frozen `*_annualized` keys
//! (stop-and-report). Unknown labels echo under a slug, never dropped.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTION: &str = "Risk Measures Benchmark Comparison";

/// What the printed value is, and the key(s) it lands under.
enum Act {
    /// plain number under one key, printed scale kept
    Num(&'static str),
    /// number times an exact factor into a shipped-scale key
    Ratio(&'static str, &'static str),
    /// "YYYYMMDD - YYYYMMDD" window -> normalized range string key
    Range(&'static str),
    /// "N (P)" -> count key + percent key
    Composite(&'static str, &'static str),
}

/// Frozen label map (classes fixed by the recompute drill).
const MAP: &[(&str, Act)] = &[
    ("Ending VAMI", Act::Ratio("vami_end", "0.1")),
    ("Max Drawdown", Act::Ratio("max_drawdown", "0.01")),
    ("Peak-To-Valley", Act::Range("peak_to_valley_range")),
    ("Recovery", Act::Range("recovery_range")),
    ("Sharpe Ratio", Act::Num("sharpe_ratio")),
    ("Sortino Ratio", Act::Num("sortino_ratio")),
    ("Calmar Ratio", Act::Num("calmar")),
    ("Standard Deviation", Act::Num("stdev_pct")),
    ("Downside Deviation", Act::Num("downside_deviation")),
    ("Turnover", Act::Num("turnover_pct")),
    ("Mean Return", Act::Num("mean_return_pct")),
    (
        "Positive Periods",
        Act::Composite("n_positive_periods", "positive_periods_pct"),
    ),
    (
        "Negative Periods",
        Act::Composite("n_negative_periods", "negative_periods_pct"),
    ),
    ("Correlation", Act::Num("correlation")),
    ("Beta", Act::Num("beta")),
    ("Alpha", Act::Num("alpha")),
    ("Tracking Error", Act::Num("tracking_error")),
    ("Information Ratio", Act::Num("information_ratio")),
];

fn act_for(label: &str) -> Option<&'static Act> {
    MAP.iter().find(|(l, _)| *l == label).map(|(_, a)| a)
}

/// The key the record's `measure` carries for this act.
fn measure_key(act: &Act) -> &'static str {
    match act {
        Act::Num(k) | Act::Ratio(k, _) | Act::Range(k) => k,
        Act::Composite(_, pk) => pk,
    }
}

fn slug(label: &str) -> String {
    label
        .trim()
        .trim_end_matches(':')
        .trim()
        .chars()
        .map(|c| match c {
            ' ' | '-' => '_',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// "YYYYMMDD - YYYYMMDD" -> "YYYY-MM-DD - YYYY-MM-DD"; else None.
fn norm_range(text: &str) -> Option<String> {
    let (a, b) = text.split_once(" - ")?;
    let a = dates::date_to_days(a.trim()).map(dates::days_to_iso)?;
    let b = dates::date_to_days(b.trim()).map(dates::days_to_iso)?;
    Some(format!("{a} - {b}"))
}

/// "N (P)" -> (N, P); else None.
fn split_count(text: &str) -> Option<(Dec, Dec)> {
    let (n, rest) = text.split_once('(')?;
    let p = rest.strip_suffix(')')?;
    Some((Dec::parse(n.trim()).ok()?, Dec::parse(p.trim()).ok()?))
}

/// Render one printed value under the act's key(s).
fn render(text: &str, act: &Act, out: &mut Vec<(String, Value)>, bad: &mut bool) {
    let text = text.trim();
    match act {
        Act::Num(key) => {
            let v = Dec::parse(text).ok();
            *bad |= v.is_none() && !text.is_empty();
            out.push(pair(key, opt_num(v)));
        }
        Act::Ratio(key, factor) => match (Dec::parse(text).ok(), Dec::parse(factor).ok()) {
            (Some(v), Some(f)) => out.push(pair(key, opt_num(Some(v * f)))),
            (v, _) => {
                *bad |= v.is_none() && !text.is_empty();
                out.push(pair(key, Value::Null));
            }
        },
        Act::Range(key) => {
            if text.is_empty() {
                out.push(pair(key, Value::Null));
            } else {
                match norm_range(text) {
                    Some(s) => out.push(pair(key, Value::Str(s))),
                    None => {
                        *bad = true;
                        out.push(pair(key, Value::Null));
                    }
                }
            }
        }
        Act::Composite(nk, pk) => match split_count(text) {
            Some((n, p)) => {
                out.push(pair(nk, opt_num(Some(n))));
                out.push(pair(pk, opt_num(Some(p))));
            }
            None => {
                *bad |= !text.is_empty();
                out.push(pair(nk, Value::Null));
            }
        },
    }
}

/// Plain numeric echo under a runtime key (unknown labels).
fn render_plain(text: &str, key: &str, out: &mut Vec<(String, Value)>, bad: &mut bool) {
    let text = text.trim();
    let v = Dec::parse(text).ok();
    *bad |= v.is_none() && !text.is_empty();
    out.push(pair(key, opt_num(v)));
}

#[derive(Default)]
pub struct RiskMeasures {
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    unknown: Vec<String>,
    bad_values: usize,
}

impl RiskMeasures {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for RiskMeasures {
    fn name(&self) -> &'static str {
        "risk-measures"
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title != SECTION {
            return;
        }
        let raw = row.cells.first().map(String::as_str).unwrap_or("");
        let label = raw.trim().trim_end_matches(':').trim();
        if label.is_empty() {
            return;
        }
        let mut bad = false;
        let act = act_for(label);
        let key: String = match act {
            Some(a) => measure_key(a).to_string(),
            None => {
                let s = slug(label);
                if !self.unknown.contains(&s) {
                    self.unknown.push(s.clone());
                }
                s
            }
        };
        let mut fields: Vec<(String, Value)> = vec![pair("measure", Value::Str(key.clone()))];
        // pairs: alternating (name cell, value cell); the name cell of
        // the account pair is the literal "Account" label, the name
        // cells of benchmark pairs carry the benchmark's own name.
        let mut account: Vec<(String, Value)> = Vec::new();
        let mut bms: Vec<Value> = Vec::new();
        let mut i = 1;
        while i + 1 < row.cells.len() {
            let slot = row.fields.get(i).map(String::as_str).unwrap_or("");
            let name = row.cells[i].trim();
            if slot == "Account" || name == "Account" {
                let sink = &mut account;
                match act {
                    Some(a) => render(&row.cells[i + 1], a, sink, &mut bad),
                    None => render_plain(&row.cells[i + 1], &key, sink, &mut bad),
                }
            } else if !name.is_empty() {
                let mut entry: Vec<(String, Value)> =
                    vec![pair("name", Value::Str(name.to_string()))];
                match act {
                    Some(a) => render(&row.cells[i + 1], a, &mut entry, &mut bad),
                    None => render_plain(&row.cells[i + 1], "value", &mut entry, &mut bad),
                }
                bms.push(Value::Obj(entry));
            }
            i += 2;
        }
        fields.append(&mut account);
        fields.push(pair("benchmarks", Value::Arr(bms)));
        if !row.fields.iter().any(|f| f == "Account") {
            fields.insert(1, pair("basis", Value::Str("benchmark_relative".into())));
        }
        self.bad_values += usize::from(bad);
        self.records.push(Value::Obj(fields));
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
        let mut notes: Vec<String> = vec![
            "Ending VAMI re-emerges on base 100 (export prints base 1000); \
             Max Drawdown enters the ratio key (export prints percent)"
                .into(),
            "sharpe_ratio and sortino_ratio are echoed verbatim: they are \
             not reproducible from the export's own return series at any \
             annualization, so no annualization is claimed"
                .into(),
        ];
        if !self.unknown.is_empty() {
            notes.push(format!(
                "unmapped risk labels echoed under slugs: {}",
                self.unknown.join(", ")
            ));
        }
        if self.bad_values > 0 {
            notes.push(format!(
                "rows with unparseable value cells: {}",
                self.bad_values
            ));
        }
        Value::Obj(vec![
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
