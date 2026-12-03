//! The rule engine: budgets, the `SK072` rules and budget proposals.

use crate::error::{Error, clip};
use crate::json::{self, Json, MAX_INPUT_BYTES};

/// One violated rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Stable rule id, for example `SK072-R01`.
    pub rule: &'static str,
    /// What the finding is about: a URL, a metric or a part of the page.
    pub subject: String,
    /// Explanation with the measured values.
    pub message: String,
}

/// Limits a page must stay under. Every key is optional in a `budget.json` file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget {
    /// Total page weight in bytes (`SK072-R01`).
    pub total_bytes: f64,
    /// Image transfer in bytes (`SK072-R02`).
    pub image_bytes: f64,
    /// Third-party script transfer in bytes (`SK072-R07`).
    pub third_party_js_bytes: f64,
    /// Distinct font families allowed (`SK072-R03`).
    pub font_families: f64,
    /// Estimated bytes that a modern image format may still save (`SK072-R02`).
    pub image_savings_bytes: f64,
    /// Largest Contentful Paint in milliseconds (`SK072-R06`).
    pub lcp_ms: f64,
    /// Cumulative Layout Shift score (`SK072-R06`).
    pub cls: f64,
    /// Total Blocking Time in milliseconds, the lab stand-in for INP (`SK072-R06`).
    pub tbt_ms: f64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            total_bytes: 2_000_000.0,
            image_bytes: 1_000_000.0,
            third_party_js_bytes: 100_000.0,
            font_families: 3.0,
            image_savings_bytes: 20_480.0,
            lcp_ms: 2500.0,
            cls: 0.1,
            tbt_ms: 200.0,
        }
    }
}

impl Budget {
    /// Reads a `budget.json` text; keys that are absent keep their default.
    ///
    /// # Errors
    ///
    /// Returns an error for malformed JSON, a non-object document or a value that is not a
    /// non-negative number.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let root = json::parse(text)?;
        let Json::Obj(fields) = &root else {
            return Err(Error::Input("budget must be a JSON object".to_string()));
        };
        let mut budget = Self::default();
        for (key, value) in fields {
            let slot = match key.as_str() {
                "total_bytes" => &mut budget.total_bytes,
                "image_bytes" => &mut budget.image_bytes,
                "third_party_js_bytes" => &mut budget.third_party_js_bytes,
                "font_families" => &mut budget.font_families,
                "image_savings_bytes" => &mut budget.image_savings_bytes,
                "lcp_ms" => &mut budget.lcp_ms,
                "cls" => &mut budget.cls,
                "tbt_ms" => &mut budget.tbt_ms,
                _ => continue,
            };
            match value.as_f64() {
                Some(n) if n >= 0.0 => *slot = n,
                _ => {
                    return Err(Error::Input(format!(
                        "budget key {} must be a non-negative number",
                        clip(key)
                    )));
                }
            }
        }
        Ok(budget)
    }
}

fn finding(rule: &'static str, subject: &str, message: String) -> Finding {
    Finding {
        rule,
        subject: clip(subject),
        message,
    }
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn parse_report(text: &str) -> Result<Json, Error> {
    let root = json::parse(text)?;
    if matches!(root.get("audits"), Some(Json::Obj(_))) {
        Ok(root)
    } else {
        Err(Error::Input(
            "report has no `audits` object; export it with Lighthouse --output=json".to_string(),
        ))
    }
}

fn audit_value(root: &Json, id: &str) -> Option<f64> {
    root.path(&["audits", id, "numericValue"])?.as_f64()
}

fn audit_items<'a>(root: &'a Json, id: &str) -> &'a [Json] {
    root.path(&["audits", id, "details", "items"])
        .and_then(Json::as_array)
        .unwrap_or(&[])
}

fn size(item: &Json) -> f64 {
    item.get("transferSize")
        .and_then(Json::as_f64)
        .unwrap_or(0.0)
        .max(0.0)
}

fn kind(item: &Json) -> &str {
    item.get("resourceType")
        .and_then(Json::as_str)
        .unwrap_or("")
}

