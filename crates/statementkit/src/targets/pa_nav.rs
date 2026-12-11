//! The `Allocation by …` NAV column reader, shared by `nav-series`
//! (points) and `twr` (period anchors): the exact column nav-series
//! points read. Rows harvest per file, fold into account-keyed maps
//! at file end; the first printed point of a period wins (the two
//! allocation sections repeat it) beside the file's `Key Statistics`
//! opening anchor. Moved verbatim from nav-series.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::target::RowRef;

pub(crate) const PA_NAV_TITLES: [&str; 2] = [
    "Allocation by Asset Class",
    "Allocation by Financial Instrument",
];
pub(crate) type Period = (String, String);
type PointRow = (Dec, Option<Dec>);

#[derive(Default)]
pub(crate) struct AllocNav {
    file_navs: Vec<(Period, Dec)>,
    pub bad: usize,
    pub by_acct: BTreeMap<Option<String>, BTreeMap<Period, PointRow>>,
}

impl AllocNav {
    pub fn begin_file(&mut self) {
        self.file_navs.clear();
    }

    /// True when the row is an allocation row (consumed).
    pub fn row(&mut self, row: &RowRef) -> bool {
        if !PA_NAV_TITLES.contains(&row.title) {
            return false;
        }
        if let Some((from, to, _)) = dates::series_date(row.cell("Date").unwrap_or("").trim()) {
            if let Some(raw) = row.cell("NAV").filter(|s| !s.is_empty()) {
                match Dec::parse(raw) {
                    Ok(v) => self.file_navs.push(((from, to), v)),
                    Err(_) => self.bad += 1,
                }
            }
        }
        true
    }

    /// Account fold at file end; `anchor` is the file's
    /// `BeginningNAV`. Returns this file's drained rows.
    pub fn fold(&mut self, acct: Option<String>, anchor: Option<Dec>) -> Vec<(Period, Dec)> {
        let drained = std::mem::take(&mut self.file_navs);
        for ((from, to), nav) in drained.iter() {
            self.by_acct
                .entry(acct.clone())
                .or_default()
                .entry((from.clone(), to.clone()))
                .or_insert((*nav, anchor));
        }
        drained
    }
}

/// A `Key Statistics` row's opening NAV anchor.
pub(crate) fn ks_beginning_nav(row: &RowRef) -> Option<Dec> {
    row.cell("BeginningNAV")
        .filter(|s| !s.is_empty())
        .and_then(|s| Dec::parse(s).ok())
}
