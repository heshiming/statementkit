//! Session XML ingest: detection, statement-block units, additive
//! fields, per-unit bad counters. Raw attribute names until the
//! frozen map lands (plan step 4).

use statementkit::session::{FileSummary, Session};

fn parse(data: &[u8], chunk: usize) -> Vec<FileSummary> {
    let mut s = Session::new();
    for part in data.chunks(chunk.max(1)) {
        s.feed(part);
    }
    s.end_file();
    s.files().to_vec()
}

const DOC: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<FlexQueryResponse queryName="Mock">
<FlexStatement accountId="U1" fromDate="20240101" toDate="20240131" period="MONTH" whenGenerated="20240201;09,00,00">
<Trades>
<Tr tradeID="T1" symbol="AAA" currency="USD" qty="10" tradePrice="99.5" tradeDate="20240102"/>
<Tr tradeID="T2" symbol="BBB" currency="USD" qty="5" tradePrice="88.25" tradeDate="20240103" proceeds="441.25"/>
</Trades>
</FlexStatement>
<FlexStatement accountId="U2" fromDate="20240201" toDate="20240229" period="MONTH">
<Trades>
<Tr tradeID="T3" symbol="CCC" currency="USD" qty="1" tradePrice="10" tradeDate="20240205"/>
</Trades>
</FlexStatement>
</FlexQueryResponse>
"#;

fn meta<'a>(f: &'a FileSummary, key: &str) -> &'a str {
    f.meta
        .iter()
        .find(|e| e.0 == key)
        .map(|e| e.1.as_str())
        .unwrap_or_default()
}

#[test]
fn xml_statement_blocks_become_file_units() {
    let files = parse(DOC.as_bytes(), usize::MAX);
    assert_eq!(files.len(), 2);
    let f = &files[0];
    assert_eq!(meta(f, "Account"), "U1");
    assert_eq!(meta(f, "Period"), "2024-01-01 - 2024-01-31");
    assert_eq!(meta(f, "Period Kind"), "MONTH");
    assert_eq!(
        f.sections
            .iter()
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>(),
        ["Trades"]
    );
    let trades = &f.sections[0];
    assert_eq!(
        trades.fields,
        [
            "Date/Time",
            "Currency",
            "Symbol",
            "Buy/Sell",
            "Quantity",
            "Trade Price",
            "Proceeds",
            "Comm/Fee",
            "Realized P/L",
            "Trade ID"
        ]
    );
    assert_eq!(trades.rows, 2);
    assert_eq!(f.data_rows, 2);
    assert_eq!(
        (f.short_rows, f.orphan_rows, f.other_rows, f.bad_rows),
        (0, 0, 0, 0)
    );
    assert_eq!(meta(&files[1], "Account"), "U2");
    assert_eq!(files[1].sections[0].fields.len(), 10);
    assert_eq!(files[1].sections[0].rows, 1);
}

#[test]
fn xml_chunk_invariance() {
    let want = parse(DOC.as_bytes(), usize::MAX);
    assert_eq!(want.len(), 2);
    for size in [1usize, 7, 4096] {
        assert_eq!(parse(DOC.as_bytes(), size), want, "chunk size {size}");
    }
}

#[test]
fn xml_detected_past_bom_and_whitespace() {
    let mut data = Vec::new();
    data.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    data.extend_from_slice(b"\n  \t\n");
    data.extend_from_slice(DOC.as_bytes());
    assert_eq!(parse(&data, usize::MAX), parse(DOC.as_bytes(), usize::MAX));
}

#[test]
fn xml_bad_elements_count_in_their_unit() {
    let bad = DOC.replace(
        "<Trades>\n<Tr tradeID=\"T1\"",
        "<oops <Trades>\n<Tr tradeID=\"T1\"",
    );
    let files = parse(bad.as_bytes(), usize::MAX);
    assert_eq!(files.len(), 2);
    assert_eq!(files[0].bad_rows, 1);
    assert_eq!(files[1].bad_rows, 0);
    // rows around the malformed element still land
    assert_eq!(files[0].sections[0].rows, 2);
}

#[test]
fn xml_tail_content_after_last_block_is_ignored() {
    let mut data = DOC.as_bytes().to_vec();
    data.extend_from_slice(b"\ntrailing junk\n");
    assert_eq!(parse(&data, usize::MAX), parse(DOC.as_bytes(), usize::MAX));
}
