//! `economics` target tests.

use statementkit::Session;

fn report() -> String {
    let mut s = Session::open(&["economics"]).expect("target exists");
    for name in ["econ_m1.csv", "econ_m2.csv", "econ_m3.csv"] {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(97) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

#[test]
fn fixtures_match_vector() {
    let report = report();
    let path = format!(
        "{}/../../tests/vectors/economics.json",
        env!("CARGO_MANIFEST_DIR")
    );
    for line in std::fs::read_to_string(path).expect("vector").lines() {
        assert!(report.contains(line), "missing fragment: {line}\n{report}");
    }
}

#[test]
fn turnover_is_min_gross_percent_on_avg_nav() {
    let report = report();
    // A1: buys 60000 > sells 43500 -> 43500 / 1035000 x 100, PERCENT scale.
    assert!(report.contains("\"turnover_pct\":4.202899"), "{report}");
    assert!(report.contains("\"avg_nav\":1035000"), "{report}");
    assert!(report.contains("\"nav_min\":1010000"), "{report}");
    assert!(report.contains("\"nav_max\":1060000"), "{report}");
}

#[test]
fn gross_div_is_dividends_minus_wwt() {
    let report = report();
    // A1: gross_div = 500 - (-100) = 600; tax_eff = 1 - 100/600.
    assert!(report.contains("\"income_yield\":0.00058"), "{report}");
    assert!(report.contains("\"tax_efficiency\":0.833333"), "{report}");
    // A2: no wwt -> efficiency 1 on positive gross_div.
    assert!(report.contains("\"tax_efficiency\":1,"), "{report}");
}

#[test]
fn borrow_rate_needs_a_negative_cash_day() {
    let report = report();
    // A1: 550 debit / |avg(-25000)| = 0.022 (Feb snapshot is negative).
    assert!(
        report.contains("\"effective_borrow_rate\":0.022"),
        "{report}"
    );
    assert!(
        report.contains("\"effective_borrow_rate\":null"),
        "{report}"
    );
}

#[test]
fn ledger_shape_keys_per_group() {
    let report = report();
    // A1 series [1725, -1567]: win 1/2, payoff 1725/1567, expectancy 79.
    assert!(report.contains("\"win_rate\":0.5"), "{report}");
    assert!(report.contains("\"payoff_ratio\":1.10083"), "{report}");
    assert!(report.contains("\"expectancy\":79,"), "{report}");
    // A2 single win: payoff null (no loss side), expectancy = that month.
    assert!(report.contains("\"payoff_ratio\":null"), "{report}");
    assert!(report.contains("\"expectancy\":1695"), "{report}");
}

#[test]
fn non_usd_rows_counted_and_dropped() {
    let report = report();
    // A1 carries one EUR trade; gross never saw it (turnover pin above).
    assert!(report.contains("\"non_usd_rows\":1"), "{report}");
    assert!(report.contains("\"non_usd_rows\":0"), "{report}");
}
