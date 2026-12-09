//! `concentration`: the `Concentration` section, one record per
//! exposure or weight row.
//!
//! The section prints one `Exposure` table (long/short/gross/net
//! amounts and percents) and one weight table per dimension (long and
//! short weights; amounts are not printed there). The SubSection
//! label maps to the frozen `dimension` slug; unknown future labels
//! slug through with a note. Weight rows carry their two percents and
//! null amounts — never invented zeros. `Total` rows (the vendor
//! prints one per weight table) are excluded and counted. Every
//! record is stamped with the section's `As Of` date.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

const SECTION: &str = "Concentration";

/// Frozen SubSection -> dimension slug map.
const DIMENSIONS: [(&str, &str); 6] = [
    ("Exposure", "exposure"),
    ("Asset Class Allocation", "asset_class"),
    ("Sector Allocation", "sector"),
    ("Region Allocation", "region"),
    ("Country Allocation", "country"),
    ("Financial Instrument Allocation", "instrument"),
];

fn slug(label: &str) -> String {
    label
        .trim()
        .chars()
        .filter(|c| !c.is_ascii_punctuation())
        .map(|c| match c {
            ' ' => '_',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

fn cell_dec(row: &RowRef, col: &str, bad: &mut bool) -> Option<Dec> {
    let text = row.cell(col).unwrap_or("").trim();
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
pub struct Concentration {
    as_of: Option<String>,
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    totals_excluded: usize,
    unknown: Vec<String>,
    bad_cells: usize,
}

impl Concentration {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Target for Concentration {
    fn name(&self) -> &'static str {
        "concentration"
    }

    fn on_section_meta(&mut self, section: &str, key: &str, value: &str) {
        if section == SECTION && self.as_of.is_none() && key == "As Of" {
            self.as_of = dates::stated_to_iso(value).or_else(|| dates::compact_to_iso(value));
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title != SECTION {
            return;
        }
        let sub = row.cell("SubSection").unwrap_or("").trim().to_string();
        if sub.is_empty() {
            return;
        }
        let name = row
            .cells
            .get(1)
            .map(String::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty()
            || name.eq_ignore_ascii_case("total")
            || name.eq_ignore_ascii_case("totals")
        {
            if !name.is_empty() {
                self.totals_excluded += 1;
            }
            return;
        }
        let dimension = match DIMENSIONS.iter().find(|(l, _)| *l == sub) {
            Some((_, d)) => (*d).to_string(),
            None => {
                let d = slug(&sub);
                if !self.unknown.contains(&d) {
                    self.unknown.push(d.clone());
                }
                d
            }
        };
        let mut bad = false;
        let mut fields = vec![
            pair("dimension", Value::Str(dimension)),
            pair("name", Value::Str(name)),
        ];
        if let Some(a) = &self.as_of {
            fields.push(pair("as_of", Value::Str(a.clone())));
        }
        if row.fields.iter().any(|f| f == "LongAmount") {
            for (key, col) in [
                ("long_amount", "LongAmount"),
                ("long_pct", "LongPercent"),
                ("short_amount", "ShortAmount"),
                ("short_pct", "ShortPercent"),
                ("gross_amount", "GrossAmount"),
                ("gross_pct", "GrossPercent"),
                ("net_amount", "NetAmount"),
                ("net_pct", "NetPercent"),
            ] {
                fields.push(pair(key, opt_num(cell_dec(row, col, &mut bad))));
            }
        } else {
            fields.push(pair("long_amount", Value::Null));
            fields.push(pair(
                "long_pct",
                opt_num(cell_dec(row, "LongWeight", &mut bad)),
            ));
            fields.push(pair("short_amount", Value::Null));
            fields.push(pair(
                "short_pct",
                opt_num(cell_dec(row, "ShortWeight", &mut bad)),
            ));
            for key in ["gross_amount", "gross_pct", "net_amount", "net_pct"] {
                fields.push(pair(key, Value::Null));
            }
        }
        self.bad_cells += usize::from(bad);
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
        let mut notes = Vec::new();
        if self.totals_excluded > 0 {
            notes.push(format!(
                "Total subtotal rows excluded: {}",
                self.totals_excluded
            ));
        }
        if !self.unknown.is_empty() {
            notes.push(format!(
                "unmapped subsections echoed under slugs: {}",
                self.unknown.join(", ")
            ));
        }
        if self.bad_cells > 0 {
            notes.push(format!("rows with non-numeric cells: {}", self.bad_cells));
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
