//! `perf-attribution` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["perf-attribution"]).expect("target exists");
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

const ATTR: [&str; 2] = ["pa_meta_m1.csv", "pa_attrib_m1.csv"];

#[test]
fn contribution_rows_key_both_sides_and_difference() {
    let report = report_files(&ATTR, 7);
    assert!(report.contains("\"benchmark\":\"ACME INDEX\""), "{report}");
    assert!(
        report.contains(
            "{\"benchmark\":\"ACME INDEX\",\"sector\":\"Financials\",\"account_contribution_pct\":1.2,\
             \"benchmark_contribution_pct\":0.8,\"difference_pct\":0.4}"
        ),
        "{report}"
    );
}

#[test]
fn brinson_effects_echo_and_interaction_only_when_printed() {
    let report = report_files(&ATTR, 7);
    assert!(
        report.contains(
            "{\"benchmark\":\"ACME INDEX\",\"sector\":\"Financials\",\
             \"allocation_effect_pct\":0.3,\"selection_effect_pct\":0.9,\"total_effect_pct\":1.2}"
        ),
        "{report}"
    );
    // the interaction key exists only for the benchmark that prints it
    assert!(
        report.contains("\"interaction_effect_pct\":0.1"),
        "{report}"
    );
    assert_eq!(
        report.matches("interaction_effect_pct").count(),
        1,
        "{report}"
    );
}

#[test]
fn totals_excluded_poison_null_multi_benchmark_noted() {
    let report = report_files(&ATTR, 7);
    assert!(!report.contains("\"sector\":\"Total\""), "{report}");
    assert!(
        report.contains("Total subtotal rows excluded: 2"),
        "{report}"
    );
    assert!(
        report.contains("\"allocation_effect_pct\":-0.2,\"selection_effect_pct\":null"),
        "{report}"
    );
    assert!(
        report.contains("attribution sections vs 2 benchmarks; every record carries its benchmark"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["perf-attribution"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"contributions\":[]"), "{report}");
    assert!(report.contains("\"benchmark\":null"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&ATTR, 3);
    let b = report_files(&ATTR, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&ATTR, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/perf_attribution.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"perf-attribution\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
