//! `cash-books`: three cash ledgers, three honest names, no ratios.

use statementkit::Session;

fn report(files: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["cash-books"]).expect("target exists");
    for name in files {
        let bytes = std::fs::read(format!(
            "{}/../../tests/fixtures/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("fixture missing");
        for part in bytes.chunks(chunk) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

const M1: &str = "cash_books_m1.csv";
const M2: &str = "cash_books_m2.csv";
const FLEX: &str = "cash_books_flex.xml";
const SPAN: &str = "cash_books_flex_span.xml";

#[test]
fn undisclosed_base_keeps_the_base_book_null() {
    let r = report(&[M1], 7);
    assert!(r.contains("\"as_of\":\"2026-01-31\""), "{r}");
    assert!(r.contains("\"base_currency\":null"), "{r}");
    assert!(r.contains("\"cash_base_ccy\":null"), "{r}");
    assert!(r.contains("\"cash_all_ccy\":37.5"), "{r}");
    assert!(
        r.contains("\"notes\":[\"cash_base_ccy: base currency not disclosed\"]"),
        "{r}"
    );
    // legs 60 + -10; including the Total row would print 100
    assert!(r.contains("\"forex_balances_usd\":50"), "{r}");
    assert!(!r.contains("\"forex_balances_usd\":100"), "{r}");
}

#[test]
fn disclosed_base_reads_the_base_currency_book() {
    let r = report(&[M2], 7);
    assert!(r.contains("\"base_currency\":\"USD\""), "{r}");
    assert!(r.contains("\"cash_base_ccy\":100"), "{r}");
    assert!(r.contains("\"cash_all_ccy\":37.5"), "{r}");
    assert!(r.contains("\"forex_balances_usd\":50"), "{r}");
    assert!(r.contains("\"notes\":[]"), "{r}");
}

#[test]
fn flex_base_summary_and_legs_without_a_total_row() {
    let r = report(&[FLEX], 7);
    assert!(r.contains("\"as_of\":\"2024-02-29\""), "{r}");
    assert!(r.contains("\"base_currency\":\"USD\""), "{r}");
    assert!(r.contains("\"cash_base_ccy\":100"), "{r}");
    assert!(r.contains("\"cash_all_ccy\":37.5"), "{r}");
    assert!(r.contains("\"forex_balances_usd\":50"), "{r}");
    assert!(r.contains("\"notes\":[]"), "{r}");
}

#[test]
fn fixture_family_total_cash_row_feeds_the_base_book() {
    let r = report(&["cash_m1.csv"], 7);
    assert!(r.contains("\"cash_base_ccy\":250000"), "{r}");
    assert!(r.contains("\"forex_balances_usd\":110000"), "{r}");
    // the fixture family prints no Base Currency Summary row
    assert!(r.contains("\"cash_all_ccy\":null"), "{r}");
    assert!(
        r.contains("cash_all_ccy: no base-currency-summary cash row"),
        "{r}"
    );
}

#[test]
fn spanned_flex_units_stamp_their_account() {
    let r = report(&[SPAN], 7);
    assert!(r.contains("\"account\":\"AAA0000007\""), "{r}");
    assert!(r.contains("\"account\":\"AAA0000008\""), "{r}");
    // the second unit discloses no base currency
    assert!(r.contains("\"base_currency\":null"), "{r}");
}

#[test]
fn chunk_invariance() {
    for files in [
        &[M1][..],
        &[M2][..],
        &[FLEX][..],
        &[SPAN][..],
        &[M1, M2][..],
    ] {
        let whole = report(files, usize::MAX);
        for size in [1usize, 31, 4096] {
            assert_eq!(report(files, size), whole, "files {files:?} chunk {size}");
        }
    }
}
