# Lite checks over an exported Lighthouse JSON: SK072-R01 page weight and SK072-R06 metrics.
# Usage: awk [-v total=2000000] [-v lcp=2500] [-v cls=0.1] [-v tbt=200] -f check-report.awk report.json
# Output: file:line: RULE message. Exit: 0 no findings, 1 findings, 2 usage error.

function report(line, rule, message) {
  print fname ":" line ": " rule " " message
  found++
}

BEGIN {
  if (ARGC < 2) {
    print "usage: awk -f check-report.awk report.json" > "/dev/stderr"
    bad = 1
    exit
  }
  if (total == "") total = 2000000
  if (lcp == "") lcp = 2500
  if (cls == "") cls = 0.1
  if (tbt == "") tbt = 200
  pattern = "\"(id|numericValue)\"[[:space:]]*:[[:space:]]*(\"[^\"]*\"|-?[0-9][0-9.eE+-]*)"
}

{
  fname = FILENAME
  rest = $0
  while (match(rest, pattern)) {
    hit = substr(rest, RSTART, RLENGTH)
    rest = substr(rest, RSTART + RLENGTH)
    key = hit
    sub(/"[[:space:]]*:.*/, "", key)
    sub(/^"/, "", key)
    val = hit
    sub(/^"[a-zA-Z]*"[[:space:]]*:[[:space:]]*/, "", val)
    gsub(/"/, "", val)
    if (key == "id") {
      current = val
    } else if (current != "") {
      seen[current] = val + 0
      at[current] = NR
    }
  }
}

END {
  if (bad) exit 2
  id = "total-byte-weight"
  if ((id in seen) && seen[id] > total + 0) report(at[id], "SK072-R01", "page weight is " seen[id] " bytes, above the budget of " total " bytes")
  id = "largest-contentful-paint"
  if ((id in seen) && seen[id] > lcp + 0) report(at[id], "SK072-R06", "LCP is " seen[id] " ms, above the budget of " lcp " ms")
  id = "cumulative-layout-shift"
  if ((id in seen) && seen[id] > cls + 0) report(at[id], "SK072-R06", "CLS is " seen[id] ", above the budget of " cls)
  id = "total-blocking-time"
  if ((id in seen) && seen[id] > tbt + 0) report(at[id], "SK072-R06", "TBT (lab indicator for INP) is " seen[id] " ms, above the budget of " tbt " ms")
  if (found > 0) exit 1
  exit 0
}
