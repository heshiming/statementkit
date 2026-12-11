//! Portfolio-analysis family: detection, MetaInfo harvest, pamap
//! projection and the contamination contract (legacy targets see
//! only the projected D4 trio).

use statementkit::session::Session;

fn feed_all(targets: &[&str], chunk: usize) -> Session {
    let path = format!(
        "{}/../../tests/fixtures/pa_meta_m1.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(path).expect("fixture missing");
    let mut s = Session::open(targets).expect("targets exist");
    for part in bytes.chunks(chunk.max(1)) {
        s.feed(part);
    }
    s.end_file();
    s
}

fn report(chunk: usize) -> String {
    feed_all(&["nav-series", "twr", "interest", "dividends"], chunk).report_text()
}

#[test]
fn detection_and_meta_harvest() {
    let s = feed_all(&[], 4096);
    let f = &s.files()[0];
    assert_eq!(f.sections.len(), 6);
    assert_eq!(f.meta_rows, 2);
    assert_eq!(f.other_rows, 0);
    assert_eq!(f.data_rows, 12);
    let got = s.report_text();
    assert!(
        got.contains(
            "{\"index\":0,\"format\":\"ibkr-portfolio-csv\",\"accounts\":\
             [\"AAA0000001\"],\
             \"from\":\"2026-01-01\",\"to\":\"2026-12-15\",\"period\":null,\
             \"when_generated\":null,\"currency\":\"USD\",\"consolidated\":true}"
        ),
        "{got}"
    );
    assert!(
        got.contains("{\"index\":0,\"format\":\"ibkr-portfolio-csv\",\"bytes\""),
        "{got}"
    );
}

#[test]
fn pamap_projection_visible_in_summaries() {
    let s = feed_all(&[], usize::MAX);
    let titles: Vec<&str> = s.files()[0]
        .sections
        .iter()
        .map(|x| x.title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "Introduction",
            "Key Statistics",
            "Breakdown of Accounts",
            "Deposits & Withdrawals",
            "Interest",
            "Dividends",
        ]
    );
    let div = s.files()[0]
        .sections
        .iter()
        .find(|x| x.title == "Dividends")
        .expect("dividends section");
    assert_eq!(
        div.fields,
        [
            "Pay Date",
            "Ex Date",
            "Account",
            "Symbol",
            "Note",
            "Quantity",
            "DividendPerShare",
            "Amount",
        ]
    );
}

#[test]
fn projected_rows_reach_the_existing_targets() {
    let got = report(13);
    // Interest Details rows: no Currency column, compact dates.
    assert!(got.contains("123.45"), "{got}");
    assert!(got.contains("-45.1"), "{got}");
    // Dividends rows: Amount lands (month unknown until S6+ targets).
    assert!(got.contains("400"), "{got}");
}

#[test]
fn pa_file_without_a_nav_column_leaves_series_targets_empty() {
    // The emptiness contract now means "nothing printed": nav-series
    // renders points only where an `Allocation by …` NAV column
    // prints and twr records only where a series row or NAV column
    // prints (this fixture has neither).
    let got = report(31);
    assert_eq!(got.match_indices("\"records\":[]").count(), 2, "{got}");
    assert!(got.contains("\"chain\":null"), "{got}");
    assert!(!got.contains("opening_nav"), "{got}");
}

#[test]
fn chunk_invariance() {
    let want = report(usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report(size), want, "chunk size {size}");
    }
}

#[test]
fn activity_files_never_refine() {
    let path = format!(
        "{}/../../tests/fixtures/daily_sample.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut s = Session::open(&[]).expect("session");
    s.feed(&std::fs::read(path).expect("fixture missing"));
    s.end_file();
    let got = s.report_text();
    assert!(got.contains("\"ibkr-stmt-csv\""), "{got}");
    assert!(!got.contains("ibkr-portfolio-csv"), "{got}");
    assert!(!got.contains("currency"), "{got}");
}
