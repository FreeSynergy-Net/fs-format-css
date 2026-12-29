# fs-format-css: checklist

Origin: ruling 13071 (theme CSS as objects, token operator, engine capabilities), R1 and R6. The parse half of the theme reader of the engine kit (`theme_css.rs`, wrapped `cssparser`) moves here: ONE CSS reader, and its output is objects of the kind `stylesheet` (repo `fs-object-stylesheet`). The extract half becomes the token operator in `fs-operator-theme` (stylesheet objects plus an engine profile in; the token set, the subset rules and the left-out list out). The head of the kit lands as it is; the split is ONE wave when this package exists (the kit is its only consumer: no wrapper and no re-export stays).

- [ ] Shape row first: the package follows the format package pattern (`read` and `write`, one `Limits`, caps before parsing), the directory entry `text/css`, `.css`; the parser is a wrapped existing crate (`cssparser`), never forked, never patched.
- [ ] `read(bytes) -> stylesheet objects`: rules, selectors, declarations, at-rules (custom properties, `@media`, `@font-face` as data), with every bound (size, rule count, nesting depth, selector length, declaration count) checked before and while parsing; hostile input: no `@import` is followed, no `url()` is fetched, no file is read.
- [ ] Take over what exists from the kit's CSS reader (the head named by the engine owner): rows move with the code, then the kit's copy is deleted in the same wave.
- [ ] `write(stylesheet) -> bytes`: deterministic, so a theme round trips.
- [ ] A refused input names its cause (own closed list of words), never a parser message.
- [ ] Pin: `fs-object-stylesheet` from the index at landing, no ci-patch.
- [ ] Security rows from the security pair (hostile CSS: deep nesting, huge selectors, `url()` and `@import`, non-UTF-8).
