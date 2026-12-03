//! End-to-end tests of the CLI through `run`, using the fixtures. Samples are inert data.

use web_perf_budget_review::{Outcome, run};

fn fx(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn run_args(args: &[&str]) -> Outcome {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    run(&owned)
}

const HEAVY_MD: &str = "# Web performance budget review\n\nFound 1 finding(s).\n\n| Rule | Subject | Message |\n|---|---|---|\n| SK072-R01 | page | page weight is 4194304 bytes, above the budget of 2000000 bytes |\n\nINP is not measured in the lab; TBT is used as the indicator.\n";

#[test]
fn heavy_report_gives_r01_and_exit_1() {
    let report = fx("heavy.json");
    let out = run_args(&["check", &report, "--format", "md"]);
    assert_eq!(out.code, 1);
    assert_eq!(out.stdout, HEAVY_MD);
    assert_eq!(out.stderr, "");
    let budget = fx("budget-tight.json");
    let out = run_args(&["check", &report, "--budget", &budget]);
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("\"rule\": \"SK072-R01\""));
}

#[test]
fn good_report_and_page_give_exit_0() {
    let report = fx("good.json");
    let page = fx("good.html");
    for format in ["json", "md"] {
        let out = run_args(&["check", &report, "--html", &page, "--format", format]);
        assert_eq!(out.code, 0, "{}", out.stdout);
    }
    let out = run_args(&["check", &report]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"count\": 0"));
}

#[test]
fn bad_inputs_trigger_every_rule() {
    let report = fx("slow.json");
    let page = fx("bad.html");
    let budget = fx("budget-tight.json");
    let out = run_args(&["check", &report, "--html", &page, "--budget", &budget]);
    assert_eq!(out.code, 1);
    for rule in [
        "SK072-R01",
        "SK072-R02",
        "SK072-R03",
        "SK072-R04",
        "SK072-R05",
        "SK072-R06",
        "SK072-R07",
    ] {
        assert!(out.stdout.contains(rule), "missing {rule}");
    }
    assert!(out.stdout.contains("/js/async-loader.js"));
    assert!(out.stdout.contains("/site.css"));
}

#[test]
fn output_is_identical_across_runs() {
    let report = fx("slow.json");
    let page = fx("bad.html");
    for format in ["json", "md"] {
        let args = ["check", &report, "--html", &page, "--format", format];
        assert_eq!(run_args(&args), run_args(&args));
    }
}

#[test]
fn invalid_input_gives_exit_2() {
    let cases: Vec<Vec<String>> = vec![
        vec!["check".into(), fx("invalid.json")],
        vec!["check".into(), fx("missing.json")],
        vec!["check".into(), fx("")],
        vec![
            "check".into(),
            fx("good.json"),
            "--budget".into(),
            fx("bad-budget.json"),
        ],
        vec![
            "check".into(),
            fx("good.json"),
            "--html".into(),
            fx("missing.html"),
        ],
        vec!["propose".into(), fx("invalid.json")],
    ];
    for case in cases {
        let out = run(&case);
        assert_eq!(out.code, 2, "{case:?}");
        assert_eq!(out.stdout, "");
        assert!(out.stderr.starts_with("error ["));
    }
}

#[test]
fn usage_errors_give_exit_2() {
    let good = fx("good.json");
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["frobnicate"],
        vec!["check"],
        vec!["check", &good, "extra"],
        vec!["check", &good, "--format", "xml"],
        vec!["check", &good, "--format"],
        vec!["check", &good, "--verbose", "1"],
        vec!["propose"],
        vec!["propose", &good, "--format", "md"],
        vec!["propose", &good, "--headroom", "abc"],
        vec!["propose", &good, "--headroom", "-5"],
    ];
    for case in cases {
        let out = run_args(&case);
        assert_eq!(out.code, 2, "{case:?}");
        assert!(out.stderr.contains("usage:"), "{case:?}");
    }
}

#[test]
fn help_prints_usage_with_exit_0() {
    for flag in ["--help", "-h"] {
        let out = run_args(&[flag]);
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("perf-budget check"));
    }
}

#[test]
fn propose_writes_a_budget_the_report_then_passes() {
    let report = fx("slow.json");
    let out = run_args(&["propose", &report, "--headroom", "10"]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("\"total_bytes\": 4613735"));
    assert_eq!(out, run_args(&["propose", &report]));
    let default_budget = run_args(&["propose", &fx("good.json"), "--headroom", "0"]);
    assert_eq!(default_budget.code, 0);
}
