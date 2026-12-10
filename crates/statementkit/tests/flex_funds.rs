//! StmtFunds typed-cash ingestion (parity plan S6): DIV/DINT/CINT/
//! DEP/WITH project to the CSV section twins and existing targets
//! consume them unchanged; BUY/SELL/ADJ never reach a fragment.

use statementkit::Session;

fn report(targets: &[&str]) -> String {
    let path = format!(
        "{}/../../tests/fixtures/flex_funds.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    let data = std::fs::read(path).expect("fixture missing");
    let mut s = Session::open(targets).expect("targets exist");
    s.feed(&data);
    s.end_file();
    s.report_text()
}

#[test]
fn typed_funds_lines_reach_every_csv_consumer() {
    let got = report(&[
        "dividends",
        "interest",
        "financing-legs",
        "income",
        "flow-timing",
    ]);
    assert!(got.contains("\"rows\":1"), "{got}");
    assert!(got.contains("\"net\":40"), "{got}");
    assert!(got.contains("\"credit_interest\":8"), "{got}");
    assert!(got.contains("\"debit_interest\":-12.5"), "{got}");
    assert!(got.contains("\"account\":\"AAA0000009\""), "{got}");
    assert!(got.contains("\"flow_usd\":500"), "{got}");
}

#[test]
fn duplicate_and_twinless_codes_never_leak_into_amounts() {
    // BUY -80 and ADJ -5 MTM lines are dropped: the interest net is
    // exactly the two projected rows, no MTM cash folded in.
    let got = report(&["interest"]);
    assert!(got.contains("\"net\":-4.5"), "{got}");
    assert!(!got.contains("\"Statement of Funds\""), "{got}");
}
