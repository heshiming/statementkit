//! `contribution` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["contribution"]).expect("target exists");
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

const CONTRIB: [&str; 2] = ["pa_meta_m1.csv", "pa_contrib_m1.csv"];

#[test]
fn symbol_rows_have_no_side_long_short_rows_do() {
    let report = report_files(&CONTRIB, 7);
    assert_eq!(report.matches("\"symbol\"").count(), 5, "{report}");
    assert_eq!(report.matches("\"side\"").count(), 2, "{report}");
    assert!(report.contains("\"side\":\"Long\""), "{report}");
    assert!(report.contains("\"side\":\"Short\""), "{report}");
}

#[test]
fn open_yes_no_maps_bool_guard_cells_null_counted() {
    let report = report_files(&CONTRIB, 7);
    assert!(report.contains("\"still_open\":true"), "{report}");
    assert!(report.contains("\"still_open\":false"), "{report}");
    // the `< -12.00` vendor guard-cell never enters as a number
    assert!(!report.contains("12.00"), "{report}");
    assert!(report.contains("\"return_pct\":null"), "{report}");
    assert!(report.contains("\"still_open\":null"), "{report}");
    assert!(
        report.contains("rows with non-numeric cells: 1"),
        "{report}"
    );
}

#[test]
fn total_group_subtotals_excluded_counted() {
    let report = report_files(&CONTRIB, 7);
    assert!(
        !report.contains("\"description\":\"Energy subtotal\""),
        "{report}"
    );
    assert!(
        report.contains("Total subtotal rows excluded: 4"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["contribution"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&CONTRIB, 3);
    let b = report_files(&CONTRIB, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&CONTRIB, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/contribution.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"contribution\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
