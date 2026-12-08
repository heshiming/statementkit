//! `trade-summary` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["trade-summary"]).expect("target exists");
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

const TSUM: [&str; 2] = ["pa_meta_m1.csv", "pa_tsum_m1.csv"];

#[test]
fn sides_split_by_column_suffix_and_signs_echo() {
    let report = report_files(&TSUM, 7);
    // buys stay negative, sells positive, exactly as printed
    assert!(
        report.contains(
            "\"bought\":{\"quantity\":1000,\"avg_price\":25,\"proceeds\":-25000,\
             \"proceeds_base\":-25000},\"sold\":{\"quantity\":400,\"avg_price\":26.5,\
             \"proceeds\":10600,\"proceeds_base\":10600}"
        ),
        "{report}"
    );
}

#[test]
fn base_proceeds_are_printed_not_computed() {
    let report = report_files(&TSUM, 7);
    // GBP row: base proceeds differ from trade-currency proceeds
    assert!(
        report.contains("\"proceeds\":-60000,\"proceeds_base\":-76200"),
        "{report}"
    );
    assert_eq!(report.matches("\"symbol\"").count(), 4, "{report}");
}

#[test]
fn poison_cell_null_counted() {
    let report = report_files(&TSUM, 7);
    assert!(report.contains("\"avg_price\":null"), "{report}");
    assert!(
        report.contains("rows with non-numeric cells: 1"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["trade-summary"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&TSUM, 3);
    let b = report_files(&TSUM, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&TSUM, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/trade_summary.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"trade-summary\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
