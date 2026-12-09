//! Streaming session: byte chunks of vertical-layout CSVs in, per-file
//! structural summaries and target reports out. Memory is bounded by
//! the largest single record plus the section list and the selected
//! targets' accumulators; file size is not held.
//!
//! Layout: every row is `[SectionName, RowType, cells..]`. A `Header`
//! row names a section's fields; `Data`/`Row` rows join the active
//! section. `Statement` rows carry key/value metadata. The one known
//! tag alias (`Change in NAV` rows under the `Change in Combined NAV`
//! header) is retagged. Rows join the active section by position, as
//! the reference reader does.

use crate::csv::Csv;
use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{self, RowRef, Target};
use crate::targets::metrics::bare_id;
use crate::tickers::{root_up, ticker_prefix};
use crate::xml::{Out, Xml};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Active feeder for the current file unit. Format is decided once per
/// unit from the first content byte (plan D1): leading BOM/whitespace
/// is skipped, `<` selects the XML decoder, anything else CSV; the
/// choice is sticky until the unit closes.
enum Feeder {
    /// Bytes seen so far are all ignorable leading whitespace/BOM.
    Undecided(Vec<u8>),
    Csv(Csv),
    Xml(Xml),
}

impl Default for Feeder {
    fn default() -> Self {
        Feeder::Undecided(Vec::new())
    }
}

/// More than this of pure whitespace before the first content byte is
/// treated as a CSV file (whitespace is never XML-ish).
const DETECT_CAP: usize = 4096;

/// Bytes allowed before the format decision: whitespace, and the
/// UTF-8 BOM when it is still at the head of the unit.
fn ignorable(acc: &[u8], b: u8) -> bool {
    const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
    if b.is_ascii_whitespace() {
        return true;
    }
    acc.len() < 3 && acc == &BOM[..acc.len()] && BOM.get(acc.len()) == Some(&b)
}

/// Route bytes to the decided feeder; XML statement-block closes
/// commit the current file unit right there.
fn feed_into(feeder: &mut Feeder, data: &[u8], s: &mut Session) {
    match feeder {
        Feeder::Undecided(_) => {}
        Feeder::Csv(csv) => csv.feed(data, &mut |rec| s.row(rec)),
        Feeder::Xml(xml) => xml.feed(data, &mut |o| match o {
            Out::Row(rec) => s.row(rec),
            Out::Commit(bad) => {
                s.file.bad_rows = bad;
                s.commit_unit();
            }
        }),
    }
}

/// Structure of one file fed to a [`Session`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileSummary {
    /// `Statement` key/value pairs, in first-seen order, last value kept.
    pub meta: Vec<(String, String)>,
    /// Sections in order of appearance; a repeated title appears twice.
    pub sections: Vec<SectionSummary>,
    /// Data rows counted into a section.
    pub data_rows: usize,
    /// Rows with fewer than two fields.
    pub short_rows: usize,
    /// Data rows with no section opened yet.
    pub orphan_rows: usize,
    /// Rows whose row type is neither `Header`, `Data`, `Row` nor
    /// `MetaInfo`.
    pub other_rows: usize,
    /// Section-scoped `MetaInfo` key/value rows (portfolio-analysis
    /// exports).
    pub meta_rows: usize,
    /// CSV records dropped as malformed.
    pub bad_rows: usize,
}

/// One section: its title, header fields and data row count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionSummary {
    pub title: String,
    pub fields: Vec<String>,
    pub rows: usize,
}

/// Pull metadata collected per file unit while rows flow: the
/// accounts the unit names and the period it covers. Reported under
/// the report's `meta` block; never enters target math.
#[derive(Default)]
struct UnitMeta {
    accounts: BTreeSet<String>,
    primary: Option<String>,
    from: Option<String>,
    to: Option<String>,
    period_text: Option<String>,
    kind: Option<String>,
    when_generated: Option<String>,
    format: Option<&'static str>,
    /// Base currency (ISO 4217) stated by portfolio-analysis exports;
    /// keyed only when known, so other families' meta is untouched.
    currency: Option<String>,
    /// Cadence evidence: series Date cells carrying a day vs cells
    /// naming a bare month (portfolio exports only).
    n_day: usize,
    n_month: usize,
    /// Consolidated entity report vs member account report, judged
    /// from the `Introduction` Account cell; None without one.
    consolidated: Option<bool>,
}

