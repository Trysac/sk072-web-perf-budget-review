# Rules

Every finding is a heuristic over an exported report and static HTML; the tool never runs a
browser or the page.

## SK072-R01

- What: total page weight is above `total_bytes`.
- Why: heavy pages load slowly on weak networks.
- Fix: remove unused code, compress, lazy-load below-the-fold media.
- Caveat: uses `total-byte-weight`, or the sum of `network-requests` transfer sizes.

## SK072-R02

- What: image transfer is above `image_bytes`, or modern formats could save more than `image_savings_bytes`.
- Why: images are usually the largest share of the bytes.
- Fix: serve AVIF or WebP, resize to display size.
- Caveat: relies on the Lighthouse `modern-image-formats` estimate.

## SK072-R03

- What: an `@font-face` has no `font-display`, or more families than `font_families` are declared.
- Why: text stays invisible while the font loads; every family costs a request.
- Fix: add `font-display: swap` (or `optional`), drop families.
- Caveat: only inline `<style>` blocks are read; external CSS is not.

## SK072-R04

- What: render-blocking resources. From Lighthouse (`render-blocking-resources`) and, with `--html`,
  `<script src>` in `<head>` without `async`, `defer` or `type="module"`, and `<link rel="stylesheet">`
  in `<head>` without a non-blocking `media` value or an `onload` handler.
- Why: they delay the first paint.
- Fix: `defer` scripts, inline critical CSS, load the rest with a media query.
- Caveat: attributes are parsed from tags, so a URL containing `async` does not hide a blocking script.
  Scripts in `<body>` are not flagged.

## SK072-R05

- What: the LCP candidate image has `loading="lazy"` or no `fetchpriority="high"`.
- Why: the browser discovers and fetches the main image late.
- Fix: load it eagerly with `fetchpriority="high"`.
- Caveat: the candidate is the image with `fetchpriority="high"`, else the first `<img>`.

## SK072-R06

- What: LCP, CLS or TBT is above the budget (defaults 2500 ms, 0.1, 200 ms).
- Why: these are the lab Core Web Vitals; TBT stands in for INP, which a lab cannot measure.
- Fix: see R01 to R05, split long tasks, reserve space for media.
- Caveat: confirm the current thresholds before publishing.

## SK072-R07

- What: JavaScript from hosts other than the page host is above `third_party_js_bytes`.
- Why: third-party code competes for the main thread and bandwidth.
- Fix: remove, defer or self-host what you do not need.
- Caveat: any different host counts as third party, including your own CDN.
