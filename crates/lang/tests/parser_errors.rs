//! Tests parser error variants, token spans, and display messages.

use slash_lang::parser::errors::ParseError;
use slash_lang::parser::parse;
use slash_lang::parser::span::Span;

#[test]
fn invalid_bang_position() {
    let err = parse("/a ! /b").unwrap_err();
    assert_eq!(
        err,
        ParseError::InvalidBang {
            token: "!".to_string(),
            span: Span::new(3, 4)
        }
    );
}

#[test]
fn invalid_bang_too_many_exclamations() {
    let err = parse("/a!!!!").unwrap_err();
    assert_eq!(
        err,
        ParseError::InvalidBang {
            token: "/a!!!!".to_string(),
            span: Span::new(0, 6)
        }
    );
}

#[test]
fn missing_operator_two_commands() {
    let err = parse("/a /b").unwrap_err();
    assert_eq!(
        err,
        ParseError::MissingOperator {
            token: "/b".to_string(),
            span: Span::new(3, 5)
        }
    );
}

#[test]
fn invalid_redirection_no_target() {
    let err = parse("/a >").unwrap_err();
    assert_eq!(
        err,
        ParseError::InvalidRedirection {
            token: ">".to_string(),
            span: Span::new(3, 4)
        }
    );
}

#[test]
fn invalid_suffix_double_optional() {
    let err = parse("/a??").unwrap_err();
    assert_eq!(
        err,
        ParseError::InvalidSuffix {
            token: "/a??".to_string(),
            span: Span::new(0, 4)
        }
    );
}

#[test]
fn invalid_digits_in_command() {
    let err = parse("/a3b").unwrap_err();
    assert_eq!(
        err,
        ParseError::InvalidDigits {
            token: "/a3b".to_string(),
            span: Span::new(0, 4)
        }
    );
}

#[test]
fn missing_operator_leading_pipe() {
    let err = parse("| /a").unwrap_err();
    assert_eq!(
        err,
        ParseError::MissingOperator {
            token: "|".to_string(),
            span: Span::new(0, 1)
        }
    );
}

#[test]
fn display_includes_token_and_position() {
    let err = parse("/a ! /b").unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("bytes 3..4"), "expected byte span in: {msg}");
    assert!(msg.contains('!'), "expected token in: {msg}");
}

#[test]
fn empty_program_rejected() {
    assert!(matches!(
        parse("").unwrap_err(),
        ParseError::EmptyProgram { .. }
    ));
    assert!(matches!(
        parse("  \n ").unwrap_err(),
        ParseError::EmptyProgram { .. }
    ));
}

#[test]
fn empty_command_name_rejected() {
    for src in ["/", "/_", "/--", "/ | /echo"] {
        assert!(
            matches!(parse(src).unwrap_err(), ParseError::EmptyCommandName { .. }),
            "src={src}"
        );
    }
}

#[test]
fn trailing_operators_rejected() {
    for src in ["/echo |", "/echo &&", "/echo ||", "/echo |&"] {
        assert!(
            matches!(parse(src).unwrap_err(), ParseError::TrailingOperator { .. }),
            "src={src}"
        );
    }
}

#[test]
fn invalid_redirection_operator_as_target() {
    let err = parse("/a > &&").unwrap_err();
    assert_eq!(
        err,
        ParseError::InvalidRedirection {
            token: ">".to_string(),
            span: Span::new(3, 4)
        }
    );
}
