//! Target interface: one extraction goal per implementation file,
//! registered by name, selected at session open, mutually ignorant.

use crate::dec::Dec;
use crate::json::Value;
use crate::targets;

/// One data row plus its section title and header fields.
pub struct RowRef<'a> {
    pub title: &'a str,
    /// The row's own label column. Headerless rows ride the open
    /// section under a different label; cells shift one field left.
    pub label: &'a str,
    pub fields: &'a [String],
    pub cells: &'a [String],
}

/// Same column, two export families: activity-statement CSVs print the
/// EAV headers as `Field Name`/`Field Value` and the trade price as
/// `T. Price`; other exports print `Field`/`Value`/`Trade Price`.
const ALIASES: [(&str, &str); 3] = [
    ("Field", "Field Name"),
    ("Value", "Field Value"),
    ("Trade Price", "T. Price"),
];

impl<'a> RowRef<'a> {
    /// Cell under the named header field, or its alias when the header
    /// omits the primary name.
    pub fn cell(&self, field: &str) -> Option<&'a str> {
        let mut i = self.fields.iter().position(|f| f == field);
        if i.is_none() {
            if let Some((_, alt)) = ALIASES.iter().find(|(n, _)| *n == field) {
                i = self.fields.iter().position(|f| f == alt);
            }
        }
        i.and_then(|i| self.cells.get(i)).map(String::as_str)
    }

    /// A posting row's date under its per-encoding column twins:
    /// activity prints `Date` (intraday `Date/Time`), portfolio
    /// `Dividends` prints `Pay Date` (projected from `PayDate`),
    /// activity `Borrow Fee Details` prints `Value Date`.
    /// Table in routing.md.
    pub fn posting_date(&self) -> Option<&'a str> {
        ["Date", "Date/Time", "Pay Date", "Value Date"]
            .iter()
            .find_map(|c| self.cell(c))
            .map(str::trim)
            .filter(|v| !v.is_empty())
    }
}

/// A pluggable extraction target. Callbacks fire per file in feed
/// order; `report` renders the target's JSON fragment.
pub trait Target {
    fn name(&self) -> &'static str;
    fn on_file_begin(&mut self) {}
    fn on_meta(&mut self, _key: &str, _value: &str) {}
    /// A section-scoped `MetaInfo` key/value (portfolio-analysis
    /// exports); fires against the section named by field 1,
    /// independent of the active section cursor.
    fn on_section_meta(&mut self, _section: &str, _key: &str, _value: &str) {}
    /// Per unit before `on_file_end`: every account the unit names and
    /// its primary (statement) account, when known.
    fn on_file_accounts(&mut self, _accounts: &[String], _primary: Option<&str>) {}
    fn on_section(&mut self, _title: &str, _fields: &[String]) {}
    fn on_row(&mut self, _row: &RowRef) {}
    fn on_file_end(&mut self) {}
    fn report(&self) -> Value;
}

/// Per-record account stamping for account-scoped series targets.
/// Records pair with the account of the unit that produced them; the
/// `account` key is prepended only when the session spans accounts
/// (more than one distinct account id seen across all units), so
/// single-account output stays byte-identical.
#[derive(Default)]
pub struct AcctStamp {
    seen: std::collections::BTreeSet<String>,
    file: Option<String>,
}

impl AcctStamp {
    pub fn begin_file(&mut self) {
        self.file = None;
    }

