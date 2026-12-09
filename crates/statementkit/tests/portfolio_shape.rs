//! Portfolio cadence and scope in report meta: `frequency` from the
//! series Date grain, `consolidated` from the Introduction Account
//! cell; both keyed on portfolio units only.

use statementkit::session::Session;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

fn meta_over(files: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&[]).expect("session");
    for name in files {
        for part in fixture(name).chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    let report = s.report_text();
    let start = report.find("\"meta\":{").expect("meta block");
    report[start + 7..report.len() - 1].to_string()
}

fn meta(chunk: usize) -> String {
    meta_over(
        &[
            "pa_shape_m1a.csv",
            "pa_shape_m1b.csv",
            "pa_meta_m1.csv",
            "pa_full_m1.csv",
        ],
        chunk,
    )
}

#[test]
fn daily_member_unit_is_daily_and_unconsolidated() {
    let got = meta(usize::MAX);
    assert!(
        got.contains(
            "{\"index\":0,\"format\":\"ibkr-portfolio-csv\",\"accounts\":[\"U10000001\"],\
             \"from\":\"2026-01-05\",\"to\":\"2026-03-31\",\"period\":null,\
             \"when_generated\":null,\"currency\":\"USD\",\"frequency\":\"daily\",\
             \"consolidated\":false}"
        ),
        "{got}"
    );
}

#[test]
fn daily_entity_unit_is_daily_and_consolidated() {
    let got = meta(usize::MAX);
    assert!(
        got.contains(
            "{\"index\":1,\"format\":\"ibkr-portfolio-csv\",\
             \"accounts\":[\"Acme Capital Partners LLC\"],\"from\":\"2026-01-05\",\
             \"to\":\"2026-03-31\",\"period\":null,\"when_generated\":null,\
             \"currency\":\"USD\",\"frequency\":\"daily\",\"consolidated\":true}"
        ),
        "{got}"
    );
}

#[test]
fn monthly_unit_is_monthly_and_no_cadence_evidence_keys_nothing() {
    let got = meta(usize::MAX);
    // pa_meta_m1 has no series section: no frequency key at all.
    assert!(
        got.contains(
            "{\"index\":2,\"format\":\"ibkr-portfolio-csv\",\"accounts\":[\"AAA0000001\"],\
             \"from\":\"2026-01-01\",\"to\":\"2026-12-15\",\"period\":null,\
             \"when_generated\":null,\"currency\":\"USD\",\"consolidated\":true}"
        ),
        "{got}"
    );
    // pa_full_m1 prints YYYYMM series labels.
    assert!(
        got.contains("\"currency\":\"USD\",\"frequency\":\"monthly\",\"consolidated\":true}]"),
        "{got}"
    );
}

#[test]
fn other_families_get_no_new_keys() {
    let got = meta_over(&["daily_sample.csv"], 997);
    assert!(!got.contains("\"frequency\""), "{got}");
    assert!(!got.contains("\"consolidated\""), "{got}");
}

#[test]
fn chunk_invariance() {
    let want = meta(usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(meta(size), want, "chunk size {size}");
    }
}
