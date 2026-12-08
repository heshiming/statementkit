//! `holdings` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["holdings"]).expect("target exists");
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

const HOLD: [&str; 2] = ["pa_meta_m1.csv", "pa_hold_m1.csv"];

#[test]
fn market_value_derives_base_exactly() {
    let report = report_files(&HOLD, 7);
    // GBP 10000 x 1.27 = 12700 (Value prints in the position currency)
    assert!(report.contains("\"market_value\":12700"), "{report}");
    // JPY 3000000 x 0.0064 = 19200, sign kept in quantity not value
    assert!(report.contains("\"market_value\":19200"), "{report}");
    // base rows are untouched by the multiply
    assert!(report.contains("\"market_value\":25000"), "{report}");
}

#[test]
fn as_of_stamped_from_section_meta() {
    let report = report_files(&HOLD, 7);
    assert_eq!(
        report.matches("\"as_of\":\"2026-03-31\"").count(),
        6,
        "{report}"
    );
}

#[test]
fn subtotal_rows_excluded_and_counted() {
    let report = report_files(&HOLD, 7);
    // 6 positions survive; the Total row's 25000 cost cannot masquerade
    assert_eq!(report.matches("\"as_of\"").count(), 6, "{report}");
    assert!(
        report.contains("Total subtotal rows excluded: 1"),
        "{report}"
    );
}

#[test]
fn blanks_and_poison_render_null_and_count() {
    let report = report_files(&HOLD, 7);
    assert!(report.contains("\"quantity\":null"), "{report}");
    assert!(report.contains("\"close_price\":null"), "{report}");
    assert!(
        report.contains("rows with non-numeric cells: 1"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["holdings"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&HOLD, 3);
    let b = report_files(&HOLD, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&HOLD, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/holdings.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"holdings\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
