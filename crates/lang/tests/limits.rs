//! Tests for parser resource limits.

use slash_lang::parser::errors::{LimitKind, ParseError};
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
}

#[test]
fn default_limits_accept_normal_programs() {
    assert!(slash_lang::parser::parse("/echo(hello) | /echo").is_ok());
}
