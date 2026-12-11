//! Shared per-period dollar-ledger machinery for the ledger targets
//! (`capital-base`, `subaccount-ledger`, `subset-ledger`, `subset-calendar`).
//!
//! Population sd on purpose, matching every shipped ledger Sharpe vector;
//! the sample sd in `risk-ratios`/`tail-risk` is a separate convention.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json;
use crate::json::Value;
use crate::target::RowRef;

pub(crate) const NOTIONALS: [f64; 3] = [100_000.0, 500_000.0, 2_000_000.0];

pub(crate) type DayKey = (String, String, String);
pub(crate) type Series = Vec<((String, String), Dec)>;

pub(crate) fn bare_id(raw: &str) -> String {
    raw.split_whitespace()
        .next()
        .unwrap_or(raw)
        .trim_end_matches(',')
        .to_string()
}

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

/// Ledger P&L of a row: realized + commission, Dividend/Interest postings,
/// Borrow Fee; None for every other row.
pub(crate) fn leg_pnl(row: &RowRef) -> Option<Dec> {
    match row.title {
        "Trades" => {
            if row.cell("Realized P/L").is_none() && row.cell("Comm/Fee").is_none() {
                return None;
            }
            let r = dec(row.cell("Realized P/L")).unwrap_or(Dec::ZERO);
            let c = dec(row.cell("Comm/Fee")).unwrap_or(Dec::ZERO);
            Some(r + c)
        }
        "Dividends" | "Interest" => dec(row.cell("Amount")),
        "Borrow Fee Details" => dec(row.cell("Borrow Fee")),
        _ => None,
    }
}

/// The attributed-account chain shared by the account-keyed detail
/// targets: row `Account` cell (non-blank) → the unit's primary when
/// that is a bare account token → `unknown`. The empty string never
/// appears; entity names are not bare tokens, so an entity rollup
/// attributes honestly to `unknown`. The primary is captured from the
/// same stream facts the session records: statement/flex `Account`/
/// `Account ID` meta, the activity `Account Information` account row,
/// and the portfolio `Introduction` account (row-label guarded, as in
/// `return-series`). Funder ids in description free-text are never a
/// source.
#[derive(Default)]
pub(crate) struct UnitAccount {
    primary: Option<String>,
}

impl UnitAccount {
    pub fn begin_file(&mut self) {
        *self = Self::default();
    }

    pub fn on_meta(&mut self, key: &str, value: &str) {
        if matches!(key, "Account" | "Account ID") {
            self.set(value);
        }
    }

    /// Feed every row before dispatching on its section.
    pub fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Introduction" if row.label == "Introduction" => {
                if let Some(a) = row.cell("Account") {
                    self.set(a);
                }
            }
            "Account Information" if row.cell("Field") == Some("Account") => {
                if let Some(v) = row.cell("Value") {
                    self.set(v);
                }
            }
            _ => {}
        }
    }

    pub fn primary(&self) -> Option<String> {
        self.primary.clone()
    }

    fn set(&mut self, value: &str) {
        // Bare-token test on the WHOLE trimmed value: `bare_id`'s
        // first-token trim would cut an entity name to one word.
        let v = value.trim();
        if self.primary.is_none() && v.len() > 1 && v.bytes().all(|b| b.is_ascii_alphanumeric()) {
            self.primary = Some(v.to_string());
        }
    }

    /// The account attributed to a row; never empty, never an entity name.
    pub fn account_of(&self, row: &RowRef) -> String {
        row.cell("Account")
            .map(bare_id)
            .filter(|a| !a.is_empty())
            .or_else(|| self.primary.clone())
            .unwrap_or_else(|| "unknown".to_string())
    }
}

/// Summary-block marker: the all-currency cash block tags EVERY row of
/// its block with `Base Currency Summary` (CSV) / `BASE_SUMMARY` (Flex)
/// under one of the block's columns; a marker-only match is last-wins
/// over the block's numeric rows.
pub(crate) fn cash_block_marker(row: &RowRef) -> bool {
    ["Currency Summary", "Category", "Currency"]
        .iter()
        .any(|col| {
            matches!(
                row.cell(col),
                Some("Base Currency Summary") | Some("BASE_SUMMARY")
            )
        })
}

