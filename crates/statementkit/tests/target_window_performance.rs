//! `window-performance` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["window-performance"]).expect("target exists");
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

const WIN: [&str; 2] = ["pa_meta_m1.csv", "pa_window_m1.csv"];

#[test]
fn windows_unfold_long_with_parsed_grammar() {
    let report = report_files(&WIN, 7);
    assert!(
        report.contains(
            "{\"dimension\":\"region\",\"name\":\"Europe\",\"window\":\"mtd\",\
             \"pnl\":2000,\"return_pct\":0.33}"
        ),
        "{report}"
    );
    // 3 names x 6 windows + 2 sectors x 6 windows
    assert_eq!(report.matches("\"window\"").count(), 30, "{report}");
}

#[test]
fn year_windows_slug_to_1y_and_3y() {
    let report = report_files(&WIN, 7);
    assert!(report.contains("\"window\":\"1y\""), "{report}");
    assert!(report.contains("\"window\":\"3y\""), "{report}");
    assert!(!report.contains("\"window\":\"1year\""), "{report}");
}

#[test]
fn allocation_table_skipped_totals_excluded_poison_counted() {
    let report = report_files(&WIN, 7);
    // the allocation table never masquerades as a gain: no 600000 pnl
    assert!(!report.contains("\"pnl\":600000"), "{report}");
    assert!(
        report.contains("allocation-table rows skipped (NAV/share levels, not period gains): 4"),
        "{report}"
    );
    assert!(
        report.contains("Total subtotal rows excluded: 1"),
        "{report}"
    );
    // Europe 3y prints N/A for both cells: null pair, one bad row
    assert!(
        report.contains("\"window\":\"3y\",\"pnl\":null,\"return_pct\":null"),
        "{report}"
    );
    assert!(
        report.contains("rows with non-numeric cells: 1"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["window-performance"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&WIN, 3);
    let b = report_files(&WIN, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&WIN, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/window_performance.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"window-performance\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
