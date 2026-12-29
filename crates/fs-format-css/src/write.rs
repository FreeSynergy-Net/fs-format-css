//! `write`: a stylesheet as deterministic CSS bytes.
//!
//! Pattern: Template – one fixed layout (a rule per block, a declaration per line, two spaces per level, no comment), so the same stylesheet
//! always gives the same bytes and `read(write(x)) == x`.

use fs_object_stylesheet::{AtBody, Declaration, Rule, Stylesheet};

/// The CSS bytes of `sheet`.
#[must_use]
pub fn write(sheet: &Stylesheet) -> Vec<u8> {
    let mut out = String::new();
    rules(&mut out, sheet.rules(), 0);
    out.into_bytes()
}

fn rules(out: &mut String, list: &[Rule], level: usize) {
    for rule in list {
        let pad = "  ".repeat(level);
        match rule {
            Rule::Style {
                selector,
                declarations,
            } => {
                out.push_str(&format!("{pad}{} {{\n", selector.as_str()));
                declaration_lines(out, declarations, level + 1);
                out.push_str(&format!("{pad}}}\n"));
            }
            Rule::At(at) => {
                let prelude = if at.prelude().is_empty() {
                    String::new()
                } else {
                    format!(" {}", at.prelude())
                };
                out.push_str(&format!("{pad}@{}{prelude} {{\n", at.kind().name()));
                match at.body() {
                    AtBody::Declarations(list) => declaration_lines(out, list, level + 1),
                    AtBody::Rules(inner) => rules(out, inner, level + 1),
                }
                out.push_str(&format!("{pad}}}\n"));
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
        out.push_str(&format!(
            "{pad}{}: {}{important};\n",
            declaration.property().as_str(),
            declaration.value()
        ));
    }
}