/// IB member account ids are `U` followed by digits; a consolidated
/// report prints the entity name where a member report prints its own
/// id (the same scope vocabulary as `Introduction.Account` records).
fn member_id(text: &str) -> bool {
    let t = text.trim();
    t.len() > 1 && t.starts_with('U') && t[1..].bytes().all(|b| b.is_ascii_digit())
}

/// Sections printing the account's own time series; their Date
/// column carries the file's cadence (portfolio exports).
const CADENCE_SECTIONS: [&str; 8] = [
    "Allocation by Asset Class",
    "Allocation by Financial Instrument",
    "Performance by Asset Class",
    "Performance by Financial Instrument",
    "Time Period Performance Statistics",
    "Time Period Benchmark Comparison",
    "Cumulative Performance Statistics",
    "Cumulative Benchmark Comparison",
];

/// What the session saw in one fed file (one `end_file`), in feed
/// order. File names are never known to the session — these are the
/// content-free facts a caller uses to identify the file it fed.
#[derive(Default)]
struct SourceMeta {
    format: &'static str,
    bytes: u64,
    units: usize,
    sections: usize,
    rows: usize,
    bad_rows: usize,
}

impl UnitMeta {
    /// Normalize and record one account id; blanks are not accounts.
    fn account(&mut self, raw: &str) {
        let id = bare_id(raw);
        if !id.is_empty() {
            self.accounts.insert(id);
        }
    }

    /// Record the unit's own (statement) account; first non-blank wins.
    fn set_primary(&mut self, raw: &str) {
        if self.primary.is_some() {
            return;
        }
        let id = bare_id(raw);
        if !id.is_empty() {
            self.primary = Some(id);
        }
    }

    /// A portfolio report's entity: the stated scope is the report, so
    /// the spelling is kept whole (entity names hold spaces) and the
    /// unit's account list is exactly this one entry.
    fn set_entity(&mut self, raw: &str) {
        let name = raw.trim();
        if name.is_empty() {
            return;
        }
        if self.primary.is_none() {
            self.primary = Some(name.to_string());
        }
        self.accounts.insert(name.to_string());
    }

    fn fragment(&self, index: usize, all: &mut BTreeSet<String>) -> Value {
        all.extend(self.accounts.iter().cloned());
        let text = self.period_text.as_deref().and_then(dates::stated_period);
        let opt = |v: Option<String>| match v {
            Some(v) => Value::Str(v),
            None => Value::Null,
        };
        let from = self
            .from
            .clone()
            .or_else(|| text.as_ref().and_then(|t| t.0.clone()));
        let to = self
            .to
            .clone()
            .or_else(|| text.as_ref().and_then(|t| t.1.clone()));
        let mut members = vec![
            ("index".to_string(), Value::Num(index.to_string())),
            (
                "format".to_string(),
                match self.format {
                    Some(f) => Value::Str(f.to_string()),
                    None => Value::Null,
                },
            ),
            (
                "accounts".to_string(),
                Value::Arr(self.accounts.iter().cloned().map(Value::Str).collect()),
            ),
            ("from".to_string(), opt(from)),
            ("to".to_string(), opt(to)),
            ("period".to_string(), opt(self.kind.clone())),
            (
                "when_generated".to_string(),
                opt(self.when_generated.clone()),
            ),
        ];
        if let Some(c) = &self.currency {
            members.push(("currency".to_string(), Value::Str(c.clone())));
        }
        if self.format == Some("ibkr-portfolio-csv") {
            let freq = if self.n_day > 0 {
                Some("daily")
            } else if self.n_month > 0 {
                Some("monthly")
            } else {
                None
            };
            if let Some(f) = freq {
                members.push(("frequency".to_string(), Value::Str(f.to_string())));
            }
            if let Some(c) = self.consolidated {
                members.push(("consolidated".to_string(), Value::Bool(c)));
            }
        }
        Value::Obj(members)
    }
}

