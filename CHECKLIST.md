# fs-format-css: checklist

What is left to complete THIS repo (English; public). The package reads CSS into the checked value of `fs-object-stylesheet` and writes it back deterministically; the foreign tokenizer `cssparser` is used unchanged.

## Open
- [ ] The engine's theme reader (`fs-core-engine-theme`, its parse half) switches to this package in ONE wave: it reads stylesheet objects, deletes its own copy of the tokenizer loop, and no wrapper or re-export stays; its rows (comments before a rule are not part of its selector, ceilings) are already here as rows of this package.
- [ ] The directory entry `text/css`, `.css` (media type and file extension of the format family).
- [ ] The CI patch (`.fs/ci-patch.toml`) names a git rev of the value crate until it is indexed; the landing head has no patch and a lock from the index.
- [ ] Security rows from the security pair: hostile CSS (deep nesting, huge selectors and values, `url()`, `@import`, non-UTF-8); a fuzz or corpus row for the tokenizer wrapper.
- [ ] A refusal carries no position yet (line and column of the first refused rule): add if the theme editor needs it, as a closed field, never a parser message.
- [ ] Consumers of a `url(...)` in a value (the theme operator, an engine) refuse a remote scheme and a file scheme: this package only keeps the text and never fetches it; the refusal is the consumer's row.
- [ ] Release: the first tag after the value crate is indexed; no tag before.

## Rules this repo keeps
1. Bytes in, bytes out: no file, process, clock or network. `@import` is refused and never followed; `url()` stays text.
2. The tokenizer is foreign code: never forked, never patched; changes stay in this package.
3. A refusal names a closed cause, never a parser message and never the refused text.
