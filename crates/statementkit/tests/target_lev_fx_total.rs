//! Forex Balances subtotal row must not join the fx leg sum.

use statementkit::Session;

fn report(chunk: usize) -> String {
    let bytes = std::fs::read(format!(
        "{}/../../tests/fixtures/lev_fx_total_m1.csv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("fixture missing");
    let mut s = Session::open(&["leverage"]).expect("target exists");
    for part in bytes.chunks(chunk) {
        s.feed(part);
    }
    s.end_file();
    s.report_text()
}

#[test]
fn total_row_is_excluded_from_the_fx_leg() {
    let r = report(7);
    // cash book 100 + legs 30+20 = 150; including the 50 Total row would print 200
    assert!(r.contains("\"cash_total\":150"), "{r}");
    assert!(!r.contains("\"cash_total\":200"), "{r}");
}

#[test]
fn chunk_invariance() {
    let whole = report(usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report(size), whole, "chunk {size}");
    }
}
