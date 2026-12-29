//! `CssProblem`: why CSS text is refused.
//!
//! Pattern: Value object – a plain code, compared by value; the code word is the name of the variant. A refusal names a closed cause, never a
//! message of the parser and never the refused text.

use fs_object_stylesheet::StylesheetProblem;

/// Why CSS text is refused; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CssProblem {
    /// More bytes than the limit; refused before anything is parsed.
    TooBig,
    /// The bytes are not UTF-8.
    NotUtf8,
    /// A rule or a declaration of a shape this reader does not take (no block, no colon, a rule inside a declaration block, ...).
    Syntax,
    /// The nesting of blocks is deeper than the limit.
    TooDeep,
    /// An at-rule outside the closed set, or a statement at-rule such as `@import` or `@charset`; it is refused, never followed.
    AtRuleNotAllowed,
    /// A part of the stylesheet is refused by the checked value (a limit, a selector, a property, a value, an at-rule shape).
    Sheet(StylesheetProblem),
}

impl CssProblem {
    /// The code word: the name of the variant, or the word of the value's problem.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::TooBig => "TooBig",
            Self::NotUtf8 => "NotUtf8",
            Self::Syntax => "Syntax",
            Self::TooDeep => "TooDeep",
            Self::AtRuleNotAllowed => "AtRuleNotAllowed",
            Self::Sheet(problem) => problem.word(),
        }
    }
}

impl From<StylesheetProblem> for CssProblem {
    fn from(problem: StylesheetProblem) -> Self {
        match problem {
            StylesheetProblem::AtRuleNotAllowed => Self::AtRuleNotAllowed,
            StylesheetProblem::TooDeep => Self::TooDeep,
            other => Self::Sheet(other),
        }
    }
}

impl std::fmt::Display for CssProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for CssProblem {}
