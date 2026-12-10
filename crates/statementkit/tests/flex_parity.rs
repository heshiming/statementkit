//! XML/CSV twin parity (plan step 4): the same statement content as a
//! FLEX XML export and as a CSV export must project to the same
//! sections, fields and row counts, and state the same period.

use statementkit::dates::stated_period;
use statementkit::flexmap;
use statementkit::{FileSummary, Session};

fn fixture(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn files_of(data: &[u8]) -> Vec<FileSummary> {
    let mut s = Session::new();
    s.feed(data);
    s.end_file();
    s.files().to_vec()
}

/// XML section names that differ from the CSV twin only by spelling.
fn project(name: &str) -> String {
    match name {
        "Date/Time" => "Data/Time",
        "Comm/Fee" => "Commissions/Fee",
        other => other,
    }
    .to_string()
}

fn meta<'a>(f: &'a FileSummary, key: &str) -> &'a str {
    f.meta
        .iter()
        .find(|e| e.0 == key)
        .map(|e| e.1.as_str())
        .unwrap_or_default()
}

fn section<'a>(f: &'a FileSummary, title: &str) -> Option<&'a statementkit::SectionSummary> {
    f.sections.iter().find(|s| s.title == title)
}

#[test]
fn xml_twin_matches_csv_twin_sections() {
    let csv = files_of(&fixture("activity_sample.csv")).remove(0);
    let xml = files_of(&fixture("flex_sample.xml")).remove(0);

    assert_eq!(meta(&csv, "Account"), meta(&xml, "Account"));
    assert_eq!(
        stated_period(meta(&csv, "Period")),
        stated_period(meta(&xml, "Period")),
        "twin periods must state the same interval"
    );

    for title in [
        "Trades",
        "Change in Combined NAV",
        "Interest",
        "Open Positions",
    ] {
        let c = section(&csv, title).unwrap_or_else(|| panic!("csv lacks {title}"));
        let x = section(&xml, title).unwrap_or_else(|| panic!("xml lacks {title}"));
        let csv_fields: Vec<String> = c.fields.iter().filter(|f| !f.is_empty()).cloned().collect();
        let xml_fields: Vec<String> = x.fields.iter().map(|f| project(f)).collect();
        assert_eq!(csv_fields, xml_fields, "twin fields for {title}");
        assert_eq!(c.rows, x.rows, "twin row counts for {title}");
    }
}

#[test]
fn wide_sections_unfold_sparse_rows_and_empty_templates_are_dropped() {
    let files = files_of(&fixture("flex_multi.xml"));
    assert_eq!(files.len(), 2);
    let f = &files[0];
    let titles: Vec<&str> = f.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, ["Trades", "Interest Accruals", "Cash Report"]);

    let trades = section(f, "Trades").unwrap();
    assert_eq!(trades.rows, 1);
    assert_eq!(
        trades.fields,
        [
            "Date/Time",
            "Currency",
            "Symbol",
            "Buy/Sell",
            "Quantity",
            "Trade Price",
            "Proceeds",
            "Comm/Fee",
            "Realized P/L"
        ]
    );

    let ia = section(f, "Interest Accruals").unwrap();
    assert_eq!(ia.fields, ["Currency", "Field", "Value"]);
    assert_eq!(ia.rows, 3);

    let cash = section(f, "Cash Report").unwrap();
    assert_eq!(
        cash.fields,
        [
            "Currency",
            "Currency Summary",
            "Total",
            "Month to Date",
            "Year to Date",
            "Securities",
            "Commodities"
        ]
    );
    assert_eq!(cash.rows, 1);

    assert_eq!(meta(f, "Period Kind"), "MTD");
    assert_eq!(meta(f, "Period"), "2024-02-01 - 2024-02-29");
    let g = &files[1];
    assert_eq!(meta(g, "Period Kind"), "CUSTOM");
    assert_eq!(g.sections.len(), 1);
}

#[test]
fn flex_stream_vector_fragments_are_in_the_xml_report() {
    let mut s = Session::open(&["trades"]).unwrap_or_else(|_| panic!("open trades"));
    s.feed(&fixture("flex_sample.xml"));
    s.end_file();
    let report = s.report_text();
    for frag in ["\"trades\":{", "\"blocks\":1", "\"fills\":3"] {
        assert!(report.contains(frag), "missing fragment: {frag}\n{report}");
    }
}

/// Every twin element/attribute name must be in the frozen tables —
/// fallback (Title-Cased drift) names must not appear in twin reports.
#[test]
fn twins_use_only_frozen_vocabulary() {
    let els = [
        "Trades",
        "Trade",
        "ChangeInNAV",
        "Interest",
        "InterestAccruals",
        "CorporateActions",
        "CashReport",
        "CashReportCurrency",
        "OpenPositions",
        "OpenPosition",
    ];
    for el in els {
        assert!(flexmap::known_section(el), "unmapped element {el}");
    }
    let attrs = [
        "accountId",
        "currency",
        "fromDate",
        "toDate",
        "period",
        "whenGenerated",
        "buySell",
        "symbol",
        "qty",
        "tradePrice",
        "proceeds",
        "ibCommission",
        "fifoPnlRealized",
        "tradeDate",
        "time",
        "total",
        "interest",
        "date",
        "description",
        "amount",
        "startingAccrualBalance",
        "endingAccrualBalance",
        "interestAccrued",
        "commissions",
        "commissionsMTD",
        "commissionsYTD",
        "commissionsSec",
        "commissionsCom",
        "markPrice",
        "positionValue",
        "costBasis",
    ];
    for a in attrs {
        assert!(flexmap::known_field(a), "unmapped attribute {a}");
    }
}
