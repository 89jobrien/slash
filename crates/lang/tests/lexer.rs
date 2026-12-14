//! Tests whitespace tokenization and operator and redirection classification.

use slash_lang::parser::errors::ParseError;
use slash_lang::parser::lexer::{lex, SpannedToken, Token};
use slash_lang::parser::span::Span;

#[test]
fn tokens_carry_byte_spans() {
    let tokens = lex("/a | /b").unwrap();
    assert_eq!(
        tokens[0],
        SpannedToken {
            token: Token::Command("/a".to_string()),
            span: Span::new(0, 2)
        }
    );
    assert_eq!(tokens[1].span, Span::new(3, 4));
    assert_eq!(tokens[2].span, Span::new(5, 7));
}

#[test]
fn splits_on_whitespace_only() {
    let tokens: Vec<Token> = lex("/a  /b\n/c\targ")
        .unwrap()
        .into_iter()
        .map(|t| t.token)
        .collect();
    assert_eq!(
        tokens,
        vec![
            Token::Command("/a".to_string()),
            Token::Command("/b".to_string()),
            Token::Command("/c".to_string()),
            Token::Word("arg".to_string()),
        ]
    );
}

#[test]
fn classifies_operators_and_redirections() {
    let tokens: Vec<Token> = lex("/a | /b |& /c && /d || /e > out >> log")
        .unwrap()
        .into_iter()
        .map(|t| t.token)
        .collect();
    assert_eq!(
        tokens,
        vec![
            Token::Command("/a".to_string()),
            Token::Pipe,
            Token::Command("/b".to_string()),
            Token::PipeErr,
            Token::Command("/c".to_string()),
            Token::And,
            Token::Command("/d".to_string()),
            Token::Or,
            Token::Command("/e".to_string()),
            Token::Redirect,
            Token::Word("out".to_string()),
            Token::Append,
            Token::Word("log".to_string()),
        ]
    );
}

#[test]
fn unclosed_variable_span_is_source_offset() {
    let err = lex("/echo ${UNCLOSED").unwrap_err();
    assert!(matches!(
        err,
        ParseError::UnclosedVariable { .. } if err.span() == Span::new(6, 16)
    ));
}
