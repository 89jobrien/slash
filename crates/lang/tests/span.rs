//! Tests for byte-span type and line/col derivation.

use slash_lang::parser::span::{line_col, Span};

#[test]
fn span_len_and_is_empty() {
    assert_eq!(Span::new(2, 5).len(), 3);
    assert!(Span::new(4, 4).is_empty());
    assert!(!Span::new(4, 5).is_empty());
}

#[test]
fn line_col_is_one_based() {
    let src = "ab\ncde\nf";
    assert_eq!(line_col(src, Span::new(0, 1)), (1, 1));
    assert_eq!(line_col(src, Span::new(3, 4)), (2, 1));
    assert_eq!(line_col(src, Span::new(5, 6)), (2, 3));
    assert_eq!(line_col(src, Span::new(7, 8)), (3, 1));
}
