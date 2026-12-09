//! `perf-attribution`: Brinson attribution vs a named benchmark (D12)
//! from the `Performance Attribution vs. <label>` sections.
//!
//! The benchmark label is embedded in the section title (prefix match,
//! D8) and emitted as fragment data, never as an object key. The
//! section prints two SubSection table grammars selected by the
//! `SubSection` cell: `Contribution To Return`
//! (`AccountContributionToReturn` / `BM_ContributionToReturn` /
//! `ContributionToReturnDifference`) and `Attribution Effect`
//! (`Allocation` [+ `Interaction` when printed] / `Selection` /
//! `Total`). Columns are resolved by header name, percent-point
//! columns echo verbatim under `_pct` keys, `Total` sector rows are
//! excluded and counted. Each record carries its own `benchmark` so
//! multi-benchmark exports stay attributable; the fragment-level
//! `benchmark` shows the first label.

use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const TITLE_PREFIX: &str = "Performance Attribution vs. ";

fn col_of(fields: &[String], tokens: &[&str]) -> Option<String> {
    fields
        .iter()
        .find(|f| {
            let lower = f.to_ascii_lowercase();
            tokens.iter().all(|t| lower.contains(t))
        })
        .cloned()
}

fn value(row: &RowRef, col: Option<&String>, bad: &mut bool) -> Option<Dec> {
    let text = col.and_then(|c| row.cell(c)).unwrap_or("").trim();
    if text.is_empty() {
        return None;
    }
    match Dec::parse(text) {
        Ok(d) => Some(d),
        Err(_) => {
            *bad = true;
            None
        }
    }
}

#[derive(Default)]
struct Section {
    benchmark: String,
    contributions: Vec<Value>,
    effects: Vec<Value>,
}

#[derive(Default)]
pub struct PerfAttribution {
    stamp: AcctStamp,
    accts_c: Vec<Option<String>>,
    accts_e: Vec<Option<String>>,
    sections: Vec<Section>,
    totals_excluded: usize,
    bad_cells: usize,
}

impl PerfAttribution {
    pub fn new() -> Self {
        Self::default()
    }

    fn section_for(&mut self, label: &str) -> &mut Section {
        if self.sections.last().map(|s| s.benchmark.as_str()) != Some(label) {
            self.sections.push(Section {
                benchmark: label.to_string(),
                contributions: Vec::new(),
                effects: Vec::new(),
            });
        }
        self.sections.last_mut().expect("just pushed or present")
    }
}

impl Target for PerfAttribution {
    fn name(&self) -> &'static str {
        "perf-attribution"
    }

    fn on_row(&mut self, row: &RowRef) {
        let Some(benchmark) = row.title.strip_prefix(TITLE_PREFIX) else {
            return;
        };
        let subsection = row.cell("SubSection").unwrap_or("").trim().to_string();
        let sector = row.cell("Sector").unwrap_or("").trim().to_string();
        if sector.is_empty() {
            return;
        }
        if sector.eq_ignore_ascii_case("total") || sector.eq_ignore_ascii_case("totals") {
            self.totals_excluded += 1;
            return;
        }
        let mut bad = false;
        let benchmark_val = Value::Str(benchmark.to_string());
        if subsection == "Contribution To Return" {
            let account = col_of(row.fields, &["account", "contribution"]);
            let bm = col_of(row.fields, &["bm", "contribution"])
                .or_else(|| col_of(row.fields, &["benchmark", "contribution"]));
            let diff = col_of(row.fields, &["difference"]);
            let mut rec = vec![
                pair("benchmark", benchmark_val),
                pair("sector", Value::Str(sector)),
            ];
            rec.push(pair(
                "account_contribution_pct",
                opt_num(value(row, account.as_ref(), &mut bad)),
            ));
            rec.push(pair(
                "benchmark_contribution_pct",
                opt_num(value(row, bm.as_ref(), &mut bad)),
            ));
            rec.push(pair(
                "difference_pct",
                opt_num(value(row, diff.as_ref(), &mut bad)),
            ));
            self.section_for(benchmark)
                .contributions
                .push(Value::Obj(rec));
        } else if subsection == "Attribution Effect" {
            let alloc = col_of(row.fields, &["allocation"]);
            let inter = col_of(row.fields, &["interaction"]);
            let selection = col_of(row.fields, &["selection"]);
            let total = col_of(row.fields, &["total"]);
            let mut rec = vec![
                pair("benchmark", benchmark_val),
                pair("sector", Value::Str(sector)),
                pair(
                    "allocation_effect_pct",
                    opt_num(value(row, alloc.as_ref(), &mut bad)),
                ),
            ];
            if let Some(col) = inter.as_ref() {
                rec.push(pair(
                    "interaction_effect_pct",
                    opt_num(value(row, Some(col), &mut bad)),
                ));
            }
            rec.push(pair(
                "selection_effect_pct",
                opt_num(value(row, selection.as_ref(), &mut bad)),
            ));
            rec.push(pair(
                "total_effect_pct",
                opt_num(value(row, total.as_ref(), &mut bad)),
            ));
            self.section_for(benchmark).effects.push(Value::Obj(rec));
        }
        self.bad_cells += usize::from(bad);
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_file_end(&mut self) {
        let cur = self.stamp.current();
        let cc: usize = self.sections.iter().map(|s| s.contributions.len()).sum();
        let ee: usize = self.sections.iter().map(|s| s.effects.len()).sum();
        while self.accts_c.len() < cc {
            self.accts_c.push(cur.clone());
        }
        while self.accts_e.len() < ee {
            self.accts_e.push(cur.clone());
        }
    }

    fn report(&self) -> Value {
        let first = self.sections.first().map(|s| s.benchmark.clone());
        let mut contributions = Vec::new();
        let mut effects = Vec::new();
        for s in &self.sections {
            contributions.extend(s.contributions.iter().cloned());
            effects.extend(s.effects.iter().cloned());
        }
        let mut notes = Vec::new();
        if self.sections.len() > 1 {
            notes.push(format!(
                "attribution sections vs {} benchmarks; every record carries its benchmark",
                self.sections.len()
            ));
        }
        if self.totals_excluded > 0 {
            notes.push(format!(
                "Total subtotal rows excluded: {}",
                self.totals_excluded
            ));
        }
        if self.bad_cells > 0 {
            notes.push(format!("rows with non-numeric cells: {}", self.bad_cells));
        }
        Value::Obj(vec![
            pair("benchmark", first.map(Value::Str).unwrap_or(Value::Null)),
            pair(
                "contributions",
                Value::Arr(self.stamp.render(&contributions, &self.accts_c)),
            ),
            pair(
                "effects",
                Value::Arr(self.stamp.render(&effects, &self.accts_e)),
            ),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