fn url(item: &Json) -> &str {
    item.get("url").and_then(Json::as_str).unwrap_or("")
}

fn host_of(address: &str) -> Option<String> {
    let rest = address.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host_port = authority.rsplit('@').next()?;
    let host = host_port.split(':').next()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

fn page_host(root: &Json) -> Option<String> {
    ["finalDisplayedUrl", "finalUrl", "requestedUrl"]
        .iter()
        .find_map(|key| root.get(key).and_then(Json::as_str).and_then(host_of))
}

fn total_bytes(root: &Json) -> Option<f64> {
    audit_value(root, "total-byte-weight").or_else(|| {
        let items = audit_items(root, "network-requests");
        if items.is_empty() {
            None
        } else {
            Some(items.iter().map(size).sum::<f64>())
        }
    })
}

fn image_bytes(root: &Json) -> Option<f64> {
    let items = audit_items(root, "network-requests");
    if items.is_empty() {
        return None;
    }
    Some(
        items
            .iter()
            .filter(|i| kind(i).eq_ignore_ascii_case("image"))
            .map(size)
            .sum(),
    )
}

fn third_party_js(root: &Json) -> Option<f64> {
    let page = page_host(root)?;
    let items = audit_items(root, "network-requests");
    if items.is_empty() {
        return None;
    }
    Some(
        items
            .iter()
            .filter(|i| kind(i).eq_ignore_ascii_case("script"))
            .filter(|i| host_of(url(i)).is_some_and(|h| h != page))
            .map(size)
            .sum(),
    )
}

fn check_weight(root: &Json, budget: &Budget, out: &mut Vec<Finding>) {
    if let Some(total) = total_bytes(root).filter(|t| *t > budget.total_bytes) {
        let limit = budget.total_bytes;
        out.push(finding(
            "SK072-R01",
            "page",
            format!("page weight is {total} bytes, above the budget of {limit} bytes"),
        ));
    }
}

fn check_images(root: &Json, budget: &Budget, out: &mut Vec<Finding>) {
    if let Some(bytes) = image_bytes(root).filter(|b| *b > budget.image_bytes) {
        let limit = budget.image_bytes;
        out.push(finding(
            "SK072-R02",
            "images",
            format!("image transfer is {bytes} bytes, above the budget of {limit} bytes"),
        ));
    }
    let items = audit_items(root, "modern-image-formats");
    let saving: f64 = items
        .iter()
        .map(|i| {
            i.get("wastedBytes")
                .and_then(Json::as_f64)
                .unwrap_or(0.0)
                .max(0.0)
        })
        .sum();
    if saving > budget.image_savings_bytes {
        let n = items.len();
        out.push(finding(
            "SK072-R02",
            "modern-image-formats",
            format!(
                "{n} image(s) use a non-modern format; AVIF or WebP could save about {saving} bytes"
            ),
        ));
    }
}

fn check_blocking_audit(root: &Json, out: &mut Vec<Finding>) {
    for item in audit_items(root, "render-blocking-resources") {
        let message = match item.get("wastedMs").and_then(Json::as_f64) {
            Some(ms) => {
                format!("render-blocking resource; loading it later could save about {ms} ms")
            }
            None => "render-blocking resource".to_string(),
        };
        out.push(finding("SK072-R04", url(item), message));
    }
}

fn check_metrics(root: &Json, budget: &Budget, out: &mut Vec<Finding>) {
    let metrics = [
        ("largest-contentful-paint", "LCP", budget.lcp_ms, " ms"),
        ("cumulative-layout-shift", "CLS", budget.cls, ""),
        (
            "total-blocking-time",
            "TBT (lab indicator for INP)",
            budget.tbt_ms,
            " ms",
        ),
    ];
    for (id, label, limit, unit) in metrics {
        if let Some(value) = audit_value(root, id).filter(|v| *v > limit) {
            out.push(finding(
                "SK072-R06",
                id,
                format!("{label} is {value}{unit}, above the budget of {limit}{unit}"),
            ));
        }
    }
}

fn check_third_party(root: &Json, budget: &Budget, out: &mut Vec<Finding>) {
    if let Some(bytes) = third_party_js(root).filter(|b| *b > budget.third_party_js_bytes) {
        let limit = budget.third_party_js_bytes;
        out.push(finding(
            "SK072-R07",
            "third-party-javascript",
            format!("third-party JavaScript is {bytes} bytes, above the budget of {limit} bytes"),
        ));
    }
}

/// Reviews a Lighthouse report (and optionally the page HTML) against a budget.
///
/// The findings are sorted and de-duplicated, so the result is stable across runs.
///
/// # Errors
///
/// Returns an error when the report is not valid JSON, has no `audits` object, or when an
/// input is larger than the size limit.
pub fn check(
    report_text: &str,
    html: Option<&str>,
    budget: &Budget,
) -> Result<Vec<Finding>, Error> {
    let root = parse_report(report_text)?;
    if html.is_some_and(|h| h.len() > MAX_INPUT_BYTES) {
        return Err(Error::TooLarge("HTML input is too large".to_string()));
    }
    let mut out = Vec::new();
    check_weight(&root, budget, &mut out);
    check_images(&root, budget, &mut out);
    check_blocking_audit(&root, &mut out);
    check_metrics(&root, budget, &mut out);
    check_third_party(&root, budget, &mut out);
    if let Some(page) = html {
        html_rules(page, budget, &mut out);
    }
    out.sort();
    out.dedup_by(|a, b| a.rule == b.rule && a.subject == b.subject);
    Ok(out)
}

fn grow(value: f64, headroom: f64) -> f64 {
    (value * (100.0 + headroom) / 100.0).ceil()
}

/// Proposes a `budget.json` text from the measurements of a report plus `headroom` percent.
///
/// Keys that the report cannot measure keep their default value.
///
/// # Errors
///
/// Returns an error for an invalid report or a headroom outside 0 to 1000 percent.
pub fn propose(report_text: &str, headroom: f64) -> Result<String, Error> {
    if !headroom.is_finite() || !(0.0..=1000.0).contains(&headroom) {
        return Err(Error::Usage(
            "headroom must be between 0 and 1000 percent".to_string(),
        ));
    }
    let root = parse_report(report_text)?;
    let d = Budget::default();
    let total = total_bytes(&root).map_or(d.total_bytes, |v| grow(v, headroom));
    let images = image_bytes(&root).map_or(d.image_bytes, |v| grow(v, headroom));
    let third = third_party_js(&root).map_or(d.third_party_js_bytes, |v| grow(v, headroom));
    let lcp =
        audit_value(&root, "largest-contentful-paint").map_or(d.lcp_ms, |v| grow(v, headroom));
    let tbt = audit_value(&root, "total-blocking-time").map_or(d.tbt_ms, |v| grow(v, headroom));
    let cls = audit_value(&root, "cumulative-layout-shift")
        .map_or(d.cls, |v| grow(v * 1000.0, headroom) / 1000.0);
    let families = d.font_families;
    let savings = d.image_savings_bytes;
    Ok(format!(
        "{{\n  \"total_bytes\": {total},\n  \"image_bytes\": {images},\n  \"third_party_js_bytes\": {third},\n  \"font_families\": {families},\n  \"image_savings_bytes\": {savings},\n  \"lcp_ms\": {lcp},\n  \"cls\": {cls:.3},\n  \"tbt_ms\": {tbt}\n}}\n"
    ))
}

struct Tag {
    name: String,
    closing: bool,
    attrs: Vec<(String, String)>,
    end: usize,
}

impl Tag {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    fn has(&self, name: &str) -> bool {
        self.attr(name).is_some()
    }

    fn attr_is(&self, name: &str, wanted: &str) -> bool {
        self.attr(name)
            .is_some_and(|v| v.trim().eq_ignore_ascii_case(wanted))
    }
}

fn parse_tag(src: &str, start: usize) -> Option<Tag> {
    let b = src.as_bytes();
    let mut i = start + 1;
    let closing = b.get(i) == Some(&b'/');
    if closing {
        i += 1;
    }
    let name_start = i;
    while b
        .get(i)
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'-')
    {
        i += 1;
    }
    if !b.get(name_start).is_some_and(u8::is_ascii_alphabetic) {
        return None;
    }
    let name = src.get(name_start..i)?.to_ascii_lowercase();
    let mut attrs = Vec::new();
    loop {
        while b
            .get(i)
            .is_some_and(|c| c.is_ascii_whitespace() || *c == b'/')
        {
            i += 1;
        }
        match b.get(i) {
            None => {
                return Some(Tag {
                    name,
                    closing,
                    attrs,
                    end: i,
                });
            }
            Some(b'>') => {
                return Some(Tag {
                    name,
                    closing,
                    attrs,
                    end: i + 1,
                });
            }
            Some(_) => {}
        }
        let key_start = i;
        while b
            .get(i)
            .is_some_and(|c| !c.is_ascii_whitespace() && !matches!(*c, b'=' | b'>' | b'/'))
        {
            i += 1;
        }
        if i == key_start {
            i += 1;
            continue;
        }
        let key = src.get(key_start..i).unwrap_or("").to_ascii_lowercase();
        while b.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        let mut value = String::new();
        if b.get(i) == Some(&b'=') {
            i += 1;
            while b.get(i).is_some_and(u8::is_ascii_whitespace) {
                i += 1;
            }
            match b.get(i) {
                Some(&q) if q == b'"' || q == b'\'' => {
                    i += 1;
                    let value_start = i;
                    while b.get(i).is_some_and(|c| *c != q) {
                        i += 1;
                    }
                    value = src.get(value_start..i).unwrap_or("").to_string();
                    if i < b.len() {
                        i += 1;
                    }
                }
                _ => {
                    let value_start = i;
                    while b
                        .get(i)
                        .is_some_and(|c| !c.is_ascii_whitespace() && *c != b'>')
                    {
                        i += 1;
                    }
                    value = src.get(value_start..i).unwrap_or("").to_string();
                }
            }
        }
        attrs.push((key, value));
    }
}

