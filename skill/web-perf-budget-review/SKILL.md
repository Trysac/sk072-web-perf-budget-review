---
name: web-perf-budget-review
description: "Review web performance from an exported Lighthouse JSON and page HTML: page weight, images, fonts, render-blocking resources, LCP candidates, and propose a performance budget. Use when a page loads slowly or a performance budget is needed from a Lighthouse report."
metadata:
  version: "1.0.0"
---

# Web performance budget review (Lite)

## When to use

- The user says a page loads slowly.
- The user has an exported Lighthouse JSON report.
- The user asks for a performance budget.

Use it on the user's own pages only. Nothing here runs a browser or touches the network.

## When NOT to use

- Running Lighthouse: the skill reads an exported Lighthouse JSON; generate it first.
- Field data from real users: the review uses lab data; check CrUX or RUM for field metrics.
- Backend latency or slow database queries: use postgres-explain-review or resilience-review.
- Accessibility findings in the same report: use eaa-wcag-conformance-report.
- Native mobile app performance: use the platform review skill and profilers.

## Agent flow

1. Ask for, or locate, the exported Lighthouse JSON and the page HTML.
2. Run the report script and read each finding by metric.
3. Run the HTML script and read each finding by line.
4. Walk through `references/checklist.md` for what the scripts cannot see.
5. Prioritise fixes by saving: images, fonts, render-blocking resources.
6. Confirm the current Core Web Vitals thresholds before publishing a budget (reference at writing time, unverified: LCP 2.5 s, INP 200 ms, CLS 0.1). INP is not measured in the lab, so Total Blocking Time (TBT) is used and stated.

## Run the scripts

```sh
awk -f scripts/check-report.awk lighthouse.json
awk -v total=2000000 -v lcp=2500 -v cls=0.1 -v tbt=200 -f scripts/check-report.awk lighthouse.json
awk -f scripts/check-html.awk page.html
```

Findings print as `file:line: RULE message`. Exit codes: 0 no findings, 1 findings, 2 usage error.

## Coverage of the Lite scripts

- `check-report.awk`: SK072-R01 (page weight) and SK072-R06 (LCP, CLS, TBT).
- `check-html.awk`: SK072-R03 (`@font-face` without `font-display`), SK072-R04 (blocking scripts and stylesheets in `<head>`), SK072-R05 (LCP image lazy or without `fetchpriority`).
- Tags must sit on one line. Images, third-party JavaScript and `propose` need the full tool.
