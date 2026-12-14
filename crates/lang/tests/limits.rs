//! Tests for parser resource limits.

use slash_lang::parser::errors::{LimitKind, ParseError};
use slash_lang::parser::span::Span;
use slash_lang::parser::{parse_with_limits, ParseLimits};

fn tight() -> ParseLimits {
    ParseLimits {
        max_source_bytes: 10,
        max_tokens: 100,
        max_pipelines: 100,
        max_commands_per_pipeline: 100,
        max_paren_depth: 64,
    }
}

#[test]
fn source_bytes_limit() {
    let err = parse_with_limits("/echo(hello world)", &tight()).unwrap_err();
    assert!(matches!(
        err,
        ParseError::LimitExceeded {
            kind: LimitKind::SourceBytes,
            ..
        }
    ));
    assert_eq!(err.span(), Span::new(10, 18));
}

fn roomy() -> ParseLimits {
    ParseLimits {
        max_source_bytes: 65_536,
        ..tight()
    }
}

#[test]
fn pipelines_limit() {
    let limits = ParseLimits {
        max_pipelines: 2,
        ..roomy()
    };
    let err = parse_with_limits("/a && /b && /c", &limits).unwrap_err();
    assert!(matches!(
        err,
        ParseError::LimitExceeded {
            kind: LimitKind::Pipelines,
            ..
        }
    ));
}

#[test]
fn commands_per_pipeline_limit() {
    let limits = ParseLimits {
        max_commands_per_pipeline: 1,
        ..roomy()
    };
    let err = parse_with_limits("/a | /b", &limits).unwrap_err();
    assert!(matches!(
        err,
        ParseError::LimitExceeded {
            kind: LimitKind::CommandsPerPipeline,
            ..
        }
    ));
}

#[test]
fn tokens_limit() {
    let limits = ParseLimits {
        max_tokens: 2,
        ..roomy()
    };
    let err = parse_with_limits("/a | /b | /c", &limits).unwrap_err();
    assert!(matches!(
        err,
        ParseError::LimitExceeded {
            kind: LimitKind::Tokens,
            ..
        }
    ));
    // First excess token is `/b` at bytes 5..7.
    assert_eq!(err.span(), Span::new(5, 7));
}

#[test]
fn default_limits_accept_normal_programs() {
    assert!(slash_lang::parser::parse("/echo(hello) | /echo").is_ok());
}