struct Doc {
    tags: Vec<(Tag, bool)>,
    styles: Vec<String>,
}

fn scan(html: &str) -> Doc {
    let low = html.to_ascii_lowercase();
    let mut doc = Doc {
        tags: Vec::new(),
        styles: Vec::new(),
    };
    let mut i = 0;
    let mut in_head = false;
    while let Some(off) = html.get(i..).and_then(|r| r.find('<')) {
        let p = i + off;
        if low.get(p..).is_some_and(|r| r.starts_with("<!--")) {
            i = low
                .get(p + 4..)
                .and_then(|r| r.find("-->"))
                .map_or(html.len(), |e| p + 4 + e + 3);
            continue;
        }
        let Some(tag) = parse_tag(html, p) else {
            i = p + 1;
            continue;
        };
        i = tag.end;
        if tag.closing {
            if tag.name == "head" {
                in_head = false;
            }
            continue;
        }
        match tag.name.as_str() {
            "head" => in_head = true,
            "body" => in_head = false,
            "script" => {
                i = low
                    .get(i..)
                    .and_then(|r| r.find("</script"))
                    .map_or(html.len(), |e| i + e);
            }
            "style" => {
                let end = low
                    .get(i..)
                    .and_then(|r| r.find("</style"))
                    .map_or(html.len(), |e| i + e);
                doc.styles.push(html.get(i..end).unwrap_or("").to_string());
                i = end;
            }
            _ => {}
        }
        doc.tags.push((tag, in_head));
    }
    doc
}

