//! `twr` target tests.

use statementkit::Session;

fn report_files(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["twr"]).expect("target exists");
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

const FIXTURES: [&str; 3] = ["daily_sample.csv", "monthly_sample.csv", "twr_no_t2.csv"];

#[test]
fn stated_table2_rate_wins() {
    let report = report_files(&FIXTURES, 7);
    assert!(report.contains("\"twr_stated\":0.0019"), "{report}");
    assert!(report.contains("\"source\":\"table2\""), "{report}");
}

#[test]
fn missing_table2_falls_back_to_nav_chain() {
    let report = report_files(&FIXTURES[..3], 3);
    // oct: (6,252,100 - 6,552,100 - 0) / 6,552,100
    assert!(
        report.contains("\"twr_stated\":null,\"fallback\":-0.045787,\"source\":\"nav_chain\""),
        "{report}"
    );
    assert!(
        report.contains("table 2 is absent, rate taken from the NAV chain: 1"),
        "{report}"
    );
}

#[test]
fn fallback_never_avoids_deflow() {
    // monthly: (E-S-D&W)/S = (152,100 + 50,000)/6,400,000 = 0.031578
    let report = report_files(&[FIXTURES[1]], 11);
    assert!(report.contains("\"fallback\":0.031578"), "{report}");
}

#[test]
fn chain_is_multiplicative_with_overlap_note() {
    let report = report_files(&FIXTURES, 4096);
    // (1.03)(1.0019)(1-0.045786...) computed independently:
    assert!(report.contains("\"periods\":3"), "{report}");
    assert!(
        report.contains("\"cumulative_return\":-0.015293"),
        "{report}"
    );
    assert!(
        report.contains("\"return_annualized\":-0.089549"),
        "{report}"
    );
    assert!(
        report.contains("overlapping statement periods chained anyway: 1"),
        "{report}"
    );
}

#[test]
fn files_without_nav_values_are_not_records() {
    // activity_sample's Change in NAV prints only Total and Interest —
    // no rate, no anchor: nothing to say.
    let report = report_files(&["activity_sample.csv"], 9);
    assert!(report.contains("\"records\":[]"), "{report}");
    assert!(report.contains("\"chain\":null"), "{report}");
}

