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
