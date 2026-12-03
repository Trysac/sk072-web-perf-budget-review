# Lite checks over an HTML file: SK072-R03 font-display, SK072-R04 render-blocking tags in <head>,
# SK072-R05 LCP image. Tags must sit on one line. Quoted attribute values are masked before the
# attribute names are tested, so a URL such as /js/async-loader.js never hides a blocking script.
# Usage: awk -f check-html.awk page.html
# Output: file:line: RULE message. Exit: 0 no findings, 1 findings, 2 usage error.

function report(line, rule, message) {
  print fname ":" line ": " rule " " message
  found++
}

function attr(text, name,   value) {
  if (!match(text, "[[:space:]]" name "[[:space:]]*=[[:space:]]*" quote "?" unquoted)) return ""
  value = substr(text, RSTART, RLENGTH)
  sub("^[[:space:]]" name "[[:space:]]*=[[:space:]]*" quote "?", "", value)
  return value
}

BEGIN {
  if (ARGC < 2) {
    print "usage: awk -f check-html.awk page.html" > "/dev/stderr"
    bad = 1
    exit
  }
  dq = sprintf("%c", 34)
  sq = sprintf("%c", 39)
  quote = "[" dq sq "]"
  unquoted = "[^" dq sq " >]*"
  tagre = "<[a-z/!][^>]*>?"
}

{
  fname = FILENAME
  low = tolower($0)
  if (in_comment) {
    p = index(low, "-->")
    if (!p) next
    low = substr(low, p + 3)
    in_comment = 0
  }
  gsub(/<!--.*-->/, "", low)
  p = index(low, "<!--")
  if (p) {
    low = substr(low, 1, p - 1)
    in_comment = 1
  }

  rest = low
  while (1) {
    if (!in_face) {
      p = index(rest, "@font-face")
      if (!p) break
      in_face = 1
      face_line = NR
      face_text = ""
      rest = substr(rest, p + 10)
    }
    q = index(rest, "}")
    if (!q) {
      face_text = face_text rest
      break
    }
    face_text = face_text substr(rest, 1, q - 1)
    if (face_text !~ /font-display/) report(face_line, "SK072-R03", "@font-face has no font-display; add font-display: swap or optional")
    in_face = 0
    rest = substr(rest, q + 1)
  }

  line = low
  while (match(line, tagre)) {
    tag = substr(line, RSTART, RLENGTH)
    line = substr(line, RSTART + RLENGTH)
    plain = tag
    gsub(/"[^"]*"/, dq dq, plain)
    gsub(/'[^']*'/, sq sq, plain)
    if (tag ~ /^<head([[:space:]>]|$)/) {
      in_head = 1
    } else if (tag ~ /^<\/head/ || tag ~ /^<body/) {
      in_head = 0
    } else if (tag ~ /^<script([[:space:]>]|$)/) {
      if (in_head && plain ~ /[[:space:]]src[[:space:]]*=/ && plain !~ /[[:space:]](async|defer)([[:space:]=>\/]|$)/ && tag !~ /[[:space:]]type[[:space:]]*=[[:space:]]*["']?module/) {
        report(NR, "SK072-R04", "render-blocking script in head; add defer or async")
      }
    } else if (tag ~ /^<link[[:space:]]/) {
      rel = attr(tag, "rel")
      media = attr(tag, "media")
      has_media = (plain ~ /[[:space:]]media[[:space:]]*=/)
      media_blocks = (!has_media || media == "" || media == "all" || media == "screen")
      if (in_head && rel ~ /stylesheet/ && rel !~ /alternate/ && plain ~ /[[:space:]]href[[:space:]]*=/ && plain !~ /[[:space:]]onload[[:space:]]*=/ && media_blocks) {
        report(NR, "SK072-R04", "render-blocking stylesheet in head; inline critical CSS or use a media query")
      }
    } else if (tag ~ /^<img([[:space:]>\/]|$)/) {
      lazy = (attr(tag, "loading") == "lazy")
      high = (attr(tag, "fetchpriority") == "high")
      if (images == 0) {
        first_line = NR
        first_lazy = lazy
        first_high = high
      }
      images++
      if (high && !hi_seen) {
        hi_seen = 1
        hi_line = NR
        hi_lazy = lazy
      }
    }
  }
}

END {
  if (bad) exit 2
  if (images > 0) {
    if (hi_seen) {
      cand_line = hi_line
      cand_lazy = hi_lazy
      cand_high = 1
    } else {
      cand_line = first_line
      cand_lazy = first_lazy
      cand_high = first_high
    }
    if (cand_lazy) report(cand_line, "SK072-R05", "LCP candidate image uses loading=lazy; load it eagerly")
    if (!cand_high) report(cand_line, "SK072-R05", "LCP candidate image lacks fetchpriority=high")
  }
  if (found > 0) exit 1
  exit 0
}