#[test]
fn fixtures_match_vector() {
    let report = report_files(&FIXTURES, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/twr.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":3,\"targets\":{\"twr\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn chain_invariant_under_file_order() {
    let whole = report_files(&FIXTURES, usize::MAX);
    let shuffled = report_files(&[FIXTURES[2], FIXTURES[0], FIXTURES[1]], 13);
    let chain = |s: &str| {
        let a = s.find("\"chain\":").expect("chain");
        s[a..s.find("\"notes\"").expect("notes")].to_string()
    };
    assert_eq!(chain(&shuffled), chain(&whole));
    for size in [1usize, 97, 4096] {
        assert_eq!(report_files(&FIXTURES, size), whole, "chunk {size}");
    }
}

fn curve_files() -> Vec<String> {
    (1..=28)
        .map(|i| format!("curve_d{i:02}.csv"))
        .collect::<Vec<_>>()
}

#[test]
fn daily_activity_file_alone_emits_a_nav_chain_record() {
    let report = report_files(&["curve_d01.csv"], 5);
    assert!(
        report.contains(
            "{\"period\":\"January 9, 2026\",\"period_from\":\"2026-01-09\",\
             \"period_to\":\"2026-01-09\",\"frequency\":\"daily\",\
             \"opening_nav\":980000,\"closing_nav\":990000,\
             \"twr_stated\":null,\"fallback\":0.010204,\"source\":\"nav_chain\"}"
        ),
        "{report}"
    );
    // single scope: unstamped
    assert!(!report.contains("\"account\":"), "{report}");
}

#[test]
fn daily_activity_files_chain_as_28_day_records() {
    let report = report_files(
        &curve_files().iter().map(String::as_str).collect::<Vec<_>>(),
        61,
    );
    assert_eq!(
        report.matches("\"source\":\"nav_chain\"").count(),
        28,
        "{report}"
    );
    assert!(
        report.contains(
            "\"chain\":{\"periods\":28,\"from\":\"2026-01-09\",\"to\":\"2026-02-05\",\
             \"years\":0.073922,\"cumulative_return\":0.071429,\
             \"return_annualized\":1.542938}"
        ),
        "{report}"
    );
}

#[test]
fn flex_stated_rate_rescales_percent() {
    let report = report_files(&["flex_twr.xml"], 7);
    assert!(
        report.contains(
            "{\"period\":\"2026-01-01 - 2026-01-31\",\"period_from\":\"2026-01-01\",\
             \"period_to\":\"2026-01-31\",\"frequency\":\"monthly\",\
             \"opening_nav\":100000,\"closing_nav\":101234.56,\
             \"twr_stated\":0.0123456,\"fallback\":0.012346,\"source\":\"table2\"}"
        ),
        "{report}"
    );
    assert!(
        report.contains("stated rates printed as percent and rescaled to fractions: 1"),
        "{report}"
    );
    assert!(
        report.contains(
            "\"chain\":{\"periods\":1,\"from\":\"2026-01-01\",\"to\":\"2026-01-31\",\
             \"years\":0.082136,\"cumulative_return\":0.012346,\
             \"return_annualized\":0.161123}"
        ),
        "{report}"
    );
    // single scope: unstamped
    assert!(!report.contains("\"account\":"), "{report}");
}

#[test]
fn flex_eav_only_unit_finds_anchors_in_class_table_and_eav() {
    // flex_full: table 1 stands in the unfolded EquitySummaryInBase
    // (Total row Current Total only) and the EAV carries the rest;
    // twr="AAA" never parses, so no stated rate and no rescale note.
    let report = report_files(&["flex_full.xml"], 64);
    assert!(
        report.contains(
            "\"opening_nav\":1,\"closing_nav\":1,\"twr_stated\":null,\
             \"fallback\":-1,\"source\":\"nav_chain\""
        ),
        "{report}"
    );
    // broken factor (1 + -1 = 0) nulls the chain's cumulative numbers.
    assert!(report.contains("\"cumulative_return\":null"), "{report}");
    assert!(!report.contains("rescaled to fractions"), "{report}");
}

#[test]
fn portfolio_monthly_rollup_states_month_returns() {
    let report = report_files(&["pa_full_m1.csv"], 5);
    assert!(
        report.contains(
            "{\"period\":\"2026-01\",\"period_from\":\"2026-01-01\",\
             \"period_to\":\"2026-01-31\",\"frequency\":\"monthly\",\
             \"opening_nav\":500000,\"closing_nav\":1000000,\
             \"twr_stated\":0.015,\"fallback\":null,\"source\":\"stated_series\"}"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "{\"period\":\"2026-06\",\"period_from\":\"2026-06-01\",\
             \"period_to\":\"2026-06-30\",\"frequency\":\"monthly\",\
             \"opening_nav\":1040270.6,\"closing_nav\":null,\
             \"twr_stated\":-0.0175,\"fallback\":null,\"source\":\"stated_series\"}"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "\"chain\":{\"periods\":6,\"from\":\"2026-01-01\",\"to\":\"2026-06-30\",\
             \"years\":0.492813,\"cumulative_return\":0.030434,\
             \"return_annualized\":0.062722}"
        ),
        "{report}"
    );
    assert!(
        report.contains("stated rates printed as percent and rescaled to fractions: 6"),
        "{report}"
    );
    // single scope: unstamped
    assert!(!report.contains("\"account\":"), "{report}");
}

#[test]
fn portfolio_rollups_consolidate_across_files() {
    // the same rollup twice: one record per month, one rate per period
    let twice = report_files(&["pa_full_m1.csv", "pa_full_m1.csv"], 9);
    assert_eq!(twice.matches("\"source\":\"stated_series\"").count(), 6);
    assert!(twice.contains("\"chain\":{\"periods\":6"), "{twice}");
    // member-file columns: a second account stamps every record
    let two = report_files(&["pa_full_m1.csv", "pa_second_m1.csv"], 9);
    assert_eq!(two.matches("\"source\":\"stated_series\"").count(), 12);
    assert!(
        two.contains("{\"account\":\"AAA0000001\",\"period\":\"2026-01\""),
        "{two}"
    );
    assert!(
        two.contains("{\"account\":\"BBB0000001\",\"period\":\"2026-06\""),
        "{two}"
    );
}

#[test]
fn portfolio_daily_rows_chain_within_the_month() {
    // the Profile rider row must not steal the scope: had it, the
    // member-return lookup would find nothing and no record would emit
    let report = report_files(&["pa_daily_m1.csv"], 5);
    assert!(
        report.contains(
            "{\"period\":\"2026-01\",\"period_from\":\"2026-01-01\",\
             \"period_to\":\"2026-01-31\",\"frequency\":\"monthly\",\
             \"opening_nav\":1000000,\"closing_nav\":0,\"twr_stated\":null,\
             \"fallback\":0.00418175,\"source\":\"stated_chain\"}"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "\"chain\":{\"periods\":1,\"from\":\"2026-01-01\",\"to\":\"2026-01-31\",\
             \"years\":0.082136,\"cumulative_return\":0.004182,\
             \"return_annualized\":0.052119}"
        ),
        "{report}"
    );
    assert!(
        report.contains("stated rates printed as percent and rescaled to fractions: 1"),
        "{report}"
    );
}

#[test]
fn portfolio_months_chain_with_activity_records() {
    let report = report_files(&["twr_no_t2.csv", "pa_full_m1.csv"], 5);
    // activity record first, then the six consolidated months
    assert!(report.contains("\"source\":\"nav_chain\""), "{report}");
    assert_eq!(report.matches("\"source\":\"").count(), 7);
    assert!(
        report.contains(
            "\"chain\":{\"periods\":7,\"from\":\"2026-01-01\",\"to\":\"2026-10-31\",\
             \"years\":0.829569,\"cumulative_return\":-0.016747,\
             \"return_annualized\":-0.020152}"
        ),
        "{report}"
    );
    assert!(
        report.contains("table 2 is absent, rate taken from the NAV chain: 1"),
        "{report}"
    );
    assert!(
        report.contains("stated rates printed as percent and rescaled to fractions: 6"),
        "{report}"
    );
}