    pub fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.seen.extend(accounts.iter().cloned());
        self.file = primary.map(str::to_string).or_else(|| {
            if accounts.len() == 1 {
                Some(accounts[0].clone())
            } else {
                None
            }
        });
    }

    /// The account to pair with records built from this file.
    pub fn current(&self) -> Option<String> {
        self.file.clone()
    }

    pub fn records(&self, records: &[(Option<String>, Value)]) -> Vec<Value> {
        let spanned = self.seen.len() > 1;
        records
            .iter()
            .map(|(acct, v)| {
                if !spanned {
                    return v.clone();
                }
                match v.clone() {
                    Value::Obj(mut pairs) => {
                        pairs.insert(
                            0,
                            (
                                "account".to_string(),
                                match acct {
                                    Some(a) => Value::Str(a.clone()),
                                    None => Value::Null,
                                },
                            ),
                        );
                        Value::Obj(pairs)
                    }
                    v => v,
                }
            })
            .collect()
    }

    /// Plain records paired with a parallel stamp vector; the same
    /// contract as [`AcctStamp::records`] for targets that keep
    /// `records: Vec<Value>` and fill stamps at file end.
    pub fn render(&self, records: &[Value], accts: &[Option<String>]) -> Vec<Value> {
        let pairs: Vec<(Option<String>, Value)> =
            accts.iter().cloned().zip(records.iter().cloned()).collect();
        self.records(&pairs)
    }
}

/// Caller-declared scalar knobs from a spec query (`name?k=v&k=v`).
/// Values are bare finite decimals; a target takes the knobs it knows
/// with [`Params::take_f64`], and a key no target took is rejected.
#[derive(Default)]
pub struct Params {
    pairs: Vec<(String, Dec)>,
    taken: Vec<bool>,
}

impl Params {
    /// Parse the part after `?`; the error names the offending part.
    fn parse(query: &str) -> Result<Params, String> {
        if query.is_empty() {
            return Err("empty query".to_string());
        }
        let mut pairs: Vec<(String, Dec)> = Vec::new();
        for part in query.split('&') {
            let (k, v) = part
                .split_once('=')
                .ok_or_else(|| format!("'{part}' is not k=v"))?;
            if k.is_empty()
                || !k.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
                || !k
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                return Err(format!("knob key '{k}' is not snake_case"));
            }
            if !is_bare_decimal(v) {
                return Err(format!("knob value '{v}' is not a bare finite decimal"));
            }
            let d = Dec::parse(v).map_err(|_| format!("knob value '{v}' is not a decimal"))?;
            if pairs.iter().any(|(ek, _)| ek == k) {
                return Err(format!("knob '{k}' given twice"));
            }
            pairs.push((k.to_string(), d));
        }
        Ok(Params {
            taken: vec![false; pairs.len()],
            pairs,
        })
    }

    /// Take a knob by key within `[lo, hi]`; `Ok(None)` when absent,
    /// `Err` when present but out of bounds.
    pub fn take_f64(&mut self, key: &str, lo: f64, hi: f64) -> Result<Option<f64>, String> {
        let Some(i) = self.pairs.iter().position(|(k, _)| k == key) else {
            return Ok(None);
        };
        self.taken[i] = true;
        let v = self.pairs[i].1.to_f64();
        if !v.is_finite() || v < lo || v > hi {
            return Err(format!("knob '{key}' must be within [{lo}, {hi}]"));
        }
        Ok(Some(v))
    }

    /// Keys the caller gave that no target took.
    pub fn untouched(&self) -> Vec<&str> {
        self.pairs
            .iter()
            .zip(&self.taken)
            .filter(|(_, t)| !**t)
            .map(|((k, _), _)| k.as_str())
            .collect()
    }
}

/// Optional sign, digits, at most one `.`: no parens, no separators,
/// no ISO affix, no `NaN`, no percent. Statement cell forms are not
/// knob forms.
fn is_bare_decimal(s: &str) -> bool {
    let t = s.strip_prefix('-').unwrap_or(s);
    !t.is_empty()
        && t.chars().all(|c| c.is_ascii_digit() || c == '.')
        && t.matches('.').count() <= 1
}

type Factory = fn(&mut Params) -> Option<Box<dyn Target>>;

