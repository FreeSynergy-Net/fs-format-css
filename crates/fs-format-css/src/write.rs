//! `write`: a stylesheet as deterministic CSS bytes.
//!
//! Pattern: Template – one fixed layout (a rule per block, a declaration per line, two spaces per level, no comment), so the same stylesheet
//! always gives the same bytes and `read(write(x)) == x`.

use std::fmt::Write as _;

use fs_object_stylesheet::{AtBody, Declaration, Rule, Stylesheet};

/// The CSS bytes of `sheet`.
#[must_use]
pub fn write(sheet: &Stylesheet) -> Vec<u8> {
    let mut out = String::new();
    rules(&mut out, sheet.rules(), 0);
    out.into_bytes()
}

fn rules(out: &mut String, list: &[Rule], level: usize) {
    let pad = "  ".repeat(level);
    for rule in list {
        match rule {
            Rule::Style {
                selector,
                declarations,
            } => {
                let _ = writeln!(out, "{pad}{} {{", selector.as_str());
                declaration_lines(out, declarations, level + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Rule::At(at) => {
                let _ = write!(out, "{pad}@{}", at.kind().name());
                if !at.prelude().is_empty() {
                    let _ = write!(out, " {}", at.prelude());
                }
                out.push_str(" {\n");
                match at.body() {
                    AtBody::Declarations(list) => declaration_lines(out, list, level + 1),
                    AtBody::Rules(inner) => rules(out, inner, level + 1),
                }
                let _ = writeln!(out, "{pad}}}");
            }
        }
    }
}

fn declaration_lines(out: &mut String, list: &[Declaration], level: usize) {
    let pad = "  ".repeat(level);
    for declaration in list {
        let important = if declaration.important() {
            " !important"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "{pad}{}: {}{important};",
            declaration.property().as_str(),
            declaration.value()
        );
    }
}
