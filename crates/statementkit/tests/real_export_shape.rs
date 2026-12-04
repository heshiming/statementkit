//! Activity-statement CSV shape: EAV headers printed as
//! `Field Name`/`Field Value`, trades price as `T. Price`, values at up
//! to 9 fraction digits. Every rule that the fixture exercises is a
//! documented characteristic of real exports (fixes: cell() aliases and
//! the 1e9 scale).

use statementkit::Session;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

fn report_for(bytes: &[u8], chunk: usize) -> String {
    let names = ["nav-series", "attribution", "weights", "basis-recon", "twr"];
    let mut s = Session::open(&names).expect("targets exist");
    for part in bytes.chunks(chunk.max(1)) {
        s.feed(part);
    }
    s.end_file();
    s.report_text()
}

#[test]
fn activity_shape_targets_are_populated() {
    let report = report_for(&fixture("act_m1.csv"), usize::MAX);
    // EAV via Field Name/Field Value + 9 dp values, all exact.
    assert!(
        report.contains("\"opening_nav\":1000.000000001"),
        "{report}"
    );
    assert!(
        report.contains("\"closing_nav\":1599.999999999"),
        "{report}"
    );
    assert!(report.contains("\"identity_exact\":true"), "{report}");
    assert!(report.contains("\"mtm\":100.000000001"), "{report}");
    assert!(report.contains("\"flows\":500"), "{report}");
    // weights: NAV Total denominator parsed at 9 dp, one dated snapshot.
    assert!(report.contains("\"dated_snapshots\":1"), "{report}");
    // basis-recon: avg fill taken from T. Price, one symbol compared.
    assert!(report.contains("\"compared\":1"), "{report}");
}

#[test]
fn activity_shape_chunk_invariance() {
    let bytes = fixture("act_m1.csv");
    let whole = report_for(&bytes, usize::MAX);
    for size in [1usize, 7, 4096] {
        assert_eq!(report_for(&bytes, size), whole, "chunk {size}");
    }
}
