//! `weights`: position weights per NAV report date.
//!
//! One snapshot per `Report Date` printed on `Net Asset Value` rows: a
//! Flex daily pull carries one NAV class stack per report date and each
//! date becomes its own record, ascending. Rows with no report date —
//! the whole CSV family — keep one snapshot at the unit meta Period
//! end. There is still no intraday position history: the `Open
//! Positions` stack is one per file, as-of the latest date, and rides
//! that record; history records carry empty `symbols`/`option_units`,
//! `plain_rows` 0, a zero `futures_overlay` and a null `closure`
//! (unevaluable without positions — never a fake pass). The class
//! stack reads `Net Asset Value` table 1 directly (indented sub-rows
//! are components, not classes). Symbol stack converts each `Value` at
//! the same file's `Base Currency Exchange Rate` (Flex rows fall back
//! to their own `FX Rate`) and divides by the record's NAV — signed
//! percent of NAV.
//!
//! Futures stay out of the slices: table 1 carries no futures class
//! (futures enter NAV as settled cash), so futures notional is reported
//! as an overlay sum instead of a slice, or the stack closure breaks.
//! Option legs group into (root, expiry) units; a unit reports net and
//! gross premium weight — Value is premium notional, not capped risk.
//! The stack sees overnight exposures only: intraday round trips appear
//! in no snapshot.
//!
//! Closure check where positions exist (the latest report date):
//! `Cash + accrual classes + non-futures Value(USD) == NAV Total`. A
//! failing record is reported as a parse-miss suspect with its gap.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

/// One NAV class stack: the class rows sharing one `Report Date` (or
/// the undated spill), kept in emission order.
#[derive(Clone, Default)]
struct Bucket {
    classes: Vec<(String, Dec)>,
    total: Option<Dec>,
}

impl Bucket {
    fn is_empty(&self) -> bool {
        self.classes.is_empty() && self.total.is_none()
    }

    fn merge(&mut self, other: &Bucket) {
        self.classes.extend(other.classes.iter().cloned());
        if other.total.is_some() {
            self.total = other.total;
        }
    }
}

struct Snap {
    date: Option<String>,
    acct: Option<String>,
    base: String,
    // NAV buckets keyed by the mapper's ISO `Report Date`; empty for
    // CSV rows, which print no report date.
    nav: BTreeMap<String, Bucket>,
    undated: Bucket,
    rows: Vec<(String, String, Dec, String, Option<Dec>)>, // symbol, category, value, currency, row rate
    rates: BTreeMap<String, Dec>,
}

pub struct Weights {
    snaps: Vec<(usize, Snap)>,
    seq: usize,
    cur: Snap,
    stamp: AcctStamp,
}

impl Weights {
    pub fn new() -> Self {
        Weights {
            snaps: Vec::new(),
            seq: 0,
            cur: blank_snap(),
            stamp: AcctStamp::default(),
        }
    }
}

fn blank_snap() -> Snap {
    Snap {
        date: None,
        acct: None,
        base: String::new(),
        nav: BTreeMap::new(),
        undated: Bucket::default(),
        rows: Vec::new(),
        rates: BTreeMap::new(),
    }
}

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

fn opt_num(d: Option<Dec>) -> Value {
    match d {
        Some(v) => Value::num(&v),
        None => Value::Null,
    }
}

fn weight(part: Dec, total: Option<Dec>) -> Value {
    json::ratio(match total {
        Some(t) if t != Dec::ZERO => Some(part.to_f64() / t.to_f64()),
        _ => None,
    })
}

fn option_unit(symbol: &str) -> Option<String> {
    let p: Vec<&str> = symbol.split_whitespace().collect();
    if p.len() == 4 && (p[3] == "C" || p[3] == "P") && p[1].len() == 7 {
        Some(format!("{} {}", p[0], p[1]))
    } else {
        None
    }
}

/// Class stack of one bucket: rendered entries plus the Cash and
/// accrual reads the closure check needs.
fn class_stack(b: &Bucket, total: Option<Dec>) -> (Vec<Value>, Dec, Dec) {
    let mut out = Vec::new();
    let mut cash = Dec::ZERO;
    let mut accruals = Dec::ZERO;
    for (name, current) in &b.classes {
        if name == "Cash" {
            cash = *current;
        } else if name.contains("Accrual") {
            accruals = accruals + *current;
        }
        out.push(Value::Obj(vec![
            ("class".to_string(), Value::Str(name.clone())),
            ("current".to_string(), Value::num(current)),
            ("weight".to_string(), weight(*current, total)),
        ]));
    }
    (out, cash, accruals)
}

struct Stack {
    symbols: Vec<Value>,
    plain: usize,
    units: Vec<Value>,
    overlay: Dec,
    nonfut: Dec,
    unrateable: BTreeMap<String, usize>,
}

