# Project record

## Objective

Developers who hold an exported Lighthouse report often do not know what to cut. The crate reviews page weight, images, fonts, the order of loading and the LCP candidate, reports the violated budget rules, and proposes a budget with headroom so that the team can fix the largest costs first.

## Scope

- In scope: the `perf-budget` CLI with `check` and `propose`, the `json`, `report` and `analysis` modules and the public API in [README.md](../README.md); rules `SK072-R01` to `SK072-R07`; JSON and Markdown output; exit codes 0, 1 and 2.
- Out of scope: running Lighthouse or any browser, field data (CrUX), optimising images or fonts, executing the analysed code, network access, and any dependency beyond the standard library.

## Timeline

| Date | Event |
|---|---|
| 2026 | Repository created from the factory utility template. |

## Effort metrics

Measured values only; a value that has not been measured stays "pending measurement".

| Metric | Value |
|---|---|
| Tokens (input / output) | 1041811 / 470106 |
| Hours (human) | pending measurement |
| Cost (USD) | 3.0071 |

## Factory run sk072 (measured from API usage)

| Date (UTC) | Phase | Model | Batch | Input | Output | Cache write | Cache read | Cost (USD) |
|---|---|---|---|---|---|---|---|---|
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 4914 | 128000 | 0 | 5845 | 0.6452 |
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 4914 | 96506 | 0 | 5845 | 0.4877 |
| 2026-12-03 | fix-1 | claude-sonnet-5-5 | no | 6 | 498 | 18751 | 36472 | 0.0555 |
| 2026-12-03 | fix-2 | claude-sonnet-5-5 | no | 8 | 1368 | 10768 | 68656 | 0.0475 |
| 2026-12-03 | fix-3 | claude-sonnet-5-5 | no | 10 | 1371 | 11061 | 83964 | 0.0498 |
| 2026-12-03 | audit | claude-sonnet-5-5 | no | 16 | 6015 | 56651 | 217525 | 0.2236 |
| 2026-12-03 | fix-4 | claude-sonnet-5-5 | no | 10 | 3408 | 14982 | 92787 | 0.0808 |
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5313 | 128000 | 0 | 5845 | 0.6456 |
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 5313 | 91130 | 5845 | 0 | 0.4727 |
| 2026-12-03 | fix-1 | claude-sonnet-5-5 | yes | 20 | 6210 | 45601 | 262511 | 0.1354 |
| 2026-12-03 | fix-2 | claude-sonnet-5-5 | yes | 14 | 2645 | 34144 | 135629 | 0.0883 |
| 2026-12-03 | audit | claude-sonnet-5-5 | yes | 8 | 1041 | 31756 | 66400 | 0.0720 |
| 2026-12-03 | docs | claude-haiku-5-5 | yes | 39786 | 3914 | 0 | 0 | 0.0030 |

Total: $3.0071. Prices: Anthropic list prices. Providers serve the current version of each model id, so the date tells which version answered; versions, launch stages and price sources per line are in the factory's model register (docs/MODELS.md).
