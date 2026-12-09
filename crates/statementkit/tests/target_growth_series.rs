//! `growth-series` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["growth-series"]).expect("target exists");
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
fn levels_are_base_100_from_stated_percents() {
    let report = report_files(&SERIES, 7);
    assert!(report.contains("\"frequency\":\"monthly\""), "{report}");
    // Jan: 100 + 1.5 stated cumulative percent
    assert!(
        report.contains("\"vami\":101.5,\"benchmarks\":[{\"name\":\"ACME INDEX\",\"level\":101.1}"),
        "{report}"
    );
    // Feb cumulative 1.1955 -> 101.1955, exact decimal text
    assert!(report.contains("\"vami\":101.1955"), "{report}");
}

#[test]
fn vami_stays_out_of_the_benchmark_list() {
    let report = report_files(&SERIES, 7);
    assert!(!report.contains("\"name\":\"Consolidated\""), "{report}");
    // every record carries exactly one vami key
    assert_eq!(report.matches("\"vami\"").count(), 6, "{report}");
}

#[test]
fn drifted_names_are_echoed_and_counted() {
    let report = report_files(&SERIES, 7);
    assert!(
        report.contains("{\"name\":\"ACME ALTERNATIVES\",\"level\":102.515805504}"),
        "{report}"
    );
    assert!(
        report.contains("differ from the column's first name: 3"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["growth-series"]).expect("target exists");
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

#[test]
fn daily_rows_become_day_levels() {
    let report = report_files(&["pa_daily_m1.csv"], 7);
    assert!(report.contains("\"frequency\":\"daily\""), "{report}");
    assert!(
        report.contains(
            "\"period_from\":\"2026-01-20\",\"period_to\":\"2026-01-20\",\
             \"vami\":100.5201,\"benchmarks\":[{\"name\":\"SPX\",\"level\":100.8}]"
        ),
        "{report}"
    );
    // the curve's last day keeps the account VAMI and the BM level
    assert!(
        report.contains(
            "\"period_from\":\"2026-01-26\",\"period_to\":\"2026-01-26\",\
             \"vami\":100.418175,\"benchmarks\":[{\"name\":\"SPX\",\"level\":100.748617}]"
        ),
        "{report}"
    );
    assert!(!report.contains("\"name\":\"U1000001\""), "{report}");
    assert!(!report.contains("unparsed"), "{report}");
    assert_eq!(report, report_files(&["pa_daily_m1.csv"], 4096));
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&SERIES, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/growth_series.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":1,\"targets\":{\"growth-series\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