/// The block's ENDING-CASH line only. When the export prints a label
/// column (`Currency Summary` — CSV template and Flex unfold) the label
/// must be exactly `Ending Cash`: a printed `Ending Settled Cash` twin,
/// a Com/Sec subline or an SLB collateral row never is. On the
/// `Category`-column template there is no label column and the marker
/// row is itself the ending line.
pub(crate) fn ending_cash_row(row: &RowRef) -> bool {
    cash_block_marker(row)
        && match row.cell("Currency Summary") {
            Some(label) => label.trim() == "Ending Cash",
            None => true,
        }
}

/// IB's summary/footer rows inside detail sections: the frozen marker
/// vocabulary, EXACT equality (a description containing "Total" must
/// survive) in the row's label cell — first column, else `Currency`,
/// else `Asset Category` — while every attribution cell is empty.
/// Summary rows carry attribution nowhere; detail rows always carry
/// at least Account, Date (or `Date/Time`) or Symbol.
pub(crate) fn footer_row(row: &RowRef) -> bool {
    let attributed = ["Account", "Date", "Date/Time", "Symbol"]
        .iter()
        .any(|c| row.cell(c).is_some_and(|v| !v.trim().is_empty()));
    if attributed {
        return false;
    }
    let marker = |v: &str| {
        let v = v.trim();
        matches!(v, "Total" | "Total in USD" | "Total Interest in USD")
            || (v.starts_with("Starting ") && v.ends_with(" in USD"))
            || (v.starts_with("Ending ") && v.ends_with(" in USD"))
    };
    row.cells.first().is_some_and(|v| marker(v))
        || row.cell("Currency").is_some_and(marker)
        || row.cell("Asset Category").is_some_and(marker)
}

/// Per-section counts of detail rows and excluded footer rows; a
/// section that printed ONLY footer rows gets a counted note — a
/// silent zero would read as "no dividends this month".
#[derive(Default)]
pub(crate) struct SectionTally {
    rows: BTreeMap<String, (usize, usize)>,
}

impl SectionTally {
    pub fn seen(&mut self, title: &str, footer: bool) {
        let e = self.rows.entry(title.to_string()).or_default();
        if footer {
            e.0 += 1;
        } else {
            e.1 += 1;
        }
    }

    pub fn footer_only_notes(&self) -> Vec<String> {
        self.rows
            .iter()
            .filter(|(_, (footers, details))| *footers > 0 && *details == 0)
            .map(|(title, (footers, _))| {
                format!("{title}: IB summary rows only ({footers}); nothing counted")
            })
            .collect()
    }
}

/// Period sums grouped into one sorted-by-insertion series per leg.
pub(crate) fn leg_series(sums: &BTreeMap<DayKey, Dec>) -> BTreeMap<String, Series> {
    let mut legs: BTreeMap<String, Series> = BTreeMap::new();
    for (leg, from, to) in sums
        .keys()
        .map(|(l, f, t)| (l.clone(), f.clone(), t.clone()))
    {
        let pnl = sums[&(leg.clone(), from.clone(), to.clone())];
        legs.entry(leg).or_default().push(((from, to), pnl));
    }
    legs
}

/// Day gaps between consecutive period starts of a leg series.
pub(crate) fn period_spans(series: &Series) -> Vec<i64> {
    series
        .windows(2)
        .filter_map(|w| {
            let a = dates::iso_to_days(&w[0].0.0)?;
            let b = dates::iso_to_days(&w[1].0.0)?;
            Some((b - a).max(1))
        })
        .collect()
}

/// Periods per year from the median gap spacing.
pub(crate) fn pp_year(spans: &[i64]) -> Option<f64> {
    if spans.is_empty() {
        return None;
    }
    let mut g = spans.to_vec();
    g.sort_unstable();
    Some(365.25 / g[g.len() / 2] as f64)
}

/// Population-sd metrics over one leg's per-period dollar P&L series.
pub(crate) struct Ledger {
    pub total: f64,
    pub n: usize,
    pub mean: f64,
    pub sd: f64,
    pub max_dd: f64,
    pub pos: f64,
    pub neg: f64,
    n_pos: usize,
    n_neg: usize,
}