/// Position stack of the file: converts, splits the futures overlay and
/// groups option units. Built from the single per-unit rows buffer —
/// it is as-of the file's positions, whatever NAV bucket rides it.
fn symbol_stack(s: &Snap, total: Option<Dec>) -> Stack {
    let mut unrateable: BTreeMap<String, usize> = BTreeMap::new();
    let mut overlay = Dec::ZERO;
    let mut nonfut = Dec::ZERO;
    let mut symbols: BTreeMap<(String, String), Dec> = BTreeMap::new();
    let mut units: BTreeMap<String, (Dec, Dec)> = BTreeMap::new();
    let mut plain = 0usize;
    for (symbol, category, value, ccy, fx) in &s.rows {
        let usd = if *ccy == s.base {
            Some(*value)
        } else {
            s.rates.get(ccy).or(fx.as_ref()).map(|r| *value * *r)
        };
        let Some(usd) = usd else {
            *unrateable.entry(ccy.clone()).or_insert(0) += 1;
            continue;
        };
        if category == "Futures" {
            overlay = overlay + usd;
            continue;
        }
        nonfut = nonfut + usd;
        match option_unit(symbol) {
            Some(unit) => {
                let e = units.entry(unit).or_insert((Dec::ZERO, Dec::ZERO));
                e.0 = e.0 + usd;
                e.1 = e.1 + if usd < Dec::ZERO { -usd } else { usd };
            }
            None => {
                plain += 1;
                let e = symbols
                    .entry((symbol.clone(), category.clone()))
                    .or_insert(Dec::ZERO);
                *e = *e + usd;
            }
        }
    }
    let mut sym_list: Vec<Value> = Vec::new();
    for ((symbol, category), usd) in &symbols {
        sym_list.push(Value::Obj(vec![
            ("symbol".to_string(), Value::Str(symbol.clone())),
            ("category".to_string(), Value::Str(category.clone())),
            ("value_usd".to_string(), Value::num(usd)),
            ("weight".to_string(), weight(*usd, total)),
        ]));
    }
    let mut unit_list: Vec<Value> = Vec::new();
    for (unit, (net, gross)) in &units {
        unit_list.push(Value::Obj(vec![
            ("unit".to_string(), Value::Str(unit.clone())),
            ("net_usd".to_string(), Value::num(net)),
            ("gross_usd".to_string(), Value::num(gross)),
            ("net_weight".to_string(), weight(*net, total)),
            ("gross_weight".to_string(), weight(*gross, total)),
        ]));
    }
    Stack {
        symbols: sym_list,
        plain,
        units: unit_list,
        overlay,
        nonfut,
        unrateable,
    }
}

/// Append one snapshot record. `with_stack` attaches the file's
/// position stack and the closure check (the max bucket, or the single
/// CSV snapshot); the other records keep the same keys history-shaped.
fn push_record(
    out: &mut Vec<(Option<String>, Value)>,
    s: &Snap,
    date: String,
    b: &Bucket,
    with_stack: bool,
    closure_fail: &mut usize,
) {
    let (classes, cash, accruals) = class_stack(b, b.total);
    let mut notes: Vec<Value> = Vec::new();
    let mut closure = Value::Null;
    let mut stack: Option<Stack> = None;
    if with_stack {
        let st = symbol_stack(s, b.total);
        for (ccy, n) in &st.unrateable {
            notes.push(Value::Str(format!(
                "{n} rows in {ccy} excluded: no rate in this file"
            )));
        }
        if let Some(total) = b.total {
            let gap = total - (cash + accruals + st.nonfut);
            if gap != Dec::ZERO {
                *closure_fail += 1;
                notes.push(Value::Str(format!(
                    "closure gap {gap}: Cash+accruals+non-futures != NAV (suspect parse miss)"
                )));
            }
            closure = Value::Obj(vec![
                ("pass".to_string(), Value::Bool(gap == Dec::ZERO)),
                ("gap".to_string(), Value::num(&gap)),
            ]);
        }
        stack = Some(st);
    }
    let (symbols, plain, option_units, overlay) = match stack {
        Some(st) => (st.symbols, st.plain, st.units, st.overlay),
        None => (Vec::new(), 0, Vec::new(), Dec::ZERO),
    };
    out.push((
        s.acct.clone(),
        Value::Obj(vec![
            ("date".to_string(), Value::Str(date)),
            ("nav".to_string(), opt_num(b.total)),
            ("classes".to_string(), Value::Arr(classes)),
            ("symbols".to_string(), Value::Arr(symbols)),
            ("plain_rows".to_string(), Value::Num(plain.to_string())),
            ("option_units".to_string(), Value::Arr(option_units)),
            (
                "futures_overlay".to_string(),
                Value::Obj(vec![
                    ("value_usd".to_string(), Value::num(&overlay)),
                    ("weight".to_string(), weight(overlay, b.total)),
                ]),
            ),
            ("closure".to_string(), closure),
            ("notes".to_string(), Value::Arr(notes)),
        ]),
    ));
}

