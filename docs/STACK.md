# Stack

## Used

| Tool | Why |
|---|---|
| Rust stable, edition 2024 | `rust-version` 1.88; one toolchain covers build, test, docs and format. |
| Cargo + Cargo.lock | Built-in build and lock file; the crate has no dependencies. |
| rustfmt + clippy | The canonical formatter and linter (`all` and `pedantic`, `-D warnings`). |
| cargo test + proptest | Integration, doc and property-based tests (proptest is the only dev dependency). |
| awk and sh | The Lite skill scripts, which run without the CLI. |

## Discarded

| Tool | Why not |
|---|---|
| serde_json | The crate keeps an empty dependency list; a small std-only JSON reader is used instead. |
| Zig | The factory named Rust with serde_json as the fallback; the crate is written in Rust. |
| cargo-fuzz | Needs nightly Rust; not used yet. |
