//! What `read` takes and what it refuses, with the closed cause: the rows of the old theme reader and the hostile rows.

use fs_format_css::{CssProblem, Limits, read};
use fs_object_stylesheet::{AtBody, AtKind, Rule, StylesheetProblem};

fn read_text(text: &str) -> Result<fs_format_css::Stylesheet, CssProblem> {
    read(text.as_bytes(), &Limits::default())
}

#[test]
fn a_root_block_and_a_class_rule_are_read_in_order() {
    let sheet = read_text(
        ":root { --fs-radius: 4px; --fs-text: #112233 }\n.fs-card-title { color: var(--fs-text); font-size: 18px !important; }",
    )
    .unwrap();
    assert_eq!(sheet.rules().len(), 2);
    let Rule::Style {
        selector,
        declarations,
    } = &sheet.rules()[0]
    else {
        panic!("a style rule");
    };
    assert!(selector.is_root());
    assert_eq!(declarations.len(), 2);
    assert_eq!(declarations[0].property().as_str(), "--fs-radius");
    assert_eq!(declarations[0].value(), "4px");
    let Rule::Style {
        selector,
        declarations,
    } = &sheet.rules()[1]
    else {
        panic!("a style rule");
    };
    assert_eq!(selector.single_class(), Some("fs-card-title"));
    assert!(!declarations[0].important());
    assert!(declarations[1].important());
    assert_eq!(declarations[1].value(), "18px");
}

#[test]
fn a_comment_before_a_rule_is_not_part_of_its_selector() {
    let sheet = read_text("/* the card */\n.fs-card-title { color: red }").unwrap();
    let Rule::Style { selector, .. } = &sheet.rules()[0] else {
        panic!("a style rule");
    };
    assert_eq!(selector.as_str(), ".fs-card-title");
}

#[test]
fn an_empty_text_and_a_comment_only_text_are_empty_sheets() {
    assert_eq!(read_text("").unwrap().rules(), &[] as &[Rule]);
    assert_eq!(read_text("/* nothing */").unwrap().rules(), &[] as &[Rule]);
}

#[test]
fn media_font_face_keyframes_property_and_supports_are_read() {
    let sheet = read_text(
        "@media (min-width: 600px) { .a { color: red } }\n\
         @font-face { font-family: \"A\"; src: url(a.woff2) }\n\
         @keyframes spin { from { opacity: 0 } 50% { opacity: 1 } }\n\
         @property --fs-glow { syntax: \"<number>\"; inherits: false; initial-value: 0 }\n\
         @supports (display: grid) { .b { display: grid } }",
    )
    .unwrap();
    let kinds: Vec<AtKind> = sheet
        .rules()
        .iter()
        .map(|rule| match rule {
            Rule::At(at) => at.kind(),
            Rule::Style { .. } => panic!("an at-rule"),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            AtKind::Media,
            AtKind::FontFace,
            AtKind::Keyframes,
            AtKind::Property,
            AtKind::Supports
        ]
    );
    let Rule::At(font) = &sheet.rules()[1] else {
        panic!("an at-rule");
    };
    assert_eq!(font.prelude(), "");
    let AtBody::Declarations(list) = font.body() else {
        panic!("declarations");
    };
    assert_eq!(list[1].value(), "url(a.woff2)", "a url stays text");
}

#[test]
fn import_charset_and_unknown_at_rules_are_refused_and_never_followed() {
    for text in [
        "@import url(\"https://example.org/x.css\");",
        "@import \"x.css\";",
        "@charset \"utf-8\";",
        "@namespace svg url(http://www.w3.org/2000/svg);",
        "@layer base { .a { color: red } }",
        "@page { margin: 1cm }",
    ] {
        assert_eq!(
            read_text(text).unwrap_err(),
            CssProblem::AtRuleNotAllowed,
            "{text}"
        );
    }
}

#[test]
fn a_url_in_a_value_is_text_and_nothing_is_fetched() {
    let sheet = read_text(".a { background: url(https://example.org/a.png) }").unwrap();
    let Rule::Style { declarations, .. } = &sheet.rules()[0] else {
        panic!("a style rule");
    };
    assert_eq!(declarations[0].value(), "url(https://example.org/a.png)");
}

#[test]
fn the_bytes_are_bounded_before_parsing_and_must_be_utf8() {
    let small = Limits::builder().bytes(10).build().unwrap();
    assert_eq!(
        read(b".a { color: red }", &small).unwrap_err(),
        CssProblem::TooBig
    );
    assert_eq!(
        read(&[0xff, 0xfe, b'a'], &Limits::default()).unwrap_err(),
        CssProblem::NotUtf8
    );
}

#[test]
fn deep_nesting_is_refused_before_it_is_followed() {
    let deep = "@media a { @media b { @media c { .x { color: red } } } }";
    assert_eq!(read_text(deep).unwrap_err(), CssProblem::TooDeep);
    let braces = format!("{}{}", ".a {".repeat(5000), "}".repeat(5000));
    assert!(read_text(&braces).is_err());
}

#[test]
fn a_huge_selector_and_a_huge_value_are_refused_with_their_cause() {
    let selector = format!(".{} {{ color: red }}", "a".repeat(300));
    assert_eq!(
        read_text(&selector).unwrap_err(),
        CssProblem::Sheet(StylesheetProblem::SelectorTooLong)
    );
    let value = format!(".a {{ color: {} }}", "x".repeat(2000));
    assert_eq!(
        read_text(&value).unwrap_err(),
        CssProblem::Sheet(StylesheetProblem::ValueTooLong)
    );
}

#[test]
fn text_that_is_no_stylesheet_is_a_syntax_refusal() {
    for text in [
        ".a { color red }",
        "garbage without a block",
        ".a { .b { color: red } }",
        ".a { 12: red }",
    ] {
        assert!(read_text(text).is_err(), "{text}");
    }
    assert_eq!(read_text("no block").unwrap_err(), CssProblem::Syntax);
}

#[test]
fn the_refusal_word_is_a_closed_word_never_a_parser_message() {
    assert_eq!(CssProblem::TooBig.word(), "TooBig");
    assert_eq!(
        CssProblem::Sheet(StylesheetProblem::BadProperty).word(),
        "BadProperty"
    );
}

#[test]
fn a_comment_inside_a_value_is_refused() {
    assert_eq!(
        read_text(".a { color: red /* why */ }").unwrap_err(),
        CssProblem::Syntax
    );
    assert_eq!(
        read_text(".a { color: /* why */ red }").unwrap_err(),
        CssProblem::Syntax
    );
}

#[test]
fn an_escaped_at_keyword_is_refused() {
    assert_eq!(
        read_text("@\\6d edia (min-width: 1px) { .a { color: red } }").unwrap_err(),
        CssProblem::Syntax
    );
    assert!(read_text("@media (min-width: 1px) { .a { color: red } }").is_ok());
    assert!(read_text("@MEDIA (min-width: 1px) { .a { color: red } }").is_ok());
}

#[test]
fn a_comment_inside_a_selector_is_refused() {
    assert_eq!(
        read_text(".a /* why */ .b { color: red }").unwrap_err(),
        CssProblem::Sheet(StylesheetProblem::SelectorCharacter)
    );
}

#[test]
fn deeply_nested_brackets_in_a_value_are_bounded_by_the_value_ceiling() {
    let value = format!(
        ".a {{ width: {}1px{} }}",
        "calc(".repeat(2000),
        ")".repeat(2000)
    );
    assert!(read_text(&value).is_err());
    let shallow = ".a { width: calc((1px + 2px) * (3 + (4 - 1))) }";
    assert!(read_text(shallow).is_ok());
}