/// Active ticker selection: rows keyed to a selected root are
/// dispatched, rows keyed to any other root are dropped, rows
/// with no key pass through as a named ticker-less residual.
/// Per section the dollars follow the same three-way partition,
/// exact by construction.
#[derive(Debug, Default)]
struct SecStat {
    matched: usize,
    unattributed: usize,
    dropped: usize,
    matched_usd: Dec,
    unattributed_usd: Dec,
    dropped_usd: Dec,
    non_usd: usize,
}

#[derive(Debug, Default)]
struct Selection {
    roots: BTreeSet<String>,
    /// Selected roots that have not matched a row yet.
    unmatched: BTreeSet<String>,
    stats: BTreeMap<String, SecStat>,
    /// Current file's base currency, from its `Statement` meta.
    base_ccy: String,
}

/// Money columns per section, for the partition dollars.
fn money_cols(title: &str) -> &'static [&'static str] {
    match title {
        "Trades" => &["Realized P/L", "Comm/Fee"],
        "Dividends"
        | "Interest"
        | "Withholding Tax"
        | "Deposits & Withdrawals"
        | "Option Cash Settlements"
        | "Corporate Actions" => &["Amount"],
        "Borrow Fee Details" => &["Borrow Fee"],
        "Change in Dividend Accruals" => &["Accrual Amount"],
        _ => &[],
    }
}

/// The row's money in base-currency units, or `None` when the
/// section carries none; `Some(None)` marks a non-base row.
fn row_money(
    title: &str,
    fields: &[String],
    cells: &[String],
    base_ccy: &str,
) -> Option<Option<Dec>> {
    let cols = money_cols(title);
    if cols.is_empty() {
        return None;
    }
    let ccy = fields
        .iter()
        .position(|f| f == "Currency")
        .and_then(|i| cells.get(i))
        .map(String::as_str)
        .unwrap_or("USD");
    if !base_ccy.is_empty() && ccy != base_ccy {
        return Some(None);
    }
    let mut any = false;
    let mut sum = Dec::ZERO;
    for col in cols {
        if let Some(raw) = fields
            .iter()
            .position(|f| f == col)
            .and_then(|i| cells.get(i))
        {
            if let Ok(v) = Dec::parse(raw) {
                sum = sum + v;
                any = true;
            }
        }
    }
    if any { Some(Some(sum)) } else { None }
}

/// Portfolio-analysis projection: at section open on a portfolio
/// export, the three sections whose content matches an activity
/// statement target are renamed to the title that target reads.
/// Input-only renames; output names belong to the targets. Every
/// other title is presented raw.
fn pamap(title: &str, fields: &[String]) -> (String, Vec<String>) {
    let (t, cols): (&str, &[(&str, &str)]) = match title {
        "Deposits And Withdrawals" => ("Deposits & Withdrawals", &[("Date", "Settle Date")]),
        "Interest Details" => ("Interest", &[]),
        "Dividends" => (
            "Dividends",
            &[("PayDate", "Pay Date"), ("Ex-Date", "Ex Date")],
        ),
        _ => return (title.to_string(), fields.to_vec()),
    };
    let mut f = fields.to_vec();
    for slot in &mut f {
        for (from, to) in cols {
            if slot == from {
                *slot = (*to).to_string();
            }
        }
    }
    (t.to_string(), f)
}

/// A row's selection key: the `Symbol` column when present and
/// non-empty, else the `TICKER(…)` description prefix in the
/// sections that carry a ticker only in `Description`. Nothing
/// else is attributed.
fn row_root(title: &str, fields: &[String], cells: &[String]) -> Option<String> {
    let cell = |name: &str| -> Option<&str> {
        fields
            .iter()
            .position(|f| f == name)
            .and_then(|i| cells.get(i))
            .map(String::as_str)
    };
    if let Some(sym) = cell("Symbol") {
        let sym = sym.trim();
        if !sym.is_empty() {
            return Some(root_up(sym));
        }
    }
    if matches!(
        title,
        "Dividends" | "Option Cash Settlements" | "Corporate Actions"
    ) {
        if let Some(t) = cell("Description").and_then(ticker_prefix) {
            return Some(root_up(&t));
        }
    }
    None
}

