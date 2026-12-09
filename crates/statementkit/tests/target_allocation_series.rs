//! `allocation-series` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["allocation-series"]).expect("target exists");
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

const MIX: [&str; 2] = ["pa_meta_m1.csv", "pa_mix_m1.csv"];

#[test]
fn daily_rows_become_day_records() {
    let report = report_files(&["pa_daily_m1.csv"], 7);
    assert!(report.contains("\"frequency\":\"daily\""), "{report}");
    // day 1: 600120/1000200 -> 60, merged with the performance row
    let day1 = "\"period_from\":\"2026-01-19\",\"period_to\":\"2026-01-19\",\"class\":\"asset_class\",\"weights_pct\":{\"Equities\":60,\"Fixed Income\":30,\"Cash\":10},\"returns_pct\":{\"Equities\":0.02,\"Fixed Income\":0.02,\"Cash\":0.02}";
    assert!(report.contains(day1), "{report}");
    // zero-NAV day: ratios render null, echoed returns stay
    let last = "\"period_from\":\"2026-01-26\",\"period_to\":\"2026-01-26\",\"class\":\"asset_class\",\"weights_pct\":{\"Equities\":null,\"Fixed Income\":null,\"Cash\":null},\"returns_pct\":{\"Equities\":0,\"Fixed Income\":0,\"Cash\":0}";
    assert!(report.contains(last), "{report}");
    // the instrument class merges the same days
    assert!(
        report.contains(
            "\"class\":\"instrument\",\"weights_pct\":{\"Stocks\":70,\"ETFs\":20,\"Cash\":10},\"\
             returns_pct\":{\"Stocks\":0.02"
        ),
        "{report}"
    );
    // the NAV curve is nav-series' carrier, never this target's
    assert!(!report.contains("\"nav\":"), "{report}");
    // both Total footers counted, nothing label-rejected
    assert!(
        report.contains("Total subtotal rows skipped: 2"),
        "{report}"
    );
    assert!(!report.contains("unparsable"), "{report}");
    assert_eq!(report, report_files(&["pa_daily_m1.csv"], 4096));
}

#[test]
fn weights_derive_exactly_and_returns_echo() {
    let report = report_files(&MIX, 7);
    // Jan: 600000/1000000 -> 60, merged with the performance row
    assert!(
        report.contains(
            "\"class\":\"asset_class\",\"weights_pct\":{\"Equities\":60,\"Fixed Income\":30,\"Cash\":10},\"\
             returns_pct\":{\"Equities\":1.2,\"Fixed Income\":-0.4,\"Cash\":0.1}"
        ),
        "{report}"
    );
    // Feb: 620000/1015000 rounds at the 1e9 scale
    assert!(report.contains("\"Equities\":61.083743842"), "{report}");
}

#[test]
fn perf_only_month_keeps_stable_shape() {
    let report = report_files(&MIX, 7);
    assert!(
        report.contains(
            "{\"period_from\":\"2025-12-01\",\"period_to\":\"2025-12-31\",\"\
             class\":\"instrument\",\"weights_pct\":{\"Stocks\":null,\"ETFs\":null,\"Treasury Bills\":null},\"\
             returns_pct\":{\"Stocks\":0.5,\"ETFs\":0.3,\"Treasury Bills\":0.01}}"
        ),
        "{report}"
    );
}

#[test]
fn total_rows_are_skipped_and_counted() {
    let report = report_files(&MIX, 7);
    assert!(
        report.contains("\"period_from\":\"2025-12-01\""),
        "{report}"
    );
    assert!(!report.contains("\"Equities\":4.6"), "{report}");
    assert!(
        report.contains("Total subtotal rows skipped: 1"),
        "{report}"
    );
}

#[test]
fn poison_cells_render_null_and_count() {
    let report = report_files(&MIX, 7);
    assert!(
        report.contains("\"returns_pct\":{\"Equities\":-0.9,\"Fixed Income\":null,\"Cash\":0.2}"),
        "{report}"
    );
    assert!(
        report.contains("non-numeric cells rendered null: 1"),
        "{report}"
    );
}

#[test]
fn statement_files_render_empty() {
    let mut s = Session::open(&["allocation-series"]).expect("target exists");
    let bytes = std::fs::read(fixture("daily_sample.csv")).expect("fixture missing");
    s.feed(&bytes);
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"frequency\":\"unknown\""), "{report}");
    assert!(report.contains("\"records\":[]"), "{report}");
}

#[test]
fn chunk_invariance() {
    let a = report_files(&MIX, 3);
    let b = report_files(&MIX, 4096);
    assert_eq!(a, b);
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&MIX, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/allocation_series.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"allocation-series\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let got = &rest[..end];
    assert_eq!(got, want.trim_end(), "vector drift");
}
