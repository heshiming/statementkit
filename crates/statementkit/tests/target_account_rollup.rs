//! `account-rollup` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["account-rollup"]).expect("target exists");
    for name in names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

fn fixture(name: &str) -> String {
    format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

const BOTH: [&str; 2] = ["pa_meta_m1.csv", "pa_roll_m1.csv"];

#[test]
fn entity_echoed_once_and_records_verbatim() {
    let report = report_files(&BOTH, 7);
    assert!(
        report.contains("\"entity\":\"Acme Capital LLC\""),
        "{report}"
    );
    // signs verbatim: the export's negative withdrawals and fees stay negative
    assert!(
        report.contains(
            "\"account\":\"AAA0000003\",\"opening_nav\":250000,\"closing_nav\":0,\
             \"return_pct\":-100,\"deposits\":0,\"withdrawals\":-250000,\
             \"dividends\":-30000,\"interest\":-500,\"fees\":-200,\"flows_net\":-250000"
        ),
        "{report}"
    );
}

#[test]
fn flows_net_is_derived() {
    let report = report_files(&BOTH, 7);
    // 150000 + 0 (zero-flow account keeps a derived zero, not null)
    assert!(report.contains("\"flows_net\":150000"), "{report}");
    // 60000 + -10000
    assert!(report.contains("\"flows_net\":50000"), "{report}");
}

#[test]
fn absurd_returns_are_echoed_not_repaired() {
    let report = report_files(&BOTH, 7);
    assert!(report.contains("\"return_pct\":1234567.89"), "{report}");
    assert!(
        report.contains("records with zero Beginning NAV: 1"),
        "{report}"
    );
    assert!(
        report.contains("absurd returns are echoed, not repaired"),
        "{report}"
    );
}

#[test]
fn total_rows_excluded_from_records_and_meta() {
    let report = report_files(&BOTH, 7);
    assert!(
        report.contains("Total subtotal rows excluded: 1"),
        "{report}"
    );
    // the subtotal label never reaches the meta account set
    assert!(!report.contains("\"Total\""), "{report}");
    assert_eq!(report.matches("\"entity\"").count(), 1, "{report}");
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["account-rollup"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"entity\":null"), "{report}");
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&BOTH, 3);
    let b = report_files(&BOTH, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&BOTH, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/account_rollup.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"account-rollup\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