impl Selection {
    fn fragment(&self) -> Value {
        let keys: Vec<&String> = self.stats.keys().collect();
        let mut sel = Dec::ZERO;
        let mut other = Dec::ZERO;
        let mut keyless = Dec::ZERO;
        let mut non_usd = 0usize;
        for s in self.stats.values() {
            sel = sel + s.matched_usd;
            other = other + s.dropped_usd;
            keyless = keyless + s.unattributed_usd;
            non_usd += s.non_usd;
        }
        let grand = (sel + other) + keyless;
        let stats: Vec<Value> = self
            .stats
            .values()
            .map(|s| {
                Value::Obj(vec![
                    ("matched".to_string(), Value::Num(s.matched.to_string())),
                    (
                        "unattributed".to_string(),
                        Value::Num(s.unattributed.to_string()),
                    ),
                    ("dropped".to_string(), Value::Num(s.dropped.to_string())),
                    ("matched_usd".to_string(), Value::num(&s.matched_usd)),
                    (
                        "unattributed_usd".to_string(),
                        Value::num(&s.unattributed_usd),
                    ),
                    ("dropped_usd".to_string(), Value::num(&s.dropped_usd)),
                    (
                        "non_usd_rows".to_string(),
                        Value::Num(s.non_usd.to_string()),
                    ),
                ])
            })
            .collect();
        Value::Obj(vec![
            (
                "selected".to_string(),
                Value::Arr(self.roots.iter().cloned().map(Value::Str).collect()),
            ),
            (
                "unmatched_selection".to_string(),
                Value::Arr(self.unmatched.iter().cloned().map(Value::Str).collect()),
            ),
            (
                "partition".to_string(),
                Value::Obj(vec![
                    ("selected_roots".to_string(), Value::num(&sel)),
                    ("every_other_root".to_string(), Value::num(&other)),
                    ("ticker_less".to_string(), Value::num(&keyless)),
                    ("grand_total".to_string(), Value::num(&grand)),
                    (
                        "non_usd_rows_held_out".to_string(),
                        Value::Num(non_usd.to_string()),
                    ),
                ]),
            ),
            (
                "sections".to_string(),
                Value::Obj(keys.into_iter().cloned().zip(stats).collect()),
            ),
            (
                "notes".to_string(),
                Value::Arr(vec![
                    Value::Str("rows with no selection key pass through to every target as the ticker-less residual: financing, funding and NAV money is in it".to_string()),
                    Value::Str("selection is by root, not product: letters shared by a stock and a futures root select both".to_string()),
                    Value::Str("unmatched_selection lists typed roots that hit no row: a typo is indistinguishable from an untouched ticker otherwise".to_string()),
                    Value::Str("the partition is exact by construction: components sum to the grand total; every_other_root is the column a typed selection hides".to_string()),
                    Value::Str("Option Cash Settlements is assignment/exercise cash, not P&L: the P&L of those closings already sits in the root columns".to_string()),
                ]),
            ),
        ])
    }
}

/// Session construction errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    /// Requested target names that do not exist; carries the unknown
    /// names in request order.
    UnknownTargets(Vec<String>),
    /// A spec failed to parse, named a knob its target does not
    /// accept, or duplicated another spec's base name.
    BadSpec(String),
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::UnknownTargets(names) => write!(
                f,
                "unknown targets: {}; known targets: {}",
                names.join(", "),
                target::target_names().join(", ")
            ),
            SessionError::BadSpec(reason) => {
                write!(f, "bad target spec: {reason}")
            }
        }
    }
}

impl std::error::Error for SessionError {}

/// Default session: feed chunks of one file, call [`Session::end_file`],
/// repeat for the next file. Each fed unit is CSV or Flex-style XML,
/// decided at its first content byte.
#[derive(Default)]
pub struct Session {
    feeder: Feeder,
    file: FileSummary,
    unit: UnitMeta,
    units: Vec<UnitMeta>,
    /// Format decided at the current file's first content byte.
    format: Option<&'static str>,
    /// Raw bytes fed since the last `end_file`.
    bytes: u64,
    /// `units.len()` snapshot at the current file's first byte.
    units0: usize,
    sources: Vec<SourceMeta>,
    /// Index of the active section in `file.sections`.
    cur: Option<usize>,
    files: Vec<FileSummary>,
    targets: Vec<Box<dyn Target>>,
    sel: Option<Selection>,
}

impl Session {
    /// Structural summaries only, no targets.
    pub fn new() -> Self {
        Self::default()
    }

