//! `return-series` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["return-series"]).expect("target exists");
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

const SERIES: [&str; 1] = ["pa_series_m1.csv"];

#[test]
fn month_labels_become_period_bounds() {
    let report = report_files(&SERIES, 7);
    assert!(report.contains("\"frequency\":\"monthly\""), "{report}");
    assert!(
        report.contains("\"period_from\":\"2026-01-01\",\"period_to\":\"2026-01-31\""),
        "{report}"
    );
    // Feb 2026 ends on the 28th: bounds are calendar-derived
    assert!(
        report.contains("\"period_from\":\"2026-02-01\",\"period_to\":\"2026-02-28\""),
        "{report}"
    );
}

#[test]
fn consolidated_and_benchmarks_stay_separate() {
    let report = report_files(&SERIES, 7);
    // the portfolio return is the record's own, not a benchmark entry
    assert!(
        report.contains(
            "\"return_pct\":1.5,\"benchmarks\":[{\"name\":\"ACME INDEX\",\"return_pct\":1.1}"
        ),
        "{report}"
    );
    assert!(!report.contains("\"name\":\"Consolidated\""), "{report}");
}

#[test]
fn drifted_names_are_echoed_and_counted() {
    let report = report_files(&SERIES, 7);
    // the column that renames mid-series keeps each row's stated name
    assert!(
        report.contains("{\"name\":\"ACME ALTERNATIVES\",\"return_pct\":0.4}"),
        "{report}"
    );
    assert!(
        report.contains("{\"name\":\"ACME BLENDED 60/40\",\"return_pct\":0.8}"),
        "{report}"
    );
    assert!(
        report.contains("differ from the column's first name: 3"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["return-series"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"frequency\":\"unknown\""), "{report}");
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&SERIES, 3);
    let b = report_files(&SERIES, 4096);
    assert_eq!(a, b);
}

const DAILY: [&str; 1] = ["pa_daily_m1.csv"];

#[test]
fn daily_rows_become_day_records() {
    let report = report_files(&DAILY, 7);
    assert!(report.contains("\"frequency\":\"daily\""), "{report}");
    assert!(
        report.contains(
            "\"period_from\":\"2026-01-19\",\"period_to\":\"2026-01-19\",\
             \"return_pct\":0.02,\"benchmarks\":[{\"name\":\"SPX\",\"return_pct\":0}]"
        ),
        "{report}"
    );
    // the account column is the record's own return, never a benchmark
    assert!(!report.contains("\"name\":\"U1000001\""), "{report}");
    // a daily file must leave no label rejects and no name drift
    assert!(!report.contains("unparsed"), "{report}");
    assert!(
        !report.contains("differ from the column's first name"),
        "{report}"
    );
    assert_eq!(report, report_files(&DAILY, 4096));
}

#[test]
fn mixed_labels_are_irregular() {
    let unit = [
        "Introduction,Header,Name,Account",
        "Introduction,Data,Acme Member One,U1000001",
        "Time Period Benchmark Comparison,Header,Date,BM1,BM1Return,U1000001,U1000001Return",
        "Time Period Benchmark Comparison,Data,Jan 2026,SPX,0.8,U1000001,0.5",
        "Time Period Benchmark Comparison,Data,01/20/26,SPX,0.25,U1000001,0.4",
    ]
    .join("\n");
    let mut s = Session::open(&["return-series"]).expect("target exists");
    s.feed(unit.as_bytes());
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"frequency\":\"irregular\""), "{report}");
    assert!(
        report.contains("\"period_from\":\"2026-01-01\",\"period_to\":\"2026-01-31\""),
        "{report}"
    );
    assert!(
        report.contains("\"period_from\":\"2026-01-20\",\"period_to\":\"2026-01-20\""),
        "{report}"
    );
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&SERIES, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/return_series.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":1,\"targets\":{\"return-series\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
