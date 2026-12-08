//! `concentration` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["concentration"]).expect("target exists");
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

const CONC: [&str; 2] = ["pa_meta_m1.csv", "pa_conc_m1.csv"];

#[test]
fn exposure_rows_carry_all_eight_measures() {
    let report = report_files(&CONC, 7);
    assert!(
        report.contains(
            "{\"dimension\":\"exposure\",\"name\":\"Parsed\",\"as_of\":\"2026-03-31\",\
             \"long_amount\":900000,\"long_pct\":90,\"short_amount\":-100000,\
             \"short_pct\":-10,\"gross_amount\":1000000,\"gross_pct\":100,\
             \"net_amount\":800000,\"net_pct\":80}"
        ),
        "{report}"
    );
}

#[test]
fn weight_rows_keep_percents_and_null_amounts() {
    let report = report_files(&CONC, 7);
    assert!(
        report.contains(
            "{\"dimension\":\"asset_class\",\"name\":\"Equities\",\"as_of\":\"2026-03-31\",\
             \"long_amount\":null,\"long_pct\":55,\"short_amount\":null,\"short_pct\":0,\
             \"gross_amount\":null,\"gross_pct\":null,\"net_amount\":null,\"net_pct\":null}"
        ),
        "{report}"
    );
}

#[test]
fn totals_excluded_unknown_slugged_poison_counted() {
    let report = report_files(&CONC, 7);
    assert!(!report.contains("\"name\":\"Total\""), "{report}");
    assert!(
        report.contains("Total subtotal rows excluded: 1"),
        "{report}"
    );
    assert!(
        report.contains("echoed under slugs: clean_energy_themes"),
        "{report}"
    );
    assert!(
        report.contains("rows with non-numeric cells: 1"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["concentration"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&CONC, 3);
    let b = report_files(&CONC, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&CONC, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/concentration.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"concentration\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