    /// Session with the named targets; fails listing the unknown names.
    /// Specs may carry knob queries (`"risk-ratios?rf=0.03"`); a bad
    /// spec or a duplicated base name is [`SessionError::BadSpec`].
    pub fn open(names: &[&str]) -> Result<Self, SessionError> {
        let mut targets = Vec::new();
        let mut unknown = Vec::new();
        for name in names {
            match target::build(name) {
                Ok(t) => targets.push(t),
                Err(target::BuildError::Unknown) => unknown.push((*name).to_string()),
                Err(target::BuildError::Bad(reason)) => {
                    return Err(SessionError::BadSpec(format!("'{name}': {reason}")));
                }
            }
        }
        if !unknown.is_empty() {
            return Err(SessionError::UnknownTargets(unknown));
        }
        for (i, a) in names.iter().enumerate() {
            if let Some(b) = names[i + 1..]
                .iter()
                .find(|b| target::base_of(b) == target::base_of(a))
            {
                return Err(SessionError::BadSpec(format!(
                    "duplicate target '{}': '{a}' and '{b}'",
                    target::base_of(a)
                )));
            }
        }
        let mut s = Session {
            targets,
            ..Default::default()
        };
        for t in s.targets.iter_mut() {
            t.on_file_begin();
        }
        Ok(s)
    }

    /// Session with a ticker selection: each typed ticker is
    /// root-upped, and only rows keyed to a selected root (plus
    /// every keyless row) reach the targets. The session's own
    /// `filter` report fragment lists the selection, the roots
    /// that matched nothing, and per-section row dispositions.
    /// An empty selection behaves like [`Session::open`].
    pub fn open_selected(names: &[&str], tickers: &[&str]) -> Result<Self, SessionError> {
        let mut s = Self::open(names)?;
        if !tickers.is_empty() {
            let roots: BTreeSet<String> = tickers.iter().map(|t| root_up(t)).collect();
            s.sel = Some(Selection {
                unmatched: roots.clone(),
                roots,
                stats: BTreeMap::new(),
                base_ccy: String::new(),
            });
        }
        Ok(s)
    }

    /// Feed bytes of the current file. The first content byte decides
    /// the format (CSV or XML); the choice sticks until [`Session::end_file`].
    pub fn feed(&mut self, bytes: &[u8]) {
        self.bytes += bytes.len() as u64;
        let mut feeder = std::mem::take(&mut self.feeder);
        if let Feeder::Undecided(acc) = &mut feeder {
            let mut i = 0;
            while i < bytes.len() && acc.len() < DETECT_CAP && ignorable(acc, bytes[i]) {
                acc.push(bytes[i]);
                i += 1;
            }
            if i == bytes.len() && acc.len() < DETECT_CAP {
                self.feeder = feeder;
                return;
            }
            let acc = std::mem::take(acc);
            self.format = Some(if bytes.get(i) == Some(&b'<') {
                "ibkr-flex-xml"
            } else {
                "ibkr-stmt-csv"
            });
            self.units0 = self.units.len();
            feeder = if bytes.get(i) == Some(&b'<') {
                Feeder::Xml(Xml::default())
            } else {
                Feeder::Csv(Csv::default())
            };
            feed_into(&mut feeder, &acc, self);
            feed_into(&mut feeder, &bytes[i..], self);
        } else {
            feed_into(&mut feeder, bytes, self);
        }
        self.feeder = feeder;
    }

