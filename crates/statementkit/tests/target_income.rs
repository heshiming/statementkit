//! `income` target tests.

use statementkit::Session;

fn report_csvs(items: &[&[u8]], chunk: usize) -> String {
    let mut s = Session::open(&["income"]).expect("target exists");
    for bytes in items {
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

#[test]
fn unparseable_dates_drop_rows_with_note() {
    let rep = report_csvs(&[&fixture("income_drop_m1.csv")], 7);
    assert!(
        rep.contains("rows dropped for missing or unparseable date: 2"),
        "{rep}"
    );
    assert!(rep.contains("\"account_years\":[]"), "{rep}");
    assert!(!rep.contains("\"year\""), "{rep}");
}

#[test]
fn account_year_book_from_postings() {
    let report = report_csvs(&[&fixture("income_m1.csv")], 7);
    assert!(
        report.contains(
            "{\"account\":\"AAA0000001\",\"year\":\"2026\",\"dividends\":60,\
             \"credit_interest\":12,\"debit_interest\":-30,\"borrow_fees\":-4,\
             \"stock_loan\":14,\"insured_deposit\":7,\"borrow_fee_rows\":1,\
             \"withholding_tax\":-4,\"commissions\":-5}"
        ),
        "{report}"
    );
}

#[test]
fn row_account_column_splits_books() {
    let report = report_csvs(&[&fixture("income_m1.csv")], 5);
    assert!(
        report.contains("{\"account\":\"BBB0000002\",\"year\":\"2025\",\"dividends\":11"),
        "{report}"
    );
}

#[test]
fn stock_loan_captured_from_interest_row_and_details() {
    let report = report_csvs(&[&fixture("income_m1.csv")], 9);
    // Interest description 5 + details Interest Paid to Customer 9
    assert!(report.contains("\"stock_loan\":14"), "{report}");
}

#[test]
fn accruals_stay_separate_from_postings() {
    let report = report_csvs(&[&fixture("income_m1.csv")], 4);
    assert!(
        report.contains(
            "\"accruals\":{\"dividend_gross\":100,\"dividend_withholding\":-10,\
             \"dividend_net\":90,\"interest_accrued_paid\":-1,\
             \"interest_accrued_received\":2}"
        ),
        "{report}"
    );
    // dividends posting stays 60, unaffected by the 100 accrual gross
    assert!(report.contains("\"dividends\":60"), "{report}");
}

#[test]
fn year_forms_all_parse() {
    use statementkit::dates::year;
    assert_eq!(year("20260315").as_deref(), Some("2026"));
    assert_eq!(year("2026-03-15, 10:00:00").as_deref(), Some("2026"));
    assert_eq!(year("March 15, 2026").as_deref(), Some("2026"));
    assert_eq!(year("2026, March").as_deref(), Some("2026"));
    assert_eq!(year("n/a"), None);
}

#[test]
fn fixtures_match_vector() {
    let report = report_csvs(
        &[&fixture("income_m1.csv"), &fixture("fin_footers_m1.csv")],
        7,
    );
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/income.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"income\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn chunk_invariance() {
    let one = fixture("income_m1.csv");
    let whole = report_csvs(&[&one], usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report_csvs(&[&one], size), whole, "chunk {size}");
    }
}

#[test]
fn summary_rows_never_enter_sums() {
    let rep = report_csvs(&[&fixture("fin_footers_m1.csv")], 7);
    // Dividends: two detail rows; the printed Total / Total in USD rows
    // must not double the section.
    assert!(rep.contains("\"dividends\":40"), "{rep}");
    assert!(!rep.contains("\"dividends\":80"), "{rep}");
    // Interest details only, signed sum: 7 - 5 - 9 (EUR row at face
    // value; currency split is a separate concern). The per-currency
    // Total rows and both USD total rows never enter.
    assert!(rep.contains("\"credit_interest\":-7"), "{rep}");
    assert!(!rep.contains("\"credit_interest\":-30.75"), "{rep}");
    // Accruals: the one FOO row; Starting/Total/Ending lines excluded.
    assert!(rep.contains("\"dividend_net\":90"), "{rep}");
    assert!(!rep.contains("\"dividend_net\":260"), "{rep}");
    // Value Date is the borrow row's posting date: the detail rows
    // key the unit's 2026 book, no placeholder year.
    assert!(!rep.contains("\"year\":\"????\""), "{rep}");
    // Borrow Fee Details: two detail rows; the footer labels in the
    // Currency cell, so the blank Symbol passed the branch's inline
    // guard — only footer_row() excludes it.
    assert!(rep.contains("\"borrow_fee_rows\":2"), "{rep}");
    assert!(!rep.contains("\"borrow_fee_rows\":3"), "{rep}");
    // Withholding Tax: a footer-only section is counted and noted.
    assert!(!rep.contains("\"withholding_tax\":-4"), "{rep}");
    assert!(
        rep.contains("Withholding Tax: IB summary rows only (1); nothing counted"),
        "{rep}"
    );
}