/// Registry entries: name, constructor, accepted knob keys.
pub(crate) fn registry() -> &'static [(&'static str, Factory, &'static [&'static str])] {
    &[
        (
            "nav-series",
            |p| plain(p, targets::nav_series::NavSeries::new()),
            &[],
        ),
        (
            "attribution",
            |p| plain(p, targets::attribution::Attribution::new()),
            &[],
        ),
        (
            "risk-series",
            |p| plain(p, targets::risk_series::RiskSeries::new()),
            &[],
        ),
        (
            "risk-ratios",
            |p| targets::risk_ratios::RiskRatios::new(p).map(|t| Box::new(t) as Box<dyn Target>),
            &["rf"],
        ),
        (
            "tail-risk",
            |p| targets::tail_risk::TailRisk::new(p).map(|t| Box::new(t) as Box<dyn Target>),
            &["rf", "alpha", "horizon"],
        ),
        ("twr", |p| plain(p, targets::twr::Twr::new()), &[]),
        (
            "xirr",
            |p| targets::xirr::Xirr::new(p).map(|t| Box::new(t) as Box<dyn Target>),
            &["rf"],
        ),
        (
            "interest",
            |p| plain(p, targets::interest::Interest::new()),
            &[],
        ),
        (
            "basis-recon",
            |p| plain(p, targets::basis_recon::BasisRecon::new()),
            &[],
        ),
        (
            "borrow-fees",
            |p| plain(p, targets::borrow_fees::BorrowFees::new()),
            &[],
        ),
        (
            "leverage",
            |p| plain(p, targets::leverage::Leverage::new()),
            &[],
        ),
        (
            "cash-books",
            |p| plain(p, targets::cash_books::CashBooks::new()),
            &[],
        ),
        (
            "allocation",
            |p| plain(p, targets::alloc::Allocation::new()),
            &[],
        ),
        (
            "weights",
            |p| plain(p, targets::weights::Weights::new()),
            &[],
        ),
        ("trades", |p| plain(p, targets::trades::Trades::new()), &[]),
        (
            "quality",
            |p| plain(p, targets::quality::Quality::new()),
            &[],
        ),
        ("income", |p| plain(p, targets::income::Income::new()), &[]),
        (
            "realized-stlt",
            |p| plain(p, targets::realized_stlt::RealizedStlt::new()),
            &[],
        ),
        (
            "symbol-pnl",
            |p| plain(p, targets::symbol_pnl::SymbolPnl::new()),
            &[],
        ),
        (
            "dividends",
            |p| plain(p, targets::dividends::Dividends::new()),
            &[],
        ),
        (
            "stock-loan",
            |p| plain(p, targets::stock_loan::StockLoan::new()),
            &[],
        ),
        (
            "idle-cash",
            |p| plain(p, targets::idle_cash::IdleCash::new()),
            &[],
        ),
        (
            "fx-exposure",
            |p| plain(p, targets::fx_exposure::FxExposure::new()),
            &[],
        ),
        (
            "wash-sales",
            |p| plain(p, targets::wash_sales::WashSales::new()),
            &[],
        ),
        (
            "roll-yield",
            |p| plain(p, targets::roll_yield::RollYield::new()),
            &[],
        ),
        (
            "flow-timing",
            |p| plain(p, targets::flow_timing::FlowTiming::new()),
            &[],
        ),
        (
            "family-stated",
            |p| plain(p, targets::family_stated::FamilyStated::new()),
            &[],
        ),
        (
            "family-detected",
            |p| plain(p, targets::family_detected::FamilyDetected::new()),
            &[],
        ),
        (
            "subaccount-ledger",
            |p| plain(p, targets::subaccount_ledger::SubaccountLedger::new()),
            &[],
        ),
        (
            "capital-base",
            |p| targets::capital_base::CapitalBase::new(p).map(|t| Box::new(t) as Box<dyn Target>),
            &["vol_target"],
        ),
        (
            "economics",
            |p| plain(p, targets::economics::Economics::new()),
            &[],
        ),
        (
            "financing-legs",
            |p| plain(p, targets::financing_legs::FinancingLegs::new()),
            &[],
        ),
        (
            "ticker-map",
            |p| plain(p, targets::ticker_map::TickerMap::new()),
            &[],
        ),
        (
            "subset-ledger",
            |p| plain(p, targets::subset_ledger::SubsetLedger::new()),
            &[],
        ),
        (
            "subset-calendar",
            |p| plain(p, targets::subset_calendar::SubsetCalendar::new()),
            &[],
        ),
        (
            "perf-summary",
            |p| plain(p, targets::perf_summary::PerfSummary::new()),
            &[],
        ),
        (
            "account-rollup",
            |p| plain(p, targets::account_rollup::AccountRollup::new()),
            &[],
        ),
        (
            "return-series",
            |p| plain(p, targets::return_series::ReturnSeries::new()),
            &[],
        ),
        (
            "growth-series",
            |p| plain(p, targets::growth_series::GrowthSeries::new()),
            &[],
        ),
        (
            "benchmark-series",
            |p| plain(p, targets::benchmark_series::BenchmarkSeries::new()),
            &[],
        ),
        (
            "allocation-series",
            |p| plain(p, targets::allocation_series::AllocationSeries::new()),
            &[],
        ),
        (
            "concentration",
            |p| plain(p, targets::concentration::Concentration::new()),
            &[],
        ),
        (
            "contribution",
            |p| plain(p, targets::contribution::Contribution::new()),
            &[],
        ),
        (
            "perf-attribution",
            |p| plain(p, targets::perf_attribution::PerfAttribution::new()),
            &[],
        ),
        (
            "trade-summary",
            |p| plain(p, targets::trade_summary::TradeSummary::new()),
            &[],
        ),
        (
            "window-performance",
            |p| plain(p, targets::window_performance::WindowPerformance::new()),
            &[],
        ),
        (
            "holdings",
            |p| plain(p, targets::holdings::Holdings::new()),
            &[],
        ),
        (
            "risk-measures",
            |p| plain(p, targets::risk_measures::RiskMeasures::new()),
            &[],
        ),
    ]
}