    /// Close the current file and record its summary. For XML, file
    /// units were already committed at each statement-block close; an
    /// open unit is committed only if it saw meta or rows, and nothing
    /// extra is pushed when the last unit auto-committed. CSV always
    /// pushes exactly one summary.
    pub fn end_file(&mut self) {
        let u0 = if self.format.is_none() {
            self.units.len()
        } else {
            self.units0
        };
        if self.format.is_none() {
            self.format = Some("ibkr-stmt-csv");
        }
        match std::mem::take(&mut self.feeder) {
            Feeder::Undecided(acc) => {
                let mut csv = Csv::default();
                csv.feed(&acc, &mut |rec| self.row(rec));
                self.file.bad_rows = csv.bad;
                self.commit_unit();
            }
            Feeder::Csv(mut csv) => {
                csv.finish(&mut |rec| self.row(rec));
                self.file.bad_rows = csv.bad;
                self.commit_unit();
            }
            Feeder::Xml(mut xml) => {
                xml.finish(&mut |o| {
                    if let Out::Row(rec) = o {
                        self.row(rec);
                    }
                });
                let bad = xml.take_bad();
                if xml.has_unit_content() || xml.committed == 0 {
                    self.file.bad_rows = bad;
                    self.commit_unit();
                }
            }
        }
        self.sources.push(SourceMeta {
            format: self.format.take().unwrap_or("ibkr-stmt-csv"),
            bytes: std::mem::take(&mut self.bytes),
            units: self.units.len() - u0,
            sections: self.files[u0..].iter().map(|f| f.sections.len()).sum(),
            rows: self.files[u0..].iter().map(|f| f.data_rows).sum(),
            bad_rows: self.files[u0..].iter().map(|f| f.bad_rows).sum(),
        });
        self.feeder = Feeder::default();
    }

    /// Close the current file summary: targets see file end/begin, and
    /// the summary joins `files()`.
    fn commit_unit(&mut self) {
        self.cur = None;
        self.unit.format = self.format;
        if let Some(sel) = self.sel.as_mut() {
            sel.base_ccy.clear();
        }
        let accounts: Vec<String> = self.unit.accounts.iter().cloned().collect();
        let primary = self.unit.primary.clone();
        for t in self.targets.iter_mut() {
            t.on_file_accounts(&accounts, primary.as_deref());
            t.on_file_end();
        }
        self.files.push(std::mem::take(&mut self.file));
        self.units.push(std::mem::take(&mut self.unit));
        for t in self.targets.iter_mut() {
            t.on_file_begin();
        }
    }

    /// Summaries of all closed files, in feed order.
    pub fn files(&self) -> &[FileSummary] {
        &self.files
    }

    /// Session report: closed file count, each target's fragment in
    /// open order, and the pull `meta` block.
    pub fn report(&self) -> Value {
        let frags = self
            .targets
            .iter()
            .map(|t| (t.name().to_string(), t.report()))
            .collect();
        let mut out: Vec<(String, Value)> = vec![(
            "files".to_string(),
            Value::Num(self.files.len().to_string()),
        )];
        if let Some(sel) = &self.sel {
            out.push(("filter".to_string(), sel.fragment()));
        }
        out.push(("targets".to_string(), Value::Obj(frags)));
        out.push(("meta".to_string(), self.meta_fragment()));
        Value::Obj(out)
    }

