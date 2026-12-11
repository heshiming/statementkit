//! PA detail rows inherit the unit's account (no Account column) and
//! the pay date; an entity rollup attributes honestly to `unknown`.

use statementkit::Session;

fn report(files: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["dividends", "financing-legs", "income"]).expect("targets exist");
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

const NOCOL: &str = "pa_nocol_m1.csv";
const ENTITY: &str = "pa_entity_m1.csv";

#[test]
fn member_rows_inherit_the_introduction_account() {
    let r = report(&[NOCOL, ENTITY], 7);
    assert!(r.contains("\"account\":\"U77700001\""), "{r}");
    // PA Dividends prints no Date column: the pay date reaches year
    assert!(!r.contains("\"year\":\"????\""), "{r}");
    assert!(
        r.contains("\"account\":\"U77700001\",\"year\":\"2026\",\"dividends\":400"),
        "{r}"
    );
    assert!(r.contains("\"rows\":3,\"net\":500"), "{r}");
    // the funder id in description free-text is never attributed
    assert!(!r.contains("U88800002"), "{r}");
    assert!(!r.contains("\"account\":\"\""), "{r}");
}

#[test]
fn entity_scope_stays_unknown() {
    let r = report(&[ENTITY], 7);
    assert!(r.contains("\"account\":\"unknown\""), "{r}");
    // the entity name belongs in meta, never in a target's account key
    let targets = r.split(",\"meta\":").next().unwrap_or(&r);
    assert!(!targets.contains("Capital Partners"), "{targets}");
}

#[test]
fn chunk_invariance() {
    for files in [&[NOCOL][..], &[ENTITY][..], &[NOCOL, ENTITY][..]] {
        let whole = report(files, usize::MAX);
        for size in [1usize, 31, 4096] {
            assert_eq!(report(files, size), whole, "files {files:?} chunk {size}");
        }
    }
}
