//! Tests of the public API, from outside the crate. Samples are inert data, never executed.

use proptest::prelude::*;

// Its own import group: rustfmt sorts imports within a group.
use web_perf_budget_review::json::{self, Json, MAX_INPUT_BYTES};
use web_perf_budget_review::{Budget, Error, Finding, check, propose, render_json, render_md};

const EMPTY: &str = r#"{"audits":{}}"#;

fn audits(body: &str) -> String {
    format!("{{\"finalUrl\":\"https://example.com/\",\"audits\":{{{body}}}}}")
}

#[derive(Debug)]
struct Ids(Vec<&'static str>);

impl Ids {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl PartialEq<Vec<&'static str>> for Ids {
    fn eq(&self, other: &Vec<&'static str>) -> bool {
        &self.0 == other
    }
}

impl PartialEq<[&'static str]> for Ids {
    fn eq(&self, other: &[&'static str]) -> bool {
        self.0.as_slice() == other
    }
}

fn rules(report: &str, html: Option<&str>, budget: &Budget) -> Ids {
    Ids(check(report, html, budget)
        .expect("check succeeds")
        .iter()
        .map(|f| f.rule)
        .collect())
}

fn only(report: &str, html: Option<&str>) -> Ids {
    rules(report, html, &Budget::default())
}

fn head(inner: &str) -> String {
    format!("<html><head>{inner}</head><body></body></html>")
}

#[test]
fn r01_flags_heavy_pages_and_passes_light_ones() {
    let budget = Budget::from_json(r#"{"total_bytes":2000000}"#).unwrap();
    let heavy = audits(r#""total-byte-weight":{"numericValue":4194304}"#);
    assert_eq!(rules(&heavy, None, &budget), vec!["SK072-R01"]);
    let light = audits(r#""total-byte-weight":{"numericValue":1500000}"#);
    assert!(rules(&light, None, &budget).is_empty());
}

#[test]
fn r01_falls_back_to_summing_network_requests() {
    let heavy = audits(
        r#""network-requests":{"details":{"items":[{"url":"https://example.com/a","resourceType":"Other","transferSize":1500000},{"url":"https://example.com/b","resourceType":"Other","transferSize":1500000}]}}"#,
    );
    assert_eq!(only(&heavy, None), vec!["SK072-R01"]);
}

#[test]
fn r02_flags_png_savings_and_image_bytes() {
    let png = audits(
        r#""modern-image-formats":{"details":{"items":[{"url":"https://example.com/hero.png","wastedBytes":150000}]}}"#,
    );
    assert_eq!(only(&png, None), vec!["SK072-R02"]);
    let small = audits(
        r#""modern-image-formats":{"details":{"items":[{"url":"https://example.com/a.png","wastedBytes":1000}]}}"#,
    );
    assert!(only(&small, None).is_empty());
    let big = audits(
        r#""network-requests":{"details":{"items":[{"url":"https://example.com/a.jpg","resourceType":"Image","transferSize":1500000}]}}"#,
    );
    assert_eq!(only(&big, None), vec!["SK072-R02"]);
    let ok = audits(
        r#""network-requests":{"details":{"items":[{"url":"https://example.com/a.jpg","resourceType":"Image","transferSize":1000}]}}"#,
    );
    assert!(only(&ok, None).is_empty());
}

#[test]
fn r03_flags_font_face_without_font_display() {
    let bad = head(r#"<style>@font-face{font-family:"Inter";src:url(a.woff2)}</style>"#);
    assert_eq!(only(EMPTY, Some(&bad)), vec!["SK072-R03"]);
    let good = head(
        r#"<style>@font-face{font-family:"Inter";src:url(a.woff2);font-display:swap}</style>"#,
    );
    assert!(only(EMPTY, Some(&good)).is_empty());
}

#[test]
fn r03_flags_too_many_families() {
    let mut css = String::new();
    for name in ["A", "B", "C", "D"] {
        css.push_str("@font-face { font-family: '");
        css.push_str(name);
        css.push_str("'; font-display: swap; src: url(");
        css.push_str(name);
        css.push_str(".woff2); }");
    }
    let page = head(&format!("<style>{css}</style>"));
    assert_eq!(only(EMPTY, Some(&page)), vec!["SK072-R03"]);
    let relaxed = Budget::from_json(r#"{"font_families":4}"#).unwrap();
    assert!(rules(EMPTY, Some(&page), &relaxed).is_empty());
    let unnamed = head("<style>@font-face{src:url(a.woff2)}</style>");
    assert_eq!(only(EMPTY, Some(&unnamed)), vec!["SK072-R03"]);
    let unterminated = head("<style>@font-face{font-family:A");
    assert_eq!(only(EMPTY, Some(&unterminated)), vec!["SK072-R03"]);
}

#[test]
fn r04_flags_blocking_scripts_in_head() {
    let cases = [
        r#"<script src="/app.js"></script>"#,
        r#"<script src="/js/async-loader.js"></script>"#,
        r#"<script src="/js/deferred.js" class="async"></script>"#,
    ];
    for case in cases {
        assert_eq!(only(EMPTY, Some(&head(case))), vec!["SK072-R04"], "{case}");
    }
}

#[test]
fn r04_passes_non_blocking_scripts() {
    let cases = [
        r#"<script src="/a.js" defer></script>"#,
        r#"<script src="/a.js" async></script>"#,
        r#"<script src="/a.js" type="module"></script>"#,
        r"<script>var inline = 1;</script>",
        r#"<!-- <script src="/a.js"></script> -->"#,
        r#"<script>var s = "<script src=x></script>";</script>"#,
    ];
    for case in cases {
        assert!(only(EMPTY, Some(&head(case))).is_empty(), "{case}");
    }
    let body = "<html><head></head><body><script src=\"/late.js\"></script></body></html>";
    assert!(only(EMPTY, Some(body)).is_empty());
}

#[test]
fn r04_detects_blocking_stylesheets_from_html_alone() {
    let blocking = [
        r#"<link rel="stylesheet" href="/a.css">"#,
        r"<link rel=stylesheet href=/a.css media=screen>",
        r#"<LINK REL="Stylesheet" HREF="/a.css" />"#,
    ];
    for case in blocking {
        assert_eq!(only(EMPTY, Some(&head(case))), vec!["SK072-R04"], "{case}");
    }
    let fine = [
        r#"<link rel="stylesheet" href="/a.css" media="print">"#,
        r#"<link rel="preload" href="/a.css" as="style">"#,
        r#"<link rel="stylesheet" href="/a.css" onload="this.media='all'">"#,
        r#"<link rel="alternate stylesheet" href="/a.css">"#,
        r#"<link rel="stylesheet">"#,
        r#"<link rel="icon" href="/f.ico">"#,
    ];
    for case in fine {
        assert!(only(EMPTY, Some(&head(case))).is_empty(), "{case}");
    }
}

#[test]
fn r04_reads_the_lighthouse_audit_and_deduplicates() {
    let report = audits(
        r#""render-blocking-resources":{"details":{"items":[{"url":"/app.js","wastedMs":300},{"url":"/b.css"}]}}"#,
    );
    assert_eq!(only(&report, None), vec!["SK072-R04", "SK072-R04"]);
    let page = head(r#"<script src="/app.js"></script>"#);
    assert_eq!(only(&report, Some(&page)), vec!["SK072-R04", "SK072-R04"]);
    let clean = audits(r#""render-blocking-resources":{"details":{"items":[]}}"#);
    assert!(only(&clean, None).is_empty());
}

#[test]
fn r05_flags_lazy_and_unprioritised_lcp_images() {
    let lazy = "<body><img src=\"/hero.png\" loading=\"lazy\" fetchpriority=\"high\"></body>";
    assert_eq!(only(EMPTY, Some(lazy)), vec!["SK072-R05"]);
    let plain = "<body><img src=\"/hero.png\"></body>";
    assert_eq!(only(EMPTY, Some(plain)), vec!["SK072-R05"]);
    let both = "<body><img data-src=\"/h.png\" loading=LAZY></body>";
    assert_eq!(only(EMPTY, Some(both)), vec!["SK072-R05", "SK072-R05"]);
    let anonymous = "<body><img loading=\"lazy\" fetchpriority=\"high\"></body>";
    assert_eq!(only(EMPTY, Some(anonymous)), vec!["SK072-R05"]);
}

#[test]
fn r05_passes_prioritised_images_and_picks_the_prioritised_candidate() {
    let good = "<body><img src=\"/hero.avif\" fetchpriority=\"high\"></body>";
    assert!(only(EMPTY, Some(good)).is_empty());
    let second = "<body><img src=\"/logo.png\" loading=\"lazy\"><img src=\"/hero.avif\" fetchpriority=\"high\"></body>";
    assert!(only(EMPTY, Some(second)).is_empty());
    assert!(only(EMPTY, Some("<body>no images</body>")).is_empty());
}

#[test]
fn r06_flags_metrics_above_the_budget() {
    let slow = audits(
        r#""largest-contentful-paint":{"numericValue":4000},"cumulative-layout-shift":{"numericValue":0.3},"total-blocking-time":{"numericValue":600}"#,
    );
    assert_eq!(only(&slow, None), vec!["SK072-R06"; 3]);
    let edge = audits(
        r#""largest-contentful-paint":{"numericValue":2500},"cumulative-layout-shift":{"numericValue":0.1},"total-blocking-time":{"numericValue":200}"#,
    );
    assert!(only(&edge, None).is_empty());
}

#[test]
fn r07_flags_third_party_javascript() {
    let item = |host: &str| {
        audits(&format!(
            "\"network-requests\":{{\"details\":{{\"items\":[{{\"url\":\"https://{host}/lib.js\",\"resourceType\":\"Script\",\"transferSize\":300000}}]}}}}"
        ))
    };
    assert_eq!(
        only(&item("cdn.example.net"), None),
        vec!["SK072-R07", "SK072-R01"][..1]
    );
    assert!(only(&item("example.com"), None).is_empty());
    let no_host = r#"{"audits":{"network-requests":{"details":{"items":[{"url":"https://cdn.example.net/lib.js","resourceType":"Script","transferSize":300000}]}}}}"#;
    assert!(only(no_host, None).is_empty());
}

#[test]
fn invalid_reports_are_rejected_with_stable_codes() {
    let code = |text: &str| check(text, None, &Budget::default()).unwrap_err().code();
    assert_eq!(code("{\"audits\": "), "invalid_json");
    assert_eq!(code("[]"), "invalid_input");
    assert_eq!(code(r#"{"audits":5}"#), "invalid_input");
    let huge = " ".repeat(MAX_INPUT_BYTES + 1);
    assert_eq!(code(&huge), "too_large");
    let err = check(EMPTY, Some(&huge), &Budget::default()).unwrap_err();
    assert_eq!(err.code(), "too_large");
    assert!(matches!(err, Error::TooLarge(_)));
}

#[test]
fn budgets_are_validated() {
    let budget = Budget::from_json(r#"{"lcp_ms":3000,"unknown":true}"#).unwrap();
    assert!(budget.lcp_ms > 2999.0 && budget.lcp_ms < 3001.0);
    assert!(budget.total_bytes > 1_999_999.0);
    assert_eq!(
        Budget::from_json(r#"{"lcp_ms":"fast"}"#)
            .unwrap_err()
            .code(),
        "invalid_input"
    );
    assert_eq!(
        Budget::from_json(r#"{"cls":-1}"#).unwrap_err().code(),
        "invalid_input"
    );
    assert_eq!(
        Budget::from_json("[1]").unwrap_err().code(),
        "invalid_input"
    );
    assert_eq!(Budget::from_json("{").unwrap_err().code(), "invalid_json");
}

#[test]
fn propose_creates_a_valid_budget_that_the_report_passes() {
    let report = audits(
        r#""total-byte-weight":{"numericValue":4194304},"largest-contentful-paint":{"numericValue":4000},"cumulative-layout-shift":{"numericValue":0.3},"total-blocking-time":{"numericValue":600},"network-requests":{"details":{"items":[{"url":"https://example.com/a.png","resourceType":"Image","transferSize":1500000},{"url":"https://cdn.example.net/lib.js","resourceType":"Script","transferSize":300000}]}}"#,
    );
    let text = propose(&report, 10.0).unwrap();
    assert!(text.contains("\"total_bytes\": 4613735"));
    let budget = Budget::from_json(&text).unwrap();
    assert!(rules(&report, None, &budget).is_empty());
    let defaults = propose(EMPTY, 10.0).unwrap();
    assert_eq!(Budget::from_json(&defaults).unwrap(), Budget::default());
}

#[test]
fn propose_rejects_bad_headroom_and_reports() {
    for headroom in [-1.0, 1001.0, f64::NAN, f64::INFINITY] {
        assert_eq!(propose(EMPTY, headroom).unwrap_err().code(), "usage");
    }
    assert_eq!(propose("{}", 10.0).unwrap_err().code(), "invalid_input");
}

#[test]
fn renderers_escape_and_are_stable() {
    let finding = Finding {
        rule: "SK072-R01",
        subject: "a\"b\\c\n\r\t\u{1}".to_string(),
        message: "x|y\nz".to_string(),
    };
    let json_text = render_json(std::slice::from_ref(&finding));
    assert!(json_text.contains(r#"a\"b\\c\n\r\t\u0001"#));
    assert!(json::parse(&json_text).is_ok());
    let md = render_md(std::slice::from_ref(&finding));
    assert!(md.contains("x\\|y z"));
    assert_eq!(render_json(&[]), render_json(&[]));
    assert!(render_json(&[]).contains("\"count\": 0"));
    assert!(render_md(&[]).contains("No findings."));
}

#[test]
fn errors_display_a_clipped_message_with_a_code() {
    let error = Error::Json("x".repeat(500));
    assert_eq!(error.to_string().len(), 200);
    let codes = [
        (Error::Usage(String::new()), "usage"),
        (Error::Json(String::new()), "invalid_json"),
        (Error::Input(String::new()), "invalid_input"),
        (Error::Io(String::new()), "io"),
        (Error::TooLarge(String::new()), "too_large"),
    ];
    for (error, code) in codes {
        assert_eq!(error.code(), code);
    }
}

#[test]
fn json_reader_handles_the_grammar() {
    let value = json::parse(
        r#"{"a":"\u00e9\ud83d\ude00\n\t\"x\/\b\f\r\\","b":[1,-2.5e1,true,false,null],"c":{}}"#,
    )
    .unwrap();
    assert_eq!(
        value.get("a").and_then(Json::as_str),
        Some("\u{e9}\u{1F600}\n\t\"x/\u{8}\u{c}\r\\")
    );
    let list = value.get("b").and_then(Json::as_array).unwrap();
    assert_eq!(list.len(), 5);
    assert_eq!(list[0].as_f64(), Some(1.0));
    assert_eq!(list[2], Json::Bool(true));
    assert_eq!(list[4], Json::Null);
    assert_eq!(value.get("c"), Some(&Json::Obj(Vec::new())));
    assert!(value.path(&["c", "d"]).is_none());
    assert!(value.get("a").and_then(Json::as_f64).is_none());
    assert!(Json::Null.get("a").is_none());
    assert!(Json::Null.as_str().is_none());
    assert!(Json::Null.as_array().is_none());
    let lone = json::parse(r#""\ud800\u0041 \ud800x \udc00""#).unwrap();
    assert_eq!(lone.as_str(), Some("\u{FFFD}A \u{FFFD}x \u{FFFD}"));
    assert_eq!(json::parse(" [ ] ").unwrap(), Json::Arr(Vec::new()));
}

#[test]
fn json_reader_rejects_malformed_input() {
    let bad = [
        "",
        "{",
        "[1,]",
        "[1 2]",
        "{\"a\" 1}",
        "{1:2}",
        "{\"a\":1 \"b\":2}",
        "tru",
        "nul",
        "\"abc",
        "\"\\q\"",
        "\"\\",
        "1 2",
        "-",
        "1e999",
        "\"a\nb\"",
        "\"\\u12\"",
        "\"\\u+123\"",
        "?",
        "{\"a\":",
    ];
    for text in bad {
        assert_eq!(
            json::parse(text).unwrap_err().code(),
            "invalid_json",
            "{text:?}"
        );
    }
    let deep = "[".repeat(100);
    assert_eq!(json::parse(&deep).unwrap_err().code(), "invalid_json");
    let huge = " ".repeat(MAX_INPUT_BYTES + 1);
    assert_eq!(json::parse(&huge).unwrap_err().code(), "too_large");
}

proptest! {
    #[test]
    fn parse_never_panics(text in "\\PC*") {
        let _ = json::parse(&text);
    }

    #[test]
    fn html_scan_never_panics_and_is_deterministic(html in "\\PC*") {
        let first = check(EMPTY, Some(&html), &Budget::default());
        prop_assert!(first.is_ok());
        prop_assert_eq!(first, check(EMPTY, Some(&html), &Budget::default()));
    }

    #[test]
    fn tag_soup_never_panics(html in "[<>/=!\"' a-z-]{0,200}") {
        prop_assert!(check(EMPTY, Some(&html), &Budget::default()).is_ok());
    }
}