fn blocking_tag(tag: &Tag, out: &mut Vec<Finding>) {
    match tag.name.as_str() {
        "script" => {
            let Some(src) = tag.attr("src") else {
                return;
            };
            if !tag.attr_is("type", "module") && !tag.has("async") && !tag.has("defer") {
                out.push(finding(
                    "SK072-R04",
                    src,
                    "render-blocking script in <head>; add defer or async".to_string(),
                ));
            }
        }
        "link" => {
            let rel = tag.attr("rel").unwrap_or("");
            let has_token = |wanted: &str| {
                rel.split_ascii_whitespace()
                    .any(|t| t.eq_ignore_ascii_case(wanted))
            };
            let Some(href) = tag.attr("href") else {
                return;
            };
            let media = tag.attr("media").map_or("all", str::trim);
            let media_blocks = media.is_empty()
                || media.eq_ignore_ascii_case("all")
                || media.eq_ignore_ascii_case("screen");
            if has_token("stylesheet")
                && !has_token("alternate")
                && !tag.has("onload")
                && media_blocks
            {
                out.push(finding(
                    "SK072-R04",
                    href,
                    "render-blocking stylesheet in <head>; inline the critical CSS or load the rest with a media query"
                        .to_string(),
                ));
            }
        }
        _ => {}
    }
}

