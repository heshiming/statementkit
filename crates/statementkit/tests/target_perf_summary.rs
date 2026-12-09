use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["perf-summary"]).expect("target exists");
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

const BOTH: [&str; 2] = ["pa_meta_m1.csv", "pa_stats_m1.csv"];

#[test]
fn daily_ks_columns_get_their_own_keys() {
    let report = report_files(&["pa_daily_m1.csv"], 7);
    assert!(report.contains("\"frequency\":\"daily\""), "{report}");
    let pcts = "\"return_5day_pct\":0.418175,\"return_10day_pct\":0.418175";
    assert!(report.contains(pcts), "{report}");
    let ranges = "\"return_5day_period\":\"2026-01-20 - 2026-01-26\",\"return_10day_period\":\"2026-01-19 - 2026-01-26\"";
    assert!(report.contains(ranges), "{report}");
    // CumulativeReturn prints blank: null, not a poison count
    assert!(
        report.contains("\"return_cumulative_pct\":null"),
        "{report}"
    );
    assert_eq!(report, report_files(&["pa_daily_m1.csv"], 4096));
    // monthly files never see the keys
    let monthly = report_files(&BOTH, 7);
    assert!(!monthly.contains("return_5day"), "{monthly}");
    assert!(!monthly.contains("return_10day"), "{monthly}");
}

#[test]
fn measure_and_window_rollup() {
    let report = report_files(&BOTH, 7);
    // file-wide measure word echoed once, lowercased
    assert!(report.contains("\"measure\":\"twr\""), "{report}");
    // Jan-Dec analysis windows are annual frequency
    assert!(report.contains("\"frequency\":\"annual\""), "{report}");
    assert!(
        report.contains("\"period_from\":\"2026-01-01\",\"period_to\":\"2026-12-31\""),
        "{report}"
    );
}

#[test]
fn returns_and_dates_normalize() {
    let report = report_files(&BOTH, 7);
    assert!(
        report.contains("\"return_cumulative_pct\":17.5"),
        "{report}"
    );
    // YYYYMM and YYYYMM - YYYYMM date columns normalize to YYYY-MM keys
    assert!(
        report.contains("\"return_1m_period\":\"2026-12\""),
        "{report}"
    );
    assert!(
        report.contains("\"return_3m_period\":\"2026-10 - 2026-12\""),
        "{report}"
    );
    assert!(
        report.contains("\"worst_return_period\":\"2025-02\""),
        "{report}"
    );
}

#[test]
fn components_under_generic_nav_keys_with_identity() {
    let report = report_files(&BOTH, 7);
    assert!(
        report.contains(
            "\"components\":{\"Mark-to-Market\":125000,\"Deposits & Withdrawals\":75000,\
             \"Dividends\":18000,\"Interest\":4500,\"Commissions\":-3200,\"Other\":-100,\
             \"Change in NAV\":219200}"
        ),
        "{report}"
    );
    assert!(report.contains("\"identity_exact\":true"), "{report}");
}

#[test]
fn poison_cell_is_null_and_counted() {
    let report = report_files(&BOTH, 7);
    // the N/A MTM cell: null in components, identity key absent for that
    // record, count in a note — it never enters arithmetic
    assert!(
        report.contains("\"components\":{\"Mark-to-Market\":null"),
        "{report}"
    );
    assert!(
        report.contains("non-numeric money cells rendered null: 1"),
        "{report}"
    );
    // exactly one identity pin: the poisoned record proves nothing
    assert_eq!(report.matches("\"identity_exact\"").count(), 1, "{report}");
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["perf-summary"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"measure\":null"), "{report}");
    assert!(report.contains("\"frequency\":\"unknown\""), "{report}");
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
        "{}/../../tests/vectors/perf_summary.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"perf-summary\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
