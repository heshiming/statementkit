//! `tail-risk` target tests.

use statementkit::{Session, SessionError};

fn names() -> Vec<String> {
    let mut names: Vec<String> = (1..=4).map(|i| format!("risk_d{i}.csv")).collect();
    names.extend((1..=28).map(|i| format!("curve_d{i:02}.csv")));
    names
}

fn report(spec: &str, extra: Option<&str>) -> String {
    let full = match extra {
        Some(q) => format!("{spec}?{q}"),
        None => spec.to_string(),
    };
    let mut s = Session::open(&[full.as_str()]).expect("target exists");
    for name in names() {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(131) {
            s.feed(part);
        }
        s.end_file();
    }
    s.feed(
        &std::fs::read(format!(
            "{}/../../tests/fixtures/risk_m1.csv",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("fixture missing"),
    );
    s.end_file();
    s.report_text()
}

/// Number after the first occurrence of `key`.
fn num_of(report: &str, key: &str) -> f64 {
    let at = report.find(key).expect(key) + key.len();
    let tail = &report[at..];
    let end = tail.find([',', '}', ']']).expect("number end");
    tail[..end].parse().expect("number")
}

#[test]
fn curve_matches_vector() {
    let report = report("tail-risk", None);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/tail_risk.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    for frag in want.lines() {
        assert!(report.contains(frag), "missing {frag} in {report}");
    }
    assert!(!report.contains("\"rf\":"), "default rf is not echoed");
    assert!(
        !report.contains("\"horizon\":"),
        "default horizon is not echoed"
    );
}

#[test]
fn alpha_adds_a_level_and_dedups() {
    let base = report("tail-risk", None);
    assert_eq!(base.matches("\"alpha\":").count(), 4, "{base}"); // 2 levels x 2 frequencies
    let added = report("tail-risk", Some("alpha=0.9"));
    assert!(added.contains("\"alpha\":0.9,"), "{added}");
    assert_eq!(added.matches("\"alpha\":").count(), 6, "{added}");
    let dup = report("tail-risk", Some("alpha=0.99"));
    assert_eq!(dup.matches("\"alpha\":").count(), 4, "{dup}");
}

#[test]
fn horizon_scales_magnitude_ratios_by_sqrt_h() {
    let base = report("tail-risk", None);
    let h = report("tail-risk", Some("horizon=10"));
    assert!(h.contains("\"horizon\":10"), "{h}");
    let sh = (10.0f64).sqrt();
    for key in [
        "\"var_hist_ratio\":",
        "\"cvar_hist_ratio\":",
        "\"var_norm_ratio\":",
        "\"var_cf_ratio\":",
        "\"var_amount\":",
        "\"cvar_amount\":",
    ] {
        let scaled = num_of(&h, key);
        let want = num_of(&base, key) * sh;
        assert!(
            (scaled - want).abs() <= 1e-5 * want.abs() + 1e-4,
            "{key}: {scaled} vs {want}"
        );
    }
    // shape measures are unscaled
    for key in ["\"tail_ratio\":", "\"skew\":", "\"excess_kurtosis\":"] {
        assert_eq!(num_of(&h, key), num_of(&base, key), "{key}");
    }
}

#[test]
fn bad_knobs_are_rejected() {
    for spec in [
        "tail-risk?alpha=0.5",
        "tail-risk?alpha=0.999",
        "tail-risk?horizon=0",
        "tail-risk?horizon=2.5",
        "tail-risk?horizon=253",
    ] {
        match Session::open(&[spec]) {
            Err(SessionError::BadSpec(r)) => {
                assert!(r.contains("alpha") || r.contains("horizon"), "{spec}: {r}")
            }
            _ => panic!("expected BadSpec for {spec}"),
        }
    }
}
