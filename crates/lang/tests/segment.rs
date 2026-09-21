//! Tests variable segmentation edge cases and argument value reconstruction.

use slash_lang::parser::ast::Arg;
use slash_lang::parser::segment::{segment, Segment};

#[test]
fn plain_text_produces_single_literal() {
    let result = segment("hello").unwrap();
    assert_eq!(result, vec![Segment::Literal("hello".into())]);
}

#[test]
fn standalone_dollar_ident() {
    let result = segment("$FOO").unwrap();
    assert_eq!(result, vec![Segment::VarRef("FOO".into())]);
}

#[test]
fn braced_var_ref() {
    let result = segment("${BAR}").unwrap();
    assert_eq!(result, vec![Segment::VarRef("BAR".into())]);
}

#[test]
fn mixed_segments() {
    let result = segment("pre-$KEY-suf").unwrap();
    assert_eq!(
        result,
        vec![
            Segment::Literal("pre-".into()),
            Segment::VarRef("KEY".into()),
            Segment::Literal("-suf".into()),
        ]
    );
}

#[test]
fn unclosed_brace_is_error() {
    assert!(segment("${UNCLOSED").is_err());
}

#[test]
fn dollar_digit_stays_literal() {
    let result = segment("$123").unwrap();
    assert_eq!(result, vec![Segment::Literal("$123".into())]);
}

#[test]
fn dollar_at_end_stays_literal() {
    let result = segment("end$").unwrap();
    assert_eq!(result, vec![Segment::Literal("end$".into())]);
}

#[test]
fn multiple_vars() {
    let result = segment("$A/$B").unwrap();
    assert_eq!(
        result,
        vec![
            Segment::VarRef("A".into()),
            Segment::Literal("/".into()),
            Segment::VarRef("B".into()),
        ]
    );
}

#[test]
fn underscore_in_var_name() {
    let result = segment("${MY_VAR}").unwrap();
    assert_eq!(result, vec![Segment::VarRef("MY_VAR".into())]);
}

#[test]
fn empty_string_produces_empty_literal() {
    let result = segment("").unwrap();
    assert_eq!(result, vec![Segment::Literal(String::new())]);
}

#[test]
fn bare_dollar_sign_stays_literal() {
    let result = segment("$").unwrap();
    assert_eq!(result, vec![Segment::Literal("$".into())]);
}

#[test]
fn consecutive_vars() {
    let result = segment("$A$B").unwrap();
    assert_eq!(
        result,
        vec![Segment::VarRef("A".into()), Segment::VarRef("B".into())]
    );
}

#[test]
fn braced_and_bare_mixed() {
    let result = segment("${X}-$Y").unwrap();
    assert_eq!(
        result,
        vec![
            Segment::VarRef("X".into()),
            Segment::Literal("-".into()),
            Segment::VarRef("Y".into()),
        ]
    );
}

// --- Arg::value_str() ---

#[test]
fn value_str_none_when_no_value() {
    let arg = Arg {
        name: "flag".into(),
        value: None,
    };
    assert_eq!(arg.value_str(), None);
}

#[test]
fn value_str_returns_literal_content() {
    let arg = Arg {
        name: "target".into(),
        value: Some(vec![Segment::Literal("release".into())]),
    };
    assert_eq!(arg.value_str().as_deref(), Some("release"));
}

#[test]
fn value_str_concatenates_segments() {
    let arg = Arg {
        name: "msg".into(),
        value: Some(vec![
            Segment::Literal("hello-".into()),
            Segment::VarRef("WORLD".into()),
        ]),
    };
    // VarRef key is used as-is in value_str (for unresolved display)
    assert_eq!(arg.value_str().as_deref(), Some("hello-WORLD"));
}
