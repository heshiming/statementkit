//! Per-record `account` stamping (the merge keys): the key appears
//! (first in each record) only when the session spans accounts, and
//! carries the unit's primary account id. CSV series targets and the
//! flex weights/leverage/cash-coverage records both follow the rule.

use statementkit::Session;

fn report(fixture_names: &[&str]) -> String {
    let mut s = Session::open(&["nav-series", "twr", "attribution"]).expect("targets exist");
    for name in fixture_names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        s.feed(&std::fs::read(path).expect("fixture missing"));
        s.end_file();
    }
    s.report_text()
}

fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

#[test]
fn single_account_session_stays_unstamped() {
    let got = report(&["daily_sample.csv", "flex_sample.xml"]);
    assert!(!got.contains("\"account\":"), "{got}");
}

#[test]
fn spanning_session_stamps_every_record() {
    let got = report(&["daily_sample.csv", "act_m1.csv"]);
    // one stamped record per target per file, account key first
    assert_eq!(count(&got, "\"records\":[{\"account\":"), 3, "{got}");
    assert_eq!(count(&got, "\"account\":\"AAA0000001\""), 3, "{got}");
    assert_eq!(count(&got, "\"account\":\"U90000001\""), 3, "{got}");
    // the consolidated record belongs to the statement account, not a member
    assert!(!got.contains("\"account\":\"U90000001-D\""), "{got}");
}

#[test]
fn consolidated_single_file_spans_its_members() {
    let got = report(&["act_m1.csv"]);
    assert_eq!(count(&got, "\"account\":\"U90000001\""), 3, "{got}");
}

fn flex_report(targets: &[&str], name: &str) -> String {
    let mut s = Session::open(targets).expect("targets exist");
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    s.feed(&std::fs::read(path).expect("fixture missing"));
    s.end_file();
    s.report_text()
}

#[test]
fn flex_span_stamps_every_snapshot_and_period() {
    let got = flex_report(
        &["weights", "leverage", "cash-coverage"],
        "flex_accounts.xml",
    );
    // two units x three targets, the account key first in every record
    assert_eq!(count(&got, "{\"account\":\"AAA0000007\""), 3, "{got}");
    assert_eq!(count(&got, "{\"account\":\"AAA0000008\""), 3, "{got}");
    // per-currency endingCash is the primary cash figure (owner ruling):
    // coverage 20/100 and 15/75, leverage cash 20 and 15
    assert_eq!(count(&got, "\"coverage\":0.2"), 2, "{got}");
    assert!(!got.contains("\"cash_total\":null"), "{got}");
}

#[test]
fn flex_single_unit_stays_unstamped() {
    let got = flex_report(
        &["weights", "leverage", "cash-coverage"],
        "flex_account_single.xml",
    );
    assert!(!got.contains("\"account\":"), "{got}");
    assert!(got.contains("\"snapshots\":["), "{got}");
}
