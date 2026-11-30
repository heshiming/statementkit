//! Target-spec parameter grammar tests (knob plumbing, step 1).

use statementkit::{Session, SessionError};

fn bad(names: &[&str]) -> String {
    match Session::open(names) {
        Err(SessionError::BadSpec(reason)) => reason,
        Err(e) => panic!("expected BadSpec, got {e}"),
        Ok(_) => panic!("expected BadSpec, got Ok"),
    }
}

#[test]
fn knob_on_knobless_target_names_the_accepted_set() {
    let reason = bad(&["income?rf=0.03"]);
    assert!(reason.contains("'income?rf=0.03'"), "{reason}");
    assert!(reason.contains("unknown knob 'rf'"), "{reason}");
    assert!(reason.contains("accepts no knobs"), "{reason}");
}

#[test]
fn bad_values_are_rejected_not_coerced() {
    for v in ["abc", "NaN", "(0.5)", "5%", "1,000", "USD 0.5", "0.5.1", ""] {
        let reason = bad(&[&format!("income?rf={v}")]);
        assert!(reason.contains("rf"), "{v}: {reason}");
    }
}

#[test]
fn key_grammar_and_query_shape() {
    assert!(bad(&["income?RF=0.03"]).contains("not snake_case"));
    assert!(bad(&["income?rf"]).contains("not k=v"));
    assert!(bad(&["income?"]).contains("empty query"));
    assert!(bad(&["income?rf=0.1&rf=0.2"]).contains("given twice"));
}

#[test]
fn duplicate_base_names_are_rejected() {
    let reason = bad(&["income", "income"]);
    assert!(reason.contains("duplicate target 'income'"), "{reason}");
    assert!(reason.contains("'income' and 'income'"), "{reason}");
}

#[test]
fn unknown_name_message_is_unchanged() {
    let e = match Session::open(&["nope"]) {
        Err(e) => e,
        Ok(_) => panic!("expected unknown target error"),
    };
    assert!(e.to_string().starts_with("unknown targets: nope;"), "{e}");
}

#[test]
fn plain_names_still_open() {
    let _s = Session::open(&["income", "trades", "risk-series"]).expect("opens");
}
