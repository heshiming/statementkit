//! Portfolio units through the risk ladder: stated-return chain,
//! NAV anchor, cadence, and skip behavior.

use statementkit::Session;

fn report(targets: &[&str], names: &[&str]) -> String {
    let mut s = Session::open(targets).expect("targets exist");
    for name in names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        s.feed(&std::fs::read(path).expect("fixture missing"));
        s.end_file();
    }
    s.report_text()
}

const RISK: [&str; 3] = ["risk-series", "risk-ratios", "tail-risk"];

#[test]
fn daily_portfolio_chains_stated_returns_from_nav_anchor() {
    let r = report(&RISK, &["pa_daily_m1.csv", "pa_daily_m2.csv"]);
    assert!(r.contains("\"points\":26"), "{r}");
    // anchor = Key Statistics BeginningNAV (1000000), not the NAV column
    assert!(
        r.contains("{\"date\":\"2026-01-19\",\"equity\":1000200}"),
        "{r}"
    );
    // 01/22 deposit is de-flowed: chain says 1007203.360392, NAV column 1057203.360392
    assert!(
        r.contains("{\"date\":\"2026-01-22\",\"equity\":1007203.360392}"),
        "{r}"
    );
    assert!(!r.contains("1057203.360392"), "{r}");
    // cross-checked against an independent mirror of the source formulas
    assert!(r.contains("\"volatility_annualized\":0.146834"), "{r}");
    assert!(r.contains("\"sharpe_annualized\":0.207182"), "{r}");
    // episode-walk drawdown, pinned via the ratios that divide by it
    assert!(r.contains("\"calmar\":2.200161"), "{r}");
    assert!(r.contains("\"sterling\":2.714743"), "{r}");
    // 25 returns: historical levels present, Cornish-Fisher needs 30
    assert!(r.contains("\"var_hist_ratio\":0.01"), "{r}");
    assert!(r.contains("\"var_cf_ratio\":null"), "{r}");
}

#[test]
fn seeded_collapse_prints_null_ratios_never_nan() {
    let r = report(&RISK, &["pa_collapse_m1.csv"]);
    for key in [
        "return_annualized",
        "sharpe_annualized",
        "sortino_annualized",
        "sterling",
        "burke",
        "k_ratio",
        "ulcer_performance_ratio",
        "excess_return_annualized",
    ] {
        assert!(
            r.contains(&format!("\"{key}\":null")),
            "{key} not null: {r}"
        );
    }
    assert!(!r.contains("NaN"), "{r}");
    assert!(!r.contains("Infinity"), "{r}");
}

#[test]
fn monthly_portfolio_prints_monthly_series_and_cadence_note() {
    let r = report(&RISK, &["pa_full_m1.csv"]);
    assert!(r.contains("\"frequency\":\"monthly\""), "{r}");
    assert!(
        r.contains("frequency monthly cannot see intra-period drawdown"),
        "{r}"
    );
}

#[test]
fn portfolio_without_returns_or_ending_skips() {
    let r = report(&RISK, &["pa_meta_m1.csv"]);
    assert!(
        r.contains("files skipped (no Ending Value, bad Period, unparsable value, or non-positive equity): 1"),
        "{r}"
    );
}
