//! Session `meta` block tests: per-unit accounts, period bounds,
//! period kind and generation time, plus the session account union.

use statementkit::Session;

fn report(fixture_names: &[&str], targets: &[&str]) -> String {
    let mut s = Session::open(targets).expect("targets exist");
    for name in fixture_names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        s.feed(&std::fs::read(path).expect("fixture missing"));
        s.end_file();
    }
    s.report_text()
}

fn meta(report: &str) -> &str {
    let start = report.find("\"meta\":{").expect("meta block");
    &report[start + 7..report.len() - 1]
}

#[test]
fn csv_and_xml_meta_is_pinned() {
    let got = report(
        &["daily_sample.csv", "flex_sample.xml"],
        &["nav-series", "twr"],
    );
    let want = "{\"files\":[{\"index\":0,\"format\":\"ibkr-stmt-csv\",\"accounts\":[\"AAA0000001\"],\"from\":\"2026-09-08\",\"to\":\"2026-09-08\",\"period\":null,\"when_generated\":\"September 9, 2026, 06:12:33 EST\"},{\"index\":1,\"format\":\"ibkr-flex-xml\",\"accounts\":[\"AAA0000001\"],\"from\":\"2024-01-01\",\"to\":\"2024-12-31\",\"period\":\"YEAR\",\"when_generated\":\"2025-01-05, 00:01:02\"}],\"accounts\":[\"AAA0000001\"],\"sources\":[{\"index\":0,\"format\":\"ibkr-stmt-csv\",\"bytes\":1260,\"units\":1,\"sections\":4,\"rows\":16,\"bad_rows\":0},{\"index\":1,\"format\":\"ibkr-flex-xml\",\"bytes\":1543,\"units\":1,\"sections\":4,\"rows\":10,\"bad_rows\":0}]}";
    assert_eq!(meta(&got), want, "{got}");
}

#[test]
fn account_information_members_are_accounts() {
    // "U90000001 (Custom Consolidated)" and "Accounts Included"
    // contribute bare ids.
    let got = report(&["act_m1.csv"], &[]);
    assert!(
        got.contains("\"accounts\":[\"U90000001\",\"U90000001-D\"],\"from\":\"2026-01-01\""),
        "{got}"
    );
    let got = report(&["daily_sample.csv", "family_m1.csv"], &[]);
    assert!(
        got.contains(
            "{\"index\":1,\"format\":\"ibkr-stmt-csv\",\"accounts\":[\"AAA0000001\",\"U10000025\"]"
        ),
        "{got}"
    );
    assert!(
        got.contains("\"accounts\":[\"AAA0000001\",\"U10000025\"],\"sources\":["),
        "{got}"
    );
}

#[test]
fn xml_unit_per_statement_block_with_kind() {
    let got = report(&["flex_multi.xml"], &[]);
    assert!(
        got.contains(
            "{\"index\":0,\"format\":\"ibkr-flex-xml\",\"accounts\":[\"U1\"],\"from\":\"2024-02-01\",\"to\":\"2024-02-29\",\"period\":\"MTD\""
        ),
        "{got}"
    );
    assert!(
        got.contains(
            "{\"index\":1,\"format\":\"ibkr-flex-xml\",\"accounts\":[\"U2\"],\"from\":\"2024-03-01\",\"to\":\"2024-03-15\",\"period\":\"CUSTOM\""
        ),
        "{got}"
    );
    assert!(
        got.contains("\"accounts\":[\"U1\",\"U2\"],\"sources\":["),
        "{got}"
    );
}

#[test]
fn xml_file_is_one_source_covering_all_its_units() {
    // flex_multi.xml holds two statement blocks in one file.
    let mut s = Session::new();
    let path = format!(
        "{}/../../tests/fixtures/flex_multi.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).expect("fixture missing");
    let size = bytes.len();
    s.feed(&bytes);
    s.end_file();
    let got = s.report_text();
    assert!(
        got.contains(&format!(
            "\"sources\":[{{\"index\":0,\"format\":\"ibkr-flex-xml\",\"bytes\":{size},\"units\":2,"
        )),
        "{got}"
    );
}

#[test]
fn absent_meta_is_null_not_empty_string() {
    // activity_sample.csv states no generation time.
    let got = report(&["activity_sample.csv"], &[]);
    assert!(
        got.contains("\"period\":null,\"when_generated\":null}]"),
        "{got}"
    );
}

#[test]
fn bare_feed_without_meta_yields_nulls() {
    let mut s = Session::new();
    s.feed(b"Trades,Header,Symbol\nTrades,Data,ABC\n");
    s.end_file();
    let got = s.report_text();
    assert_eq!(
        meta(&got),
        "{\"files\":[{\"index\":0,\"format\":\"ibkr-stmt-csv\",\"accounts\":[],\"from\":null,\"to\":null,\"period\":null,\"when_generated\":null}],\"accounts\":[],\"sources\":[{\"index\":0,\"format\":\"ibkr-stmt-csv\",\"bytes\":37,\"units\":1,\"sections\":1,\"rows\":1,\"bad_rows\":0}]}"
    );
}

#[test]
fn meta_is_chunk_invariant() {
    let path = format!(
        "{}/../../tests/fixtures/act_m1.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    let data = std::fs::read(path).expect("fixture missing");
    let mut slow = Session::new();
    for b in data.iter() {
        slow.feed(std::slice::from_ref(b));
    }
    slow.end_file();
    assert_eq!(slow.report_text(), report(&["act_m1.csv"], &[]));
}
