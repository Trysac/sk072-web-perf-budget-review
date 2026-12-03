# Performance review checklist

Work through it with the exported Lighthouse JSON and the page HTML.

## Page weight (SK072-R01)

- [ ] `total-byte-weight` is under the budget (default 2 000 000 bytes).
- [ ] Unused JavaScript and CSS are removed; text assets are compressed.

## Images (SK072-R02)

- [ ] Image bytes stay under the budget (default 1 000 000 bytes).
- [ ] PNG and JPEG are replaced by AVIF or WebP where the report shows savings.
- [ ] Images are sized to their display size.

## Fonts (SK072-R03)

- [ ] Every `@font-face` has `font-display` (`swap` or `optional`).
- [ ] No more than 3 font families.

## Render-blocking (SK072-R04)

- [ ] Scripts in `<head>` carry `defer`, `async` or `type="module"`.
- [ ] Stylesheets in `<head>` are critical, inlined, or loaded with a `media` query.

## LCP image (SK072-R05)

- [ ] The LCP image is not `loading="lazy"`.
- [ ] The LCP image has `fetchpriority="high"`.

## Metrics (SK072-R06)

- [ ] LCP at most 2500 ms, CLS at most 0.1, TBT at most 200 ms (TBT replaces INP in the lab).
- [ ] Thresholds were confirmed against the current Core Web Vitals guidance.

## Third-party JavaScript (SK072-R07)

- [ ] Scripts from other hosts stay under 100 000 bytes in total.

## Budget

Fix each failing item, re-export the report, and set each budget value to the new measurement plus about 10 percent headroom.
