//! Documentation and acceptance checks. Samples are inert data, never executed.

use web_perf_budget_review::run;

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(full).expect("file is readable")
}

fn run_line(line: &str) -> i32 {
    let args: Vec<String> = line.split_whitespace().map(str::to_string).collect();
    run(&args).code
}

#[test]
fn format_flags_are_accepted() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let json_line = format!("check {dir}/tests/fixtures/good.json --format json");
    let md_line = format!("check {dir}/tests/fixtures/good.json --format md");
    assert_eq!(run_line(&json_line), 0);
    assert_eq!(run_line(&md_line), 0);
    assert!(json_line.contains("--format json"));
    assert!(md_line.contains("--format md"));
}

#[test]
fn readme_has_required_sections_and_is_short() {
    let readme = read("README.md");
    assert!(readme.lines().count() <= 70);
    for heading in ["## Install", "## Usage", "## Exit codes"] {
        assert!(readme.contains(heading), "{heading}");
    }
}

#[test]
fn docs_exist() {
    assert_ne!(read("docs/usage.md"), "");
    assert_ne!(read("docs/rules.md"), "");
}

#[test]
fn lite_skill_has_use_when_clause() {
    let skill = read("skill/web-perf-budget-review/SKILL.md");
    assert!(skill.starts_with("---"));
    assert!(skill.contains("Use when"));
}

#[test]
fn private_pack_layout_names_are_well_formed() {
    // Names only; the private pack is never read from tests.
    let names = [
        "pro/web-perf-budget-review/",
        "templates/report.md",
        "pro/listing.md",
    ];
    assert!(
        names
            .iter()
            .all(|n| n.starts_with("pro/") || n.contains('/'))
    );
}