/// Constructor shim for knobless targets.
fn plain<T: Target + 'static>(_p: &mut Params, t: T) -> Option<Box<dyn Target>> {
    Some(Box::new(t))
}

/// Base name of a spec, the part before any `?` query.
pub(crate) fn base_of(spec: &str) -> &str {
    spec.split('?').next().unwrap_or(spec)
}

/// Why a spec failed to build. `Unknown` keeps the unknown-name error
/// path byte-identical (the node suite asserts its message text).
pub(crate) enum BuildError {
    Unknown,
    Bad(String),
}

pub(crate) fn build(spec: &str) -> Result<Box<dyn Target>, BuildError> {
    let (base, query) = match spec.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (spec, None),
    };
    let Some((name, f, knobs)) = registry().iter().find(|(n, _, _)| *n == base).copied() else {
        return Err(BuildError::Unknown);
    };
    let accepts = || {
        if knobs.is_empty() {
            format!("target '{name}' accepts no knobs")
        } else {
            format!("target '{name}' accepts: {}", knobs.join(", "))
        }
    };
    let mut params = match query {
        None => Params::default(),
        Some(q) => Params::parse(q).map_err(|e| BuildError::Bad(format!("{e}; {}", accepts())))?,
    };
    if let Some(k) = params
        .pairs
        .iter()
        .map(|(k, _)| k)
        .find(|k| !knobs.contains(&k.as_str()))
    {
        return Err(BuildError::Bad(format!(
            "unknown knob '{k}'; {}",
            accepts()
        )));
    }
    match f(&mut params) {
        None => Err(BuildError::Bad(format!("bad knob value: {}", accepts()))),
        Some(t) if params.untouched().is_empty() => Ok(t),
        Some(_) => Err(BuildError::Bad(format!(
            "knobs left unused: {}; {}",
            params.untouched().join(", "),
            accepts()
        ))),
    }
}

/// Names accepted by [`crate::Session::open`].
pub fn target_names() -> Vec<&'static str> {
    registry().iter().map(|(n, _, _)| *n).collect()
}
