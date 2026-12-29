//! `read`: CSS bytes into a checked stylesheet.
//!
//! Pattern: Adapter (the foreign `cssparser` tokenizer cuts the text into blocks) with Guard (bytes before parsing, nesting before each block,
//! every part through the checked constructors of the value crate). The reader takes the grammar of a stylesheet and nothing more: style rules
//! and the at-rules of the closed set; a statement at-rule (`@import`, `@charset`) or an unknown at-rule is refused and never followed; a
//! `url(...)` stays part of a value as text; a rule inside a declaration block is refused.

use cssparser::{ParseError, ParseErrorKind, Parser, ParserInput, Token};
use fs_object_stylesheet::{
    AtBody, AtKind, AtRule, Declaration, Limits, Property, Rule, Selector, Stylesheet,
};

use crate::CssProblem;

type Failure<'i> = ParseError<'i, CssProblem>;

fn refuse<'i>(parser: &Parser<'i, '_>, why: CssProblem) -> Failure<'i> {
    parser.new_custom_error::<CssProblem, CssProblem>(why)
}

/// Reads `bytes` as a stylesheet within `limits`.
///
/// # Errors
/// [`CssProblem::TooBig`] and [`CssProblem::NotUtf8`] before anything is parsed; [`CssProblem::Syntax`], [`CssProblem::TooDeep`],
/// [`CssProblem::AtRuleNotAllowed`] while reading; [`CssProblem::Sheet`] when a part is refused by the checked value.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<Stylesheet, CssProblem> {
    if bytes.len() > limits.bytes() {
        return Err(CssProblem::TooBig);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| CssProblem::NotUtf8)?;
    let mut input = ParserInput::new(text);
    let mut parser = Parser::new(&mut input);
    let list = rules(&mut parser, 0, limits).map_err(unwrap)?;
    Ok(Stylesheet::new(list, limits)?)
}

fn unwrap(failure: Failure<'_>) -> CssProblem {
    match failure.kind {
        ParseErrorKind::Custom(problem) => problem,
        ParseErrorKind::Basic(_) => CssProblem::Syntax,
    }
}

/// How one rule's prelude ended.
enum End {
    Block,
    Statement,
    Input,
}

fn rules<'i>(
    parser: &mut Parser<'i, '_>,
    depth: usize,
    limits: &Limits,
) -> Result<Vec<Rule>, Failure<'i>> {
    let mut list = Vec::new();
    loop {
        parser.skip_whitespace();
        if parser.is_exhausted() {
            return Ok(list);
        }
        let start = parser.position();
        let mut at_name: Option<String> = None;
        let mut first = true;
        let end = loop {
            let token = match parser.next() {
                Ok(token) => token.clone(),
                Err(_) => break End::Input,
            };
            if first {
                if let Token::AtKeyword(name) = &token {
                    at_name = Some(name.to_ascii_lowercase());
                }
                first = false;
            }
            match token {
                Token::CurlyBracketBlock => break End::Block,
                Token::Semicolon => break End::Statement,
                _ => {}
            }
        };
        match end {
            End::Input => return Err(refuse(parser, CssProblem::Syntax)),
            End::Statement => {
                let why = if at_name.is_some() {
                    CssProblem::AtRuleNotAllowed
                } else {
                    CssProblem::Syntax
                };
                return Err(refuse(parser, why));
            }
            End::Block => {}
        }
        let prelude = parser
            .slice_from(start)
            .trim_end_matches('{')
            .trim()
            .to_owned();
        let rule = match at_name {
            Some(name) => at_rule(parser, &name, &prelude, depth, limits)?,
            None => style_rule(parser, &prelude, limits)?,
        };
        list.push(rule);
    }
}

fn style_rule<'i>(
    parser: &mut Parser<'i, '_>,
    prelude: &str,
    limits: &Limits,
) -> Result<Rule, Failure<'i>> {
    let selector = Selector::new(prelude, limits).map_err(|p| refuse(parser, p.into()))?;
    let declarations = parser.parse_nested_block(|block| declarations(block, limits))?;
    Ok(Rule::Style {
        selector,
        declarations,
    })
}

fn at_rule<'i>(
    parser: &mut Parser<'i, '_>,
    name: &str,
    prelude: &str,
    depth: usize,
    limits: &Limits,
) -> Result<Rule, Failure<'i>> {
    // the raw text of the at-keyword must be `@` and the name: an escape (`@\6d edia`) decodes to a name of another length and would cut the prelude wrong
    let raw_ok = prelude
        .get(..1 + name.len())
        .is_some_and(|head| head.starts_with('@') && head[1..].eq_ignore_ascii_case(name));
    if !raw_ok {
        return Err(refuse(parser, CssProblem::Syntax));
    }
    let kind = AtKind::from_name(name).map_err(|p| refuse(parser, p.into()))?;
    if depth >= limits.depth() {
        return Err(refuse(parser, CssProblem::TooDeep));
    }
    let after_name = prelude.get(1 + name.len()..).unwrap_or("").trim();
    let body = if matches!(kind, AtKind::FontFace | AtKind::Property) {
        AtBody::Declarations(parser.parse_nested_block(|block| declarations(block, limits))?)
    } else {
        AtBody::Rules(parser.parse_nested_block(|block| rules(block, depth + 1, limits))?)
    };
    let at = AtRule::new(kind, after_name, body, limits).map_err(|p| refuse(parser, p.into()))?;
    Ok(Rule::At(at))
}

fn declarations<'i>(
    block: &mut Parser<'i, '_>,
    limits: &Limits,
) -> Result<Vec<Declaration>, Failure<'i>> {
    let mut list = Vec::new();
    loop {
        block.skip_whitespace();
        if block.is_exhausted() {
            return Ok(list);
        }
        let name = match block.next()? {
            Token::Ident(name) => name.to_string(),
            Token::Semicolon => continue,
            _ => return Err(refuse(block, CssProblem::Syntax)),
        };
        block.expect_colon()?;
        let start = block.position();
        while let Ok(token) = block.next_including_whitespace() {
            if matches!(token, Token::Semicolon) {
                break;
            }
        }
        let raw = block.slice_from(start);
        let raw = raw.strip_suffix(';').unwrap_or(raw);
        // a comment inside a value is refused, never kept as raw text and never dropped silently
        if raw.contains("/*") {
            return Err(refuse(block, CssProblem::Syntax));
        }
        let (value, important) = split_important(raw.trim());
        let property = Property::new(&name, limits).map_err(|p| refuse(block, p.into()))?;
        let declaration = Declaration::new(property, value, important, limits)
            .map_err(|p| refuse(block, p.into()))?;
        list.push(declaration);
    }
}

/// The value without a trailing `!important` and whether it was there.
fn split_important(text: &str) -> (&str, bool) {
    let lower = text.to_ascii_lowercase();
    if let Some(head) = lower.strip_suffix("important") {
        let head = text[..head.len()].trim_end();
        if let Some(value) = head.strip_suffix('!') {
            return (value.trim_end(), true);
        }
    }
    (text, false)
}
