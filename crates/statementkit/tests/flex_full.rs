//! Full-vocabulary fixture gate: `flex_full.xml` carries every frozen
//! table element and attribute, projects every non-empty section, and
//! parses clean at any chunk split.

use statementkit::flexmap;
use statementkit::xml::{Event, Parser};
use statementkit::{FileSummary, Session};

fn fixture() -> Vec<u8> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/flex_full.xml");
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

type Opens = Vec<(String, Vec<String>)>;
type Sections = Vec<(String, bool)>;

/// (element, attrs) per start tag, plus the section elements (children
/// of one `FlexStatement`) with their row/attr emptiness.
fn scan(data: &[u8]) -> (Opens, Sections, usize) {
    let mut p = Parser::default();
    let mut stack: Vec<String> = Vec::new();
    let mut opens = Vec::new();
    let mut sections = Vec::new();
    let mut bad = 0;
    p.feed(data, &mut |e| match e {
        Event::Open(el) => {
            let attrs: Vec<String> = el.attrs.iter().map(|(k, _)| k.clone()).collect();
            if stack.last().map(String::as_str) == Some("FlexStatement") {
                sections.push((el.name.clone(), !attrs.is_empty() || !el.self_closed));
            }
            opens.push((el.name.clone(), attrs));
            if !el.self_closed {
                stack.push(el.name.clone());
            }
        }
        Event::Close(name) => {
            debug_assert_eq!(stack.pop().as_deref(), Some(name.as_str()));
        }
        Event::Bad => bad += 1,
    });
    p.finish(&mut |e| {
        if let Event::Bad = e {
            bad += 1;
        }
    });
    (opens, sections, bad)
}

fn files_of(data: &[u8], chunk: usize) -> Vec<FileSummary> {
    let mut s = Session::new();
    for part in data.chunks(chunk.max(1)) {
        s.feed(part);
    }
    s.end_file();
    s.files().to_vec()
}

#[test]
fn fixture_covers_every_frozen_name() {
    let (opens, _, bad) = scan(&fixture());
    assert_eq!(bad, 0, "fixture must parse clean");
    let els: std::collections::HashSet<&str> = opens.iter().map(|(e, _)| e.as_str()).collect();
    let attrs: std::collections::HashSet<&str> = opens
        .iter()
        .flat_map(|(_, a)| a.iter().map(String::as_str))
        .collect();
    for (el, _) in flexmap::section_entries() {
        assert!(els.contains(el), "fixture misses element {el}");
    }
    for (a, _) in flexmap::field_entries() {
        assert!(attrs.contains(a), "fixture misses attribute {a}");
    }
}

#[test]
fn fixture_uses_only_frozen_names() {
    let (opens, _, _) = scan(&fixture());
    for (el, attrs) in opens {
        // Response wrappers are structural, not sections.
        let wrapper = matches!(
            &el[..],
            "FlexQueryResponse" | "FlexStatements" | "FlexStatement"
        );
        assert!(
            wrapper || flexmap::known_section(&el),
            "unmapped element {el}"
        );
        for a in attrs {
            assert!(flexmap::known_field(&a), "unmapped attribute {a}");
        }
    }
}

#[test]
fn every_nonempty_section_projects_and_counters_stay_clean() {
    let data = fixture();
    let (_, sections, _) = scan(&data);
    let files = files_of(&data, 4096);
    assert_eq!(files.len(), 1, "one statement block, one unit");
    let f = &files[0];
    assert_eq!(
        (f.bad_rows, f.short_rows, f.orphan_rows, f.other_rows),
        (0, 0, 0, 0)
    );
    for key in [
        "Account",
        "Account ID",
        "Currency",
        "Period From",
        "Period To",
        "Period Kind",
        "When Generated",
        "Period",
    ] {
        assert!(f.meta.iter().any(|(k, _)| k == key), "meta misses {key}");
    }
    let titles: std::collections::HashSet<&str> =
        f.sections.iter().map(|s| s.title.as_str()).collect();
    for (el, nonempty) in sections {
        let title = flexmap::section_title(&el);
        let title = if title == "Change in NAV" {
            "Change in Combined NAV".to_string()
        } else {
            title
        };
        if nonempty {
            assert!(
                titles.contains(title.as_str()),
                "section {title} absent from report"
            );
        } else {
            assert!(
                !titles.contains(title.as_str()),
                "empty template {title} leaked rows"
            );
        }
    }
}

#[test]
fn full_fixture_is_chunk_invariant() {
    let data = fixture();
    let whole = files_of(&data, data.len());
    for size in [1usize, 7, 997, 65536] {
        assert_eq!(files_of(&data, size), whole, "chunk size {size} differs");
    }
}

#[test]
fn trades_leg_parses_every_fill_stamp() {
    // S1: the fixture carries the observed WebService `YYYYMMDD;HHMMSS`
    // form; no Trade row may fall to the unparsable-stamp note.
    let mut s = Session::open(&["trades"]).expect("target exists");
    s.feed(&fixture());
    s.end_file();
    let report = s.report_text();
    assert!(report.contains("\"fills\":2"), "{report}");
    assert!(
        !report.contains("rows with unparsable stamp or quantity"),
        "{report}"
    );
}
