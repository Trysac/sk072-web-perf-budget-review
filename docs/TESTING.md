# Testing

## Running

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Test files

- `tests/api.rs`: public API tests. Covers every rule `SK072-R01` to `SK072-R07` with positive and negative cases, budget parsing and validation, `propose` (including headroom validation), renderers and escaping, error codes and clipping, the JSON reader (grammar, escapes, rejection of malformed input), and property tests (`proptest`) asserting that the JSON parser and the HTML checks never panic and that HTML checks are deterministic.
- `tests/cli.rs`: end-to-end tests of the CLI through `run`, using the files in `tests/fixtures/`. Covers exit codes 0, 1 and 2, `--format json|md`, `--html`, `--budget`, `propose`, help output, and identical output across repeated runs.
- `tests/docs.rs`: checks that the README has the required sections and at most 70 lines, and that the format flags are accepted.
- Unit tests live next to the code in `src/` where present.

## Policy

- Integration tests in `tests/` exercise the public API and the CLI and assert returned values and error codes.
- Tests are deterministic: no network, no wall clock, no dependence on test order.
- Fixtures are inert data; they are never executed.

## Layout

Integration tests live in `tests/`. Fixtures and golden files go in `tests/fixtures/`.
