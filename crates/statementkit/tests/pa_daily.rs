//! `pa_daily_m1.csv` self-consistency (plan S1): the daily NAV chain,
//! the cumulative percent chains, the allocation bucket sums and the
//! Key Statistics decomposition are exact identities of the fixture,
//! asserted here so the file can never drift from them.

use statementkit::Dec;
use statementkit::dates;

fn rows(section: &str) -> Vec<Vec<String>> {
    let path = format!(
        "{}/../../tests/fixtures/pa_daily_m1.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("fixture missing");
    text.lines()
        .filter_map(|l| {
            let p: Vec<String> = l.split(',').map(str::to_string).collect();
            (p.len() > 2 && p[0] == section && p[1] == "Data").then_some(p)
        })
        .collect()
}

fn d(text: &str) -> Dec {
    Dec::parse(text).expect("fixture number parses")
}

#[test]
fn nav_chain_closes_with_flows() {
    // NAV_t = NAV_{t-1} * (1 + r_t/100) + F_t, exact on every row
    let rets: Vec<(String, Dec)> = rows("Time Period Performance Statistics")
        .into_iter()
        .map(|r| (dates::slash_to_iso(&r[2]).expect("day"), d(&r[4])))
        .collect();
    let flows: Vec<(String, Dec)> = rows("Deposits And Withdrawals")
        .into_iter()
        .map(|r| (dates::slash_to_iso(&r[2]).expect("day"), d(&r[5])))
        .collect();
    let navs: Vec<(String, Dec)> = rows("Allocation by Asset Class")
        .into_iter()
        .map(|r| (dates::compact_to_iso(&r[2]).expect("day"), d(&r[6])))
        .collect();
    assert_eq!(rets.len(), navs.len());
    let ks = &rows("Key Statistics")[0];
    let pct = d("0.01");
    let mut prev = d(&ks[2]); // BeginningNAV
    for (i, (day, r)) in rets.iter().enumerate() {
        assert_eq!(&navs[i].0, day);
        let f = flows
            .iter()
            .filter(|(fd, _)| fd == day)
            .map(|(_, v)| *v)
            .fold(Dec::ZERO, |a, b| a + b);
        let want = prev * (Dec::ONE + *r * pct) + f;
        assert_eq!(want, navs[i].1, "NAV chain breaks on {day}");
        prev = navs[i].1;
    }
    // the flow day and the closing zero are the point of the fixture
    assert_eq!(flows[0].1, d("50000"));
    assert_eq!(navs[5].1, Dec::ZERO);
}

#[test]
fn cumulative_cells_match_the_chains() {
    // printed cumulative cells equal the return chains to <=1e-4 pp
    let tol = d("0.0001");
    let hundred = d("100");
    let pct = d("0.01");
    let per = rows("Time Period Performance Statistics");
    let cum = rows("Cumulative Performance Statistics");
    assert_eq!(per.len(), cum.len());
    let mut c = Dec::ONE;
    for i in 0..per.len() {
        c = c * (Dec::ONE + d(&per[i][4]) * pct);
        let want = (c - Dec::ONE) * hundred;
        let got = d(&cum[i][4]);
        assert!(
            want - got <= tol && got - want <= tol,
            "cum account drifts on row {i}: {want} vs {got}"
        );
    }
    let per = rows("Time Period Benchmark Comparison");
    let cum = rows("Cumulative Benchmark Comparison");
    assert_eq!(per.len(), cum.len());
    let mut b = Dec::ONE;
    for i in 0..per.len() {
        b = b * (Dec::ONE + d(&per[i][4]) * pct);
        let want = (b - Dec::ONE) * hundred;
        let got = d(&cum[i][4]);
        assert!(
            want - got <= tol && got - want <= tol,
            "cum benchmark drifts on row {i}: {want} vs {got}"
        );
    }
}

#[test]
fn buckets_sum_to_nav_and_ks_components_close() {
    for section in [
        "Allocation by Asset Class",
        "Allocation by Financial Instrument",
    ] {
        for r in rows(section) {
            let sum = d(&r[3]) + d(&r[4]) + d(&r[5]);
            assert_eq!(sum, d(&r[6]), "{section} bucket sum breaks on {}", r[2]);
        }
    }
    let ks = &rows("Key Statistics")[0];
    let (begin, end) = (d(&ks[2]), d(&ks[3]));
    let (mtm, dw, chg) = (d(&ks[13]), d(&ks[14]), d(&ks[19]));
    assert_eq!(mtm + dw, chg, "KS components must sum to ChangeInNAV");
    assert_eq!(end - begin, chg, "ChangeInNAV must be the NAV change");
    let flow_sum = rows("Deposits And Withdrawals")
        .into_iter()
        .map(|r| d(&r[5]))
        .fold(Dec::ZERO, |a, b| a + b);
    assert_eq!(dw, flow_sum, "KS flows must equal the D&W ledger");
}

#[test]
fn perf_bucket_rows_echo_the_account_daily_returns() {
    // each bucket column repeats the account daily return; the Total
    // footer equals the window's cumulative account percent
    let per: Vec<Dec> = rows("Time Period Performance Statistics")
        .into_iter()
        .map(|r| d(&r[4]))
        .collect();
    for section in [
        "Performance by Asset Class",
        "Performance by Financial Instrument",
    ] {
        let data = rows(section);
        assert_eq!(data.len(), per.len() + 1, "{section} row count");
        for (i, r) in data[..per.len()].iter().enumerate() {
            for cell in &r[3..] {
                assert_eq!(d(cell), per[i], "{section} bucket drifts on row {i}");
            }
        }
        let total = data.last().expect("Total footer");
        assert_eq!(total[2], "Total");
        assert_eq!(d(&total[3]), d("0.418175"));
    }
}
