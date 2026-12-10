//! XML unit-level meta (parity plan S2): "Account ID" and "Currency"
//! fire as statement meta on every XML unit; the row-level FX rate
//! fallback (D4) covers the absent "Base Currency Exchange Rate"
//! section.

use statementkit::Session;

fn report(targets: &[&str], xml: &str) -> String {
    let mut s = Session::open(targets).expect("targets exist");
    s.feed(xml.as_bytes());
    s.end_file();
    s.report_text()
}

/// One unit, plain account id, USD base, one interest row and one EUR
/// position row carrying its own rate. Row-level `accountId` is absent
/// on purpose: attribution must come from the unit meta.
const UNIT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<FlexQueryResponse queryName="T" type="ACTIVITY">
<FlexStatements count="1">
<FlexStatement accountId="AAA0000001" fromDate="20240101" toDate="20240131" period="MONTH">
<AccountInformation accountType="INDIVIDUAL" currency="USD" name="AAA"/>
<Interest>
<Interest amount="12.00" currency="USD" date="20240131" description="Credit Interest"/>
</Interest>
<OpenPositions>
<OpenPosition symbol="AAA" qty="10" markPrice="1.00" positionValue="10.00"
 currency="EUR" fxRateToBase="0.5" reportDate="20240131"/>
</OpenPositions>
</FlexStatement>
</FlexStatements>
</FlexQueryResponse>"#;

#[test]
fn income_rows_carry_the_unit_account() {
    let rep = report(&["income"], UNIT);
    assert!(rep.contains("\"account\":\"AAA0000001\""), "{rep}");
}

#[test]
fn financing_legs_attributes_rows_to_the_unit_account() {
    let rep = report(&["financing-legs"], UNIT);
    assert!(rep.contains("\"account\":\"AAA0000001\""), "{rep}");
    assert!(!rep.contains("\"account\":\"unknown\""), "{rep}");
}

#[test]
fn consolidated_unit_fires_no_account_id() {
    // A consolidated unit states a comma list, not one account.
    let xml = UNIT.replace(
        "accountId=\"AAA0000001\"",
        "accountId=\"AAA0000001,AAA0000002\"",
    );
    let rep = report(&["income"], &xml);
    assert!(!rep.contains("\"account\":\"AAA"), "{rep}");
}

#[test]
fn position_rows_convert_at_their_own_rate() {
    let rep = report(&["leverage"], UNIT);
    assert!(rep.contains("\"position_rows\":1"), "{rep}");
    assert!(rep.contains("\"position_sum\":5"), "{rep}");
    assert!(!rep.contains("excluded for missing rate"), "{rep}");
    // base currency (USD) arrived from AccountInformation meta:
    assert!(rep.contains("\"period_end\":\"2024-01-31\""), "{rep}");
}