impl Ledger {
    pub(crate) fn new(pnls: &[f64]) -> Ledger {
        let total: f64 = pnls.iter().sum();
        let mut cum = 0.0f64;
        let mut peak = 0.0f64;
        let mut max_dd = 0.0f64;
        for p in pnls {
            cum += p;
            if cum > peak {
                peak = cum;
            }
            if cum - peak < max_dd {
                max_dd = cum - peak;
            }
        }
        let pos: f64 = pnls.iter().filter(|p| **p > 0.0).sum();
        let neg: f64 = pnls.iter().filter(|p| **p < 0.0).sum();
        let n = pnls.len();
        let nf = n as f64;
        let mean = if nf > 0.0 { total / nf } else { 0.0 };
        let var = if nf > 0.0 {
            pnls.iter().map(|p| (p - mean) * (p - mean)).sum::<f64>() / nf
        } else {
            0.0
        };
        Ledger {
            total,
            n,
            mean,
            sd: var.sqrt(),
            max_dd,
            pos,
            neg,
            n_pos: pnls.iter().filter(|p| **p > 0.0).count(),
            n_neg: pnls.iter().filter(|p| **p < 0.0).count(),
        }
    }

    /// Annualized Sharpe of the per-period mean minus `rf` (dollars per
    /// period, 0 by default); None without spread or annualization factor.
    pub(crate) fn sharpe(&self, rf: f64, pp_year: Option<f64>) -> Option<f64> {
        if self.sd > 0.0 {
            pp_year.map(|pp| (self.mean - rf) / self.sd * pp.sqrt())
        } else {
            None
        }
    }

    pub(crate) fn recovery(&self) -> Option<f64> {
        if self.max_dd < 0.0 {
            Some(self.total / self.max_dd.abs())
        } else {
            None
        }
    }

    pub(crate) fn profit_factor(&self) -> Option<f64> {
        if self.neg < 0.0 {
            Some(self.pos / self.neg.abs())
        } else {
            None
        }
    }

    // Consumed by `economics`; ledger series keep these for step 7 keys.
    pub(crate) fn win_rate(&self) -> Option<f64> {
        let nz = self.n_pos + self.n_neg;
        if nz > 0 {
            Some(self.n_pos as f64 / nz as f64)
        } else {
            None
        }
    }

    pub(crate) fn payoff_ratio(&self) -> Option<f64> {
        if self.n_pos > 0 && self.n_neg > 0 {
            Some((self.pos / self.n_pos as f64) / (self.neg / self.n_neg as f64).abs())
        } else {
            None
        }
    }
}

pub(crate) fn num(x: f64) -> Value {
    Value::Num(json::ratio_text(x))
}

pub(crate) fn opt_num(o: Option<f64>) -> Value {
    o.map_or(Value::Null, num)
}

/// The K-invariant metric object over one leg: the shared render of
/// `Ledger` for ledger targets that disclose periods_per_year.
pub(crate) fn metrics_value(m: &Ledger, pp_year: Option<f64>) -> Value {
    Value::Obj(vec![
        ("pnl".to_string(), num(m.total)),
        ("max_drawdown_usd".to_string(), num(m.max_dd)),
        (
            "sharpe_annualized".to_string(),
            opt_num(m.sharpe(0.0, pp_year)),
        ),
        ("periods_per_year".to_string(), opt_num(pp_year)),
        ("recovery".to_string(), opt_num(m.recovery())),
        ("profit_factor".to_string(), opt_num(m.profit_factor())),
        ("periods".to_string(), Value::Num(m.n.to_string())),
    ])
}

/// Declared-K percent disclosure: levels are cumulated % of K, never
/// CAGR; K is constant and never compounded.
pub(crate) fn levels(
    kind: &str,
    k: f64,
    m: &Ledger,
    pp_year: Option<f64>,
    extra: Vec<(String, Value)>,
) -> Value {
    let (ann_return, ann_vol) = match pp_year {
        Some(pp) if k > 0.0 => (Some(m.mean / k * pp), Some(m.sd * pp.sqrt() / k)),
        _ => (None, None),
    };
    let mut obj = vec![
        ("kind".to_string(), Value::Str(kind.to_string())),
        (
            "k".to_string(),
            Value::Num(if k == k.round() {
                (k as i64).to_string()
            } else {
                json::ratio_text(k)
            }),
        ),
        (
            "return_annualized".to_string(),
            ann_return.map_or(Value::Null, num),
        ),
        (
            "volatility_annualized".to_string(),
            ann_vol.map_or(Value::Null, num),
        ),
        (
            "cum_ratio".to_string(),
            if k > 0.0 {
                num(m.total / k)
            } else {
                Value::Null
            },
        ),
    ];
    obj.extend(extra);
    Value::Obj(obj)
}
