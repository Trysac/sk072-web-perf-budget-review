# Security notes

## Threat model

`trysac-web-perf-budget-review` is a standard-library-only crate. The CLI reads local files named on the command line and writes to standard output and standard error. It does not open network connections, read environment variables or execute the analysed page.

Defended:

- **Untrusted input**: JSON is parsed by a bounded reader. Inputs above 32 MiB (`MAX_INPUT_BYTES`) are rejected with `too_large`; nesting deeper than 64 levels is rejected; non-finite numbers are rejected; malformed input returns `invalid_json` and never panics.
- **HTML input**: the HTML scanner is a tolerant tag reader over bytes. It skips comments and the contents of `<script>` and `<style>` when locating tags, and it caps the size of an HTML input at the same 32 MiB limit. It does not build a DOM and does not execute scripts.
- **Error output**: error messages and reported subjects are clipped to 200 characters.
- **Memory safety**: `unsafe` code is forbidden by the crate lints.

Not defended:

- **Parser limits are heuristic**: the HTML checks use text matching, not a full HTML parser. Unusual markup (for example attributes split across lines in the Lite scripts, or script contents built by the page at run time) can cause missed or extra findings. Findings are guidance, not proof.
- **Report content is trusted for meaning**: the crate checks structure and values, not whether the Lighthouse export itself is accurate.
- **Large but valid inputs**: an input just under the limit is fully parsed in memory.
- **Local file access**: the CLI reads any file path it is given, so callers must choose the paths.

## Supply chain

The crate has no dependencies beyond the standard library. Builds use `Cargo.lock`. Release process and publishing rules are in the repository's maintainer notes; no registry token is stored in the repository.

To report a vulnerability, see [SECURITY.md](../SECURITY.md).
