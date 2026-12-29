# fs-format-css

The CSS format for FreeSynergy: `read` (CSS bytes in, a checked `Stylesheet` of `fs-object-stylesheet` out) and `write` (a stylesheet in, deterministic CSS bytes out; `read(write(x)) == x`). The foreign tokenizer `cssparser` is used unchanged. The reader takes style rules and the closed set of at-rules (`@media`, `@font-face`, `@keyframes`, `@property`, `@supports`); `@import` and every other at-rule is refused and never followed; a `url(...)` stays text; the bytes are bounded before parsing.

Not here: what a theme means (that is the token operator `fs-operator-theme`).

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
