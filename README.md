# trysac-web-perf-budget-review

Review web performance from an exported Lighthouse JSON and page HTML: page weight, images, fonts, render-blocking resources, LCP candidates, and propose a performance budget.

The problem: a Lighthouse report is long and does not say what to cut first. The `perf-budget` CLI reads a local Lighthouse JSON export and optionally a local HTML page, reports the violated rules `SK072-R01` to `SK072-R07` against a budget, and proposes a `budget.json` from the measured values. It is deterministic, offline, uses only the Rust standard library and never runs the analysed code. INP is not measured in the lab, so Total Blocking Time (TBT) is used as the indicator and the output says so.

## Install

```sh
cargo install --path .
```

This builds the `perf-budget` binary. Without installing, use `cargo run -- <args>`. The Lite skill in `skill/web-perf-budget-review/` needs only `awk` and does not require the CLI.

## Usage

```sh
perf-budget check <report.json> [--html page.html] [--budget budget.json] [--format json|md]
perf-budget propose <report.json> [--headroom 10]
```

One run on a fixture (a 4 MB page against the default 2 MB budget):

```sh
perf-budget check tests/fixtures/heavy.json --format md
```

```text
# Web performance budget review

Found 1 finding(s).

| Rule | Subject | Message |
|---|---|---|
| SK072-R01 | page | page weight is 4194304 bytes, above the budget of 2000000 bytes |

INP is not measured in the lab; TBT is used as the indicator.
```

`propose` prints a `budget.json` built from the measured values plus the headroom percent. Keys the report cannot measure keep their defaults. Rules are described in `docs/rules.md`; flags in `docs/usage.md`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | No findings (`propose` also exits 0 on success) |
| 1 | At least one finding |
| 2 | Usage error, unreadable file, invalid JSON or invalid budget |

Security notes and the threat model are in [docs/SECURITY.md](docs/SECURITY.md).