fn lcp_image(doc: &Doc, out: &mut Vec<Finding>) {
    let images: Vec<&Tag> = doc
        .tags
        .iter()
        .map(|(t, _)| t)
        .filter(|t| t.name == "img")
        .collect();
    let candidate: Option<&Tag> = images
        .iter()
        .copied()
        .find(|t| t.attr_is("fetchpriority", "high"))
        .or_else(|| images.first().copied());
    let Some(tag) = candidate else {
        return;
    };
    let src = tag
        .attr("src")
        .or_else(|| tag.attr("data-src"))
        .unwrap_or("(inline image)");
    if tag.attr_is("loading", "lazy") {
        out.push(finding(
            "SK072-R05",
            &format!("{src} [loading]"),
            "LCP candidate image uses loading=\"lazy\"; load it eagerly".to_string(),
        ));
    }
    if !tag.attr_is("fetchpriority", "high") {
        out.push(finding(
            "SK072-R05",
            &format!("{src} [fetchpriority]"),
            "LCP candidate image lacks fetchpriority=\"high\"".to_string(),
        ));
    }
}

fn declared(body: &str, lower: &str, property: &str) -> Option<String> {
    let at = lower.find(property)?;
    let rest = body.get(at + property.len()..)?;
    let rest = rest.trim_start().strip_prefix(':')?;
    let value = rest.split(';').next()?;
    Some(
        value
            .trim()
            .trim_matches(|c| c == '"' || c == '\'')
            .trim()
            .to_string(),
    )
}

fn fonts(styles: &[String], budget: &Budget, out: &mut Vec<Finding>) {
    let mut families: Vec<String> = Vec::new();
    for css in styles {
        let low = css.to_ascii_lowercase();
        let mut i = 0;
        while let Some(off) = low.get(i..).and_then(|r| r.find("@font-face")) {
            let at = i + off + 10;
            let Some(open) = low.get(at..).and_then(|r| r.find('{')).map(|o| at + o) else {
                break;
            };
            let close = low
                .get(open..)
                .and_then(|r| r.find('}'))
                .map_or(low.len(), |c| open + c);
            i = close.max(at);
            let body = css.get(open + 1..close).unwrap_or("");
            let lower = low.get(open + 1..close).unwrap_or("");
            let family =
                declared(body, lower, "font-family").unwrap_or_else(|| "(unnamed)".to_string());
            if declared(body, lower, "font-display").is_none() {
                out.push(finding(
                    "SK072-R03",
                    &format!("@font-face {family}"),
                    "@font-face has no font-display; add font-display: swap or optional"
                        .to_string(),
                ));
            }
            let key = family.to_lowercase();
            if !families.contains(&key) {
                families.push(key);
            }
        }
    }
    let limit = budget.font_families;
    if count(families.len()) > limit {
        let n = families.len();
        out.push(finding(
            "SK072-R03",
            "font-families",
            format!("{n} font families are declared, above the budget of {limit}"),
        ));
    }
}

fn html_rules(html: &str, budget: &Budget, out: &mut Vec<Finding>) {
    let doc = scan(html);
    for (tag, in_head) in &doc.tags {
        if *in_head {
            blocking_tag(tag, out);
        }
    }
    lcp_image(&doc, out);
    fonts(&doc.styles, budget, out);
}
