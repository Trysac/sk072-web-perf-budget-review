# Architecture

## Purpose

`trysac-web-perf-budget-review` is a small, dependency-free Rust crate (`web_perf_budget_review`). It checks a Lighthouse JSON export and an optional HTML page against a performance budget and proposes a budget from measurements.

## Shape

```text
perf-budget binary (src/bin/perf-budget.rs)
        |
        v
cli::run (src/cli.rs) --> analysis (check, propose, Budget)
                              |--> json (std-only JSON reader, 32 MiB and depth 64 limits)
                              |--> report (render_json, render_md)
                              |--> error (Error, stable codes)
```

- **Public API**: `check`, `propose`, `Budget`, `Finding`, `run`, `Outcome`, `render_json`, `render_md`, `Error`, and the `json` module. Items in private modules may change without a major version.
- **Errors**: invalid input returns `Err(Error)`; `Error` is `#[non_exhaustive]` with stable codes `usage`, `invalid_json`, `invalid_input`, `io` and `too_large`.
- **Side effects**: the library performs no I/O. File reads happen only in the CLI module, from paths given on the command line. No network and no environment reads.
- **Output**: findings are sorted and de-duplicated, so output is stable across runs.
- **Safety**: `unsafe` code is forbidden by the crate's lints.

## Quality contract

The quality gates are described in [TESTING.md](TESTING.md).

## Decisions

No architecture decision records are included in this repository.
