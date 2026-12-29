//! The CSS format: [`read`] (CSS bytes in, a checked [`Stylesheet`] out) and [`write`] (a stylesheet in, deterministic CSS bytes out).
//!
//! Pattern: Adapter (the foreign `cssparser` tokenizer behind one function, [`read`]) with Guard (the byte bound is checked before the first
//! token, the nesting before each block, and every part is made by the checked constructors of `fs-object-stylesheet`). Bytes in, bytes out:
//! no file, process, clock or network. `@import` is refused and never followed; a `url(...)` stays text and is never fetched.
//!
//! Not here: what a theme means (tokens, the subset of a look): that is `fs-operator-theme`. Not here either: the kind and the directory
//! entry `text/css`, `.css` (see CHECKLIST.md).

mod problem;
mod read;
mod write;

pub use fs_object_stylesheet::{Limits, Stylesheet};
pub use problem::CssProblem;
pub use read::read;
pub use write::write;