impl Target for Weights {
    fn name(&self) -> &'static str {
        "weights"
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        if key == "Currency" {
            self.cur.base = value.to_string();
        } else if key == "Period" {
            if let Some((start, end, _)) = dates::stated_period(value) {
                self.cur.date = end.or(start);
            }
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Open Positions" => {
                if row.cell("DataDiscriminator").unwrap_or("Summary") != "Summary" {
                    return;
                }
                let (Some(symbol), Some(value), Some(category)) = (
                    row.cell("Symbol"),
                    dec(row.cell("Value")),
                    row.cell("Asset Category"),
                ) else {
                    return;
                };
                let ccy = row.cell("Currency").unwrap_or(&self.cur.base).to_string();
                // Flex rows carry their own as-of rate (no rate table).
                let fx = dec(row.cell("FX Rate"));
                self.cur
                    .rows
                    .push((symbol.to_string(), category.to_string(), value, ccy, fx));
            }
            "Net Asset Value" => {
                // table 1 rows: Asset Class + Current Total stamped
                // with the mapper's Report Date when one prints; the
                // Total row is its bucket's denominator
                let (Some(class), Some(current)) =
                    (row.cell("Asset Class"), dec(row.cell("Current Total")))
                else {
                    return;
                };
                let bucket = match row.cell("Report Date") {
                    Some(d) => self.cur.nav.entry(d.to_string()).or_default(),
                    None => &mut self.cur.undated,
                };
                if class.trim() == "Total" {
                    bucket.total = Some(current);
                } else if !class.starts_with(' ') {
                    bucket.classes.push((class.to_string(), current));
                }
            }
            "Base Currency Exchange Rate" => {
                if let (Some(ccy), Some(rate)) =
                    (row.cell("Currency"), dec(row.cell("Exchange Rate")))
                {
                    self.cur.rates.insert(ccy.to_string(), rate);
                }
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
        self.cur.acct = self.stamp.current();
        self.snaps
            .push((self.seq, std::mem::replace(&mut self.cur, blank_snap())));
        self.seq += 1;
    }

    fn report(&self) -> Value {
        let mut snaps: Vec<&(usize, Snap)> = self.snaps.iter().collect();
        snaps.sort_by_key(|(seq, _)| *seq);
        let mut out: Vec<(Option<String>, Value)> = Vec::new();
        let mut note_dated: usize = 0;
        let mut closure_fail = 0usize;
        let mut skipped: usize = 0;
        let mut undated_folded: usize = 0;

        for (_, s) in snaps {
            if s.nav.is_empty() {
                // No report date anywhere (the whole CSV family): one
                // snapshot at the unit meta Period end, as before.
                if s.rows.is_empty() && s.undated.total.is_none() {
                    continue;
                }
                let (Some(_), Some(date)) = (s.undated.total, s.date.clone()) else {
                    skipped += 1;
                    continue;
                };
                push_record(&mut out, s, date, &s.undated, true, &mut closure_fail);
                note_dated += 1;
                continue;
            }
            let mut buckets = s.nav.clone();
            if !s.undated.is_empty() {
                undated_folded += 1;
                if let Some(mut entry) = buckets.last_entry() {
                    entry.get_mut().merge(&s.undated);
                }
            }
            // Flex prints positions only at the period end: the stack
            // is as-of those rows and rides the max bucket.
            let last = buckets.keys().next_back().cloned();
            for (date, b) in &buckets {
                let with_stack = Some(date) == last.as_ref();
                push_record(&mut out, s, date.clone(), b, with_stack, &mut closure_fail);
                note_dated += 1;
            }
        }
        let mut notes = vec![Value::Str(
            "futures are an overlay line, never a slice: NAV table 1 has no futures class"
                .to_string(),
        )];
        if skipped > 0 {
            notes.push(Value::Str(format!(
                "files with positions but no NAV total or no date, skipped: {skipped}"
            )));
        }
        if undated_folded > 0 {
            notes.push(Value::Str(format!(
                "files with undated NAV rows folded into the latest report date: {undated_folded}"
            )));
        }
        if closure_fail > 0 {
            notes.push(Value::Str(format!("files failing closure: {closure_fail}")));
        }
        Value::Obj(vec![
            (
                "snapshots".to_string(),
                Value::Arr(self.stamp.records(&out)),
            ),
            (
                "dated_snapshots".to_string(),
                Value::Num(note_dated.to_string()),
            ),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}
