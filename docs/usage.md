# Usage

## Commands

```sh
perf-budget check <report.json> [--html page.html] [--budget budget.json] [--format json|md]
perf-budget propose <report.json> [--headroom 10]
perf-budget --help
```

- `report.json` is a Lighthouse report exported as JSON (it needs an `audits` object).
- `--html` adds the page HTML so the rules `SK072-R03`, `SK072-R04` and `SK072-R05` can run on it.
- `--budget` reads a budget file; absent keys keep their default.
- `--format` is `json` (default) or `md`.
- `--headroom` is the percent added to each measured value by `propose` (0 to 1000, default 10).

## Budget file

Keys (all optional, non-negative numbers): `total_bytes` (2000000), `image_bytes` (1000000),
`third_party_js_bytes` (100000), `font_families` (3), `image_savings_bytes` (20480),
`lcp_ms` (2500), `cls` (0.1), `tbt_ms` (200). `propose` writes this same format.

## Output

Findings are sorted by rule, subject and message, so two runs on the same input are
byte-identical. JSON output has `count`, `note` and `findings` (`rule`, `subject`, `message`).
Inputs larger than 32 MiB are rejected. The tool reads no environment variables and uses no
network.

## Exit codes

`0` no findings, `1` findings, `2` usage or input error (the message goes to standard error).