    /// Per unit, in feed order: accounts, ISO period bounds, period
    /// kind, generation time; plus the union of all unit accounts.
    fn meta_fragment(&self) -> Value {
        let mut all = BTreeSet::new();
        let files: Vec<Value> = self
            .units
            .iter()
            .enumerate()
            .map(|(i, u)| u.fragment(i, &mut all))
            .collect();
        Value::Obj(vec![
            ("files".to_string(), Value::Arr(files)),
            (
                "accounts".to_string(),
                Value::Arr(all.into_iter().map(Value::Str).collect()),
            ),
            (
                "sources".to_string(),
                Value::Arr(
                    self.sources
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            Value::Obj(vec![
                                ("index".to_string(), Value::Num(i.to_string())),
                                ("format".to_string(), Value::Str(s.format.to_string())),
                                ("bytes".to_string(), Value::Num(s.bytes.to_string())),
                                ("units".to_string(), Value::Num(s.units.to_string())),
                                ("sections".to_string(), Value::Num(s.sections.to_string())),
                                ("rows".to_string(), Value::Num(s.rows.to_string())),
                                ("bad_rows".to_string(), Value::Num(s.bad_rows.to_string())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }

    /// Report as compact JSON text.
    pub fn report_text(&self) -> String {
        self.report().text()
    }

    fn row(&mut self, rec: Vec<String>) {
        if rec.len() < 2 {
            self.file.short_rows += 1;
            return;
        }
        let rtype: &str = &rec[1];
        if rtype == "Fields" {
            // XML additive growth: append names the active section has
            // not seen; rows already dispatched keep their own cells.
            if let Some(i) = self.cur {
                let fields = &mut self.file.sections[i].fields;
                for f in &rec[2..] {
                    if !fields.iter().any(|x| x == f) {
                        fields.push(f.clone());
                    }
                }
            }
            return;
        }
        if rtype == "MetaInfo" {
            // Family refine (content-based, never file-name-based).
            if self.format == Some("ibkr-stmt-csv") {
                self.format = Some("ibkr-portfolio-csv");
            }
            if rec.len() < 4 {
                self.file.other_rows += 1;
                return;
            }
            self.file.meta_rows += 1;
            match rec[2].as_str() {
                "Analysis Period" => self.unit.period_text = Some(rec[3].clone()),
                "As Of" if self.unit.to.is_none() => {
                    self.unit.to = dates::stated_to_iso(&rec[3]);
                }
                _ => {}
            }
            for t in self.targets.iter_mut() {
                t.on_section_meta(&rec[0], &rec[2], &rec[3]);
            }
            return;
        }
        if rtype == "Header" {
            if self.format == Some("ibkr-stmt-csv") && rec[0] == "Introduction" {
                self.format = Some("ibkr-portfolio-csv");
            }
            let (title, fields) = if self.format == Some("ibkr-portfolio-csv") {
                pamap(&rec[0], &rec[2..])
            } else {
                (rec[0].clone(), rec[2..].to_vec())
            };
            self.file.sections.push(SectionSummary {
                title: title.clone(),
                fields: fields.clone(),
                rows: 0,
            });
            self.cur = Some(self.file.sections.len() - 1);
            for t in self.targets.iter_mut() {
                t.on_section(&title, &fields);
            }
            return;
        }
        if rec[0] == "Statement" && rec.len() >= 4 {
            if rec[2] == "Currency" {
                if let Some(sel) = self.sel.as_mut() {
                    sel.base_ccy = rec[3].trim().to_string();
                }
            }
            match rec[2].as_str() {
                "Account" | "Account ID" => {
                    self.unit.account(&rec[3]);
                    self.unit.set_primary(&rec[3]);
                }
                "Period From" => self.unit.from = Some(rec[3].trim().to_string()),
                "Period To" => self.unit.to = Some(rec[3].trim().to_string()),
                "Period Kind" => self.unit.kind = Some(rec[3].clone()),
                "When Generated" | "WhenGenerated" => {
                    self.unit.when_generated = Some(rec[3].clone())
                }
                "Period" => self.unit.period_text = Some(rec[3].clone()),
                _ => {}
            }
            match self.file.meta.iter_mut().find(|e| e.0 == rec[2]) {
                Some(e) => e.1 = rec[3].clone(),
                None => self.file.meta.push((rec[2].clone(), rec[3].clone())),
            }
            for t in self.targets.iter_mut() {
                t.on_meta(&rec[2], &rec[3]);
            }
            return;
        }
        if rtype != "Data" && rtype != "Row" {
            self.file.other_rows += 1;
            return;
        }
        if rec[0] == "Change in NAV" {
            let want = "Change in Combined NAV";
            match self.file.sections.iter().rposition(|s| s.title == want) {
                Some(i) => self.cur = Some(i),
                None => match self
                    .file
                    .sections
                    .iter()
                    .rposition(|s| s.title == "Change in NAV")
                {
                    // XML path: the header arrived under the raw tag.
                    Some(i) => {
                        self.file.sections[i].title = want.to_string();
                        self.cur = Some(i);
                    }
                    None => {
                        // Rows arrive before any header: the first row names fields.
                        let n = (rec.len() - 2).min(2);
                        self.file.sections.push(SectionSummary {
                            title: want.to_string(),
                            fields: rec[2..2 + n].to_vec(),
                            rows: 0,
                        });
                        self.cur = Some(self.file.sections.len() - 1);
                        return;
                    }
                },
            }
        }
        let Some(i) = self.cur else {
            self.file.orphan_rows += 1;
            return;
        };
        self.file.sections[i].rows += 1;
        self.file.data_rows += 1;
        // A refined portfolio unit's scope is its Introduction entity;
        // Account columns inside its sections are member/benchmark rows.
        let portfolio = matches!(self.format, Some("ibkr-portfolio-csv"));
        let Session {
            file,
            targets,
            sel,
            unit,
            ..
        } = self;
        // Dispatch on the OPENED section title: portfolio-analysis
        // projection renames at the Header; rows still print the raw
        // section name on every line.
        let title: &str = &file.sections[i].title;
        let row = RowRef {
            title,
            label: &rec[0],
            fields: &file.sections[i].fields,
            cells: &rec[2..],
        };
        // Cadence evidence: the series sections print one row per
        // period; a day-carrying Date cell means a daily file.
        if portfolio && CADENCE_SECTIONS.contains(&title) {
            if let Some(d) = row.cell("Date") {
                match dates::grain(d) {
                    Some("daily") => unit.n_day += 1,
                    Some("monthly") => unit.n_month += 1,
                    _ => {}
                }
            }
        }
        // Unit account harvest: member lists and account columns name
        // accounts the Statement meta may not carry.
        if title == "Account Information" {
            match row.cell("Field") {
                Some("Account") => {
                    let v = row.cell("Value").unwrap_or_default();
                    unit.account(v);
                    unit.set_primary(v);
                }
                Some("Accounts Included") => {
                    for part in row.cell("Value").unwrap_or_default().split(',') {
                        unit.account(part);
                    }
                }
                _ => {}
            }
        } else if title == "Introduction" && rec[0] == "Introduction" {
            // The report entity IS this family's scope, recorded whole.
            // Only rows LABELED Introduction count: stray MetaInfo-style
            // rows (e.g. Profile) ride the open section without a Header.
            if let Some(a) = row.cell("Account") {
                unit.set_entity(a);
                let t = a.trim();
                if unit.consolidated.is_none() && !t.is_empty() {
                    unit.consolidated = Some(!member_id(t));
                }
            }
            if unit.currency.is_none() {
                if let Some(c) = row.cell("BaseCurrency") {
                    let c = c.trim().to_string();
                    if !c.is_empty() {
                        unit.currency = Some(c.clone());
                        if let Some(sel) = sel.as_mut() {
                            sel.base_ccy = c;
                        }
                    }
                }
            }
        } else if let Some(a) = row.cell("Account").filter(|_| !portfolio) {
            // subtotal labels are not account ids, in any family
            let a = a.trim();
            if !a.is_empty()
                && !a.eq_ignore_ascii_case("total")
                && !a.eq_ignore_ascii_case("totals")
                && !a.eq_ignore_ascii_case("account")
            {
                unit.account(a);
            }
        }
        if let Some(sel) = sel.as_mut() {
            let money = row_money(title, &file.sections[i].fields, &rec[2..], &sel.base_ccy);
            let root = row_root(title, &file.sections[i].fields, &rec[2..]);
            let kept = match &root {
                Some(r) => {
                    let hit = sel.roots.contains(r);
                    if hit {
                        sel.unmatched.remove(r);
                    }
                    hit
                }
                None => true,
            };
            let d = sel.stats.entry(title.to_string()).or_default();
            let add = match money {
                Some(Some(v)) => Some(v),
                Some(None) => {
                    d.non_usd += 1;
                    None
                }
                None => None,
            };
            match (&root, kept) {
                (Some(_), true) => {
                    d.matched += 1;
                    if let Some(v) = add {
                        d.matched_usd = d.matched_usd + v;
                    }
                }
                (Some(_), false) => {
                    d.dropped += 1;
                    if let Some(v) = add {
                        d.dropped_usd = d.dropped_usd + v;
                    }
                    return;
                }
                (None, _) => {
                    d.unattributed += 1;
                    if let Some(v) = add {
                        d.unattributed_usd = d.unattributed_usd + v;
                    }
                }
            }
        }
        for t in targets.iter_mut() {
            t.on_row(&row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UnitMeta;
    use std::collections::BTreeSet;

    #[test]
    fn meta_currency_only_when_known() {
        let mut all = BTreeSet::new();
        let mut m = UnitMeta::default();
        let text = m.fragment(0, &mut all).text();
        assert!(
            !text.contains("currency"),
            "unknown currency must not be keyed: {text}"
        );
        m.currency = Some("USD".to_string());
        let text = m.fragment(0, &mut all).text();
        assert!(
            text.ends_with("\"currency\":\"USD\"}"),
            "known currency must be keyed last: {text}"
        );
    }
}
