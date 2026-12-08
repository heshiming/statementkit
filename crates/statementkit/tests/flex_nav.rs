//! XML-leg NAV chain: statements name a period kind (`YEAR`) or carry
//! equal endpoints (daily AF), the dates ride `Period From`/`Period
//! To` meta, and the header arrives under the raw `ChangeInNAV` tag.

use statementkit::Session;

fn report(fx: &str) -> String {
    let mut s = Session::open(&["nav-series", "attribution"]).expect("targets exist");
    let path = format!("{}/../../tests/fixtures/{fx}", env!("CARGO_MANIFEST_DIR"));
    s.feed(&std::fs::read(path).expect("fixture missing"));
    s.end_file();
    s.report_text()
}

#[test]
fn xml_year_statement_is_a_range_record() {
    let got = report("flex_sample.xml");
    assert!(
        got.contains(
            "\"period\":\"2024-01-01 - 2024-12-31\",\"period_from\":\"2024-01-01\",\"period_to\":\"2024-12-31\",\"frequency\":\"annual\""
        ),
        "{got}"
    );
}

#[test]
fn xml_daily_statement_is_a_day_record() {
    // flex_full unit: fromDate == toDate
    let got = report("flex_full.xml");
    assert!(
        got.contains("\"frequency\":\"daily\",\"opening_nav\"")
            || got.contains(
                "\"period_from\":\"2024-01-03\",\"period_to\":\"2024-01-03\",\"frequency\":\"daily\""
            ),
        "{got}"
    );
    // single account: unstamped, byte-identical shape
    assert!(!got.contains("\"account\":"), "{got}");
}

#[test]
fn xml_records_resolve_without_bad_period_notes() {
    let got = report("flex_full.xml");
    assert!(
        !got.contains("unparsable statement Period"),
        "meta dates must resolve the period: {got}"
    );
}
