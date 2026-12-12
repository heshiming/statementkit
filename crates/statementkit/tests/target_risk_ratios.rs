//! `risk-ratios` target tests.

use statementkit::{Session, SessionError};

fn dense_names() -> Vec<String> {
    let mut names: Vec<String> = (1..=4).map(|i| format!("risk_d{i}.csv")).collect();
    names.extend((1..=28).map(|i| format!("curve_d{i:02}.csv")));
    names.extend(["risk_m1.csv".into(), "risk_m2.csv".into()]);
    names
}

fn report_files(names: &[String], rf: Option<&str>) -> String {
    let spec = match rf {
        Some(v) => format!("risk-ratios?rf={v}"),
        None => "risk-ratios".to_string(),
    };
    let mut s = Session::open(&[spec.as_str()]).expect("target exists");
    for name in names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(97) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

/// Number of the first record (daily) after `key`.
fn num_of(report: &str, key: &str) -> f64 {
    let at = report.find(key).expect(key) + key.len();
    let tail = &report[at..];
    let end = tail.find([',', '}', ']']).expect("number end");
    tail[..end].parse().expect("number")
}

#[test]
fn dense_curve_matches_vector() {
    let report = report_files(&dense_names(), None);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/risk_ratios.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    for frag in want.lines() {
        assert!(report.contains(frag), "missing {frag} in {report}");
    }
    assert!(!report.contains("\"rf\":"), "default rf is not echoed");
    assert!(!report.contains("NaN"), "non-finite number in dense report");
    assert!(
        !report.contains("Infinity"),
        "non-finite number in dense report"
    );
}

#[test]
fn thin_samples_render_null_not_confident_numbers() {
    let thin: Vec<String> = (1..=4).map(|i| format!("risk_d{i}.csv")).collect();
    let report = report_files(&thin, None);
    // daily: 3 returns, one negative deviation -> sortino floor;
    // cumulative return is negative -> calmar null.
    assert!(report.contains("\"sortino_annualized\":null"), "{report}");
    assert!(report.contains("\"calmar\":null"), "{report}");
    assert!(report.contains("\"sharpe_annualized\":"), "{report}");
}

#[test]
fn rf_echo_shifts_sharpe_by_exactly_minus_rf_over_vol() {
    let names = dense_names();
    let base = report_files(&names, None);
    let rf = report_files(&names, Some("0.03"));
    assert!(rf.contains("\"rf\":0.03"), "{rf}");
    let vol = num_of(&base, "\"volatility_annualized\":");
    let s0 = num_of(&base, "\"sharpe_annualized\":");
    let s1 = num_of(&rf, "\"sharpe_annualized\":");
    let want = s0 - 0.03 / vol;
    assert!((s1 - want).abs() < 2e-6, "sharpe {s1} vs {want}");
    // rf moves only the rf-bearing ratios: vol itself is untouched.
    assert_eq!(vol, num_of(&rf, "\"volatility_annualized\":"));
}

#[test]
fn bad_rf_is_rejected() {
    for spec in [
        "risk-ratios?rf=0.6",
        "risk-ratios?rf=-0.6",
        "risk-ratios?rf=abc",
    ] {
        let e = match Session::open(&[spec]) {
            Err(SessionError::BadSpec(r)) => r,
            other => {
                drop(other.ok());
                panic!("expected BadSpec for {spec}");
            }
        };
        assert!(e.contains("rf"), "{spec}: {e}");
        assert!(e.contains("accepts: rf"), "{spec}: {e}");
    }
}
