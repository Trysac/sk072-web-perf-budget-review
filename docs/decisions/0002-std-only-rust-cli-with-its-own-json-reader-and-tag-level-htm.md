# Std-only Rust CLI with its own JSON reader and tag-level HTML scan

Status: accepted (generated, pending human review)

## Context

The tool must be a deterministic offline CLI that walks a Lighthouse JSON tree and inspects page HTML. No dependency is allowed, so serde_json cannot be used. An earlier attempt matched attributes with substring filters over whole lines (a URL containing async hid a blocking script) and ignored stylesheets, so R04 relied on Lighthouse.

## Decision

Implement a small recursive JSON reader with a 32 MiB input limit and a depth limit of 64, and a tag tokenizer for HTML that parses attributes per tag, tracks <head>, skips comments and script bodies and collects style blocks. Rules R03 to R05 use that tokenizer; R04 flags head scripts without async, defer or module and head stylesheets without a non-blocking media or onload. All numbers are f64, findings are sorted and de-duplicated, and the CLI lives in the library (run) with a thin binary in src/bin/perf-budget.rs. The Lite scripts mask quoted values before testing attribute names.

## Consequences

No dependencies and byte-identical output across runs. The HTML scan is heuristic (inline style blocks only, first img as LCP fallback, any other host counts as third party). The JSON reader is lenient about number syntax. Lite scripts cover only single-line tags.
