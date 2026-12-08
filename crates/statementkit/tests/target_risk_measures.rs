//! `risk-measures` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["risk-measures"]).expect("target exists");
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

const RISK: [&str; 2] = ["pa_meta_m1.csv", "pa_risk_m1.csv"];

#[test]
fn scale_moves_are_exact() {
    let report = report_files(&RISK, 7);
    // base-1000 print re-emerges on base 100
    assert!(
        report.contains("\"measure\":\"vami_end\",\"vami_end\":103.043364572"),
        "{report}"
    );
    // percent print enters the ratio key
    assert!(
        report.contains("\"measure\":\"max_drawdown\",\"max_drawdown\":0.0175"),
        "{report}"
    );
}

#[test]
fn ranges_normalize_and_unparsables_count() {
    let report = report_files(&RISK, 7);
    assert!(
        report.contains(
            "\"measure\":\"peak_to_valley_range\",\"peak_to_valley_range\":\
             \"2026-05-31 - 2026-06-30\""
        ),
        "{report}"
    );
    // the unrecovered window prints N/A: null, counted, never invented
    assert!(report.contains("\"recovery_range\":null"), "{report}");
    assert!(report.contains("unparseable value cells: 1"), "{report}");
}

#[test]
fn composites_split_into_count_and_percent() {
    let report = report_files(&RISK, 7);
    assert!(
        report.contains(
            "{\"measure\":\"positive_periods_pct\",\"n_positive_periods\":4,\
             \"positive_periods_pct\":66.666666667"
        ),
        "{report}"
    );
    // the same split applies to benchmark cells
    assert!(
        report.contains("{\"name\":\"ACME INDEX\",\"n_positive_periods\":5"),
        "{report}"
    );
}

#[test]
fn unknown_labels_echo_under_slugs() {
    let report = report_files(&RISK, 7);
    assert!(
        report.contains("{\"measure\":\"skewness\",\"skewness\":0.12"),
        "{report}"
    );
    assert!(report.contains("echoed under slugs: skewness"), "{report}");
}

#[test]
fn relative_table_marks_basis_without_account_value() {
    let report = report_files(&RISK, 7);
    assert!(
        report.contains("{\"measure\":\"correlation\",\"basis\":\"benchmark_relative\""),
        "{report}"
    );
    // only the five relative measures carry basis
    assert_eq!(
        report.matches("\"benchmark_relative\"").count(),
        5,
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["risk-measures"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&RISK, 3);
    let b = report_files(&RISK, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&RISK, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/risk_measures.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"risk-measures\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
