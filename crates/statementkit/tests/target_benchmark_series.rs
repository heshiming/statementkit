//! `benchmark-series` target tests.

use statementkit::Session;

fn report_csvs(names: &[&str]) -> String {
    let mut s = Session::open(&["benchmark-series"]).expect("target exists");
    for name in names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        s.feed(&std::fs::read(path).expect("fixture missing"));
        s.end_file();
    }
    s.report_text()
}

#[test]
fn daily_records_chain_bench_and_state_account() {
    let r = report_csvs(&["pa_daily_m1.csv"]);
    assert!(r.contains("\"frequency\":\"daily\""), "{r}");
    // diffs of the printed cumulative levels; first row prints the stated value
    for frag in [
        "{\"date\":\"2026-01-19\",\"benchmark\":\"SPX\",\"cum_return_pct\":0,\"bench_return_pct\":0,\"account_return_pct\":0.02}",
        "{\"date\":\"2026-01-21\",\"benchmark\":\"SPX\",\"cum_return_pct\":0.4472,\"bench_return_pct\":-0.35,\"account_return_pct\":-0.2}",
        "{\"date\":\"2026-01-26\",\"benchmark\":\"SPX\",\"cum_return_pct\":0.748617,\"bench_return_pct\":-0.049999496,\"account_return_pct\":0}",
    ] {
        assert!(r.contains(frag), "missing {frag} in {r}");
    }
    // the account column chains at the stated percents within its
    // printed rounding: no violation notes
    assert!(r.contains("\"notes\":[]"), "{r}");
}

#[test]
fn sentinel_anomaly_disagreement_and_missing_each_note_once() {
    let r = report_csvs(&["pa_bench_bad_d1.csv"]);
    assert!(
        r.contains("benchmark cumulative cells that did not parse: 1"),
        "{r}"
    );
    assert!(
        r.contains("rows whose account cumulative column disagrees with the stated percent: 1"),
        "{r}"
    );
    assert!(
        r.contains("dated rows without a Time Period Performance Statistics percent: 1"),
        "{r}"
    );
    // the anomaly nulls its row and breaks the difference chain
    assert!(
        r.contains("\"cum_return_pct\":null,\"bench_return_pct\":null"),
        "{r}"
    );
    assert!(
        r.contains("\"cum_return_pct\":0.5,\"bench_return_pct\":null"),
        "{r}"
    );
    // disagreement nulls the account field for that row
    assert!(
        r.contains("\"bench_return_pct\":null,\"account_return_pct\":null"),
        "{r}"
    );
}

#[test]
fn spanning_accounts_stamps_records_and_mixes_cadence() {
    let r = report_csvs(&["pa_daily_m1.csv", "pa_second_m1.csv"]);
    assert!(r.contains("\"frequency\":\"irregular\""), "{r}");
    assert!(
        r.contains("{\"account\":\"U1000001\",\"date\":\"2026-01-19\""),
        "{r}"
    );
    assert!(
        r.contains("{\"account\":\"BBB0000001\",\"date\":\"2026-01-31\""),
        "{r}"
    );
    // the monthly member prints no per-account percent: missing counted
    assert!(
        r.contains("dated rows without a Time Period Performance Statistics percent: 6"),
        "{r}"
    );
    // per-row stated benchmark names survive column-name drift
    assert!(r.contains("\"benchmark\":\"ACME ALTERNATIVES\""), "{r}");
}
