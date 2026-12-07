//! Per-record `account` stamping on nav-series/twr/attribution: the
//! key appears (first in each record) only when the session spans
//! accounts, and carries the unit's primary account id.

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
