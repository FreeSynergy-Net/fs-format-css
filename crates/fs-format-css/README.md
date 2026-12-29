# fs-format-css

The CSS format for FreeSynergy: `read` (CSS bytes in, a checked `Stylesheet` of `fs-object-stylesheet` out) and `write` (a stylesheet in, deterministic CSS bytes out; `read(write(x)) == x`). The tokenizer `cssparser` is used unchanged. `@import` and every at-rule outside the closed set are refused and never followed; a `url(...)` stays text; the bytes are bounded before parsing.

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
