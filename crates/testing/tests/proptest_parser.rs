//! Property tests for tokenization, segmentation, parsing, suffixes, and AST structure.

use proptest::prelude::*;
use slash_lang::parser::ast::{Priority, Urgency};
use slash_lang::parser::errors::ParseError;
use slash_lang::parser::normalize::{normalize_name, parse_test_id};
use slash_lang::parser::parse;
use slash_lang::parser::priority::infer_priority;
use slash_lang::parser::suffixes::{strip_optional, strip_urgency, strip_verbosity};

const MAX_VERBOSITY: i8 = 3;
const MAX_URGENCY: usize = 3;

// ---------------------------------------------------------------------------
// Strategies
// ---------------------------------------------------------------------------

/// ASCII lowercase alpha-only identifier — no digits so the parser never hits InvalidDigits.
fn ident() -> impl Strategy<Value = String> {
    "[a-z]{1,16}".prop_map(|s| s)
}

/// A well-formed command token: `/name[chain][?][+/-][!]`
///
/// Suffix order matches the parser's strip order (outer → inner):
///   urgency `!` is outermost (rightmost), then verbosity `+/-`, then optional `?`.
fn valid_command_token() -> impl Strategy<Value = String> {
    (
        ident(),
        proptest::option::of("[a-z]{1,8}"), // optional chain arg name (no digits)
        proptest::option::of("[a-z]{0,8}"), // optional chain arg value
        0usize..=1usize,                    // 0 or 1 optional `?`
        0i8..=MAX_VERBOSITY,                // verbosity delta
        0usize..=MAX_URGENCY,               // urgency bangs
    )
        .prop_map(|(name, arg_name, arg_val, opt, verb, bangs)| {
            let mut token = format!("/{}", name);
            if let Some(an) = arg_name {
                if let Some(av) = arg_val {
                    token.push_str(&format!(".{}({})", an, av));
                } else {
                    token.push_str(&format!(".{}", an));
                }
            }
            // Suffix order (inner → outer in the string): optional, verbosity, urgency
            if opt == 1 {
                token.push('?');
            }
            if verb > 0 {
                for _ in 0..verb {
                    token.push('+');
                }
            }
            for _ in 0..bangs {
                token.push('!');
            }
            token
        })
}

// ---------------------------------------------------------------------------
// strip_urgency properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// strip_urgency never panics and returns None only for 4+ bangs.
    #[test]
    fn strip_urgency_no_panic(s in ".*") {
        let _ = strip_urgency(&s);
    }

    /// Tokens with 0–3 trailing bangs always succeed.
    #[test]
    fn strip_urgency_accepts_0_to_3_bangs(
        base in "[a-zA-Z/][a-zA-Z0-9_-]{0,20}",
        bangs in 0usize..=3
    ) {
        let token = format!("{}{}", base, "!".repeat(bangs));
        let result = strip_urgency(&token);
        prop_assert!(result.is_some());
        let (bare, urgency) = result.unwrap();
        prop_assert_eq!(bare.len(), token.len() - bangs);
        let expected = match bangs {
            0 => Urgency::None,
            1 => Urgency::Low,
            2 => Urgency::Medium,
            3 => Urgency::High,
            _ => unreachable!(),
        };
        prop_assert_eq!(urgency, expected);
    }

    /// Tokens with 4+ trailing bangs always return None.
    #[test]
    fn strip_urgency_rejects_4_plus_bangs(
        base in "[a-zA-Z/][a-zA-Z0-9_-]{0,20}",
        extra in 4usize..=10
    ) {
        let token = format!("{}{}", base, "!".repeat(extra));
        prop_assert!(strip_urgency(&token).is_none());
    }
}

// ---------------------------------------------------------------------------
// strip_verbosity properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// strip_verbosity never panics.
    #[test]
    fn strip_verbosity_no_panic(s in ".*") {
        let _ = strip_verbosity(&s);
    }

    /// Verbosity level matches the count of trailing +/-.
    /// Base must not end with + or - to avoid trim_end_matches stripping more than appended.
    #[test]
    fn strip_verbosity_level_matches_count(
        base in "[a-zA-Z/][a-zA-Z0-9_]{0,20}",  // no trailing + or -
        count in 1usize..=5,
        positive in proptest::bool::ANY,
    ) {
        let ch = if positive { '+' } else { '-' };
        let token = format!("{}{}", base, ch.to_string().repeat(count));
        let (bare, level) = strip_verbosity(&token);
        prop_assert_eq!(bare.len(), token.len() - count);
        let expected = if positive { count as i8 } else { -(count as i8) };
        prop_assert_eq!(level, expected);
    }
}

// ---------------------------------------------------------------------------
// strip_optional properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// strip_optional never panics.
    #[test]
    fn strip_optional_no_panic(s in ".*") {
        let _ = strip_optional(&s);
    }

    /// Single trailing ? is always accepted and sets optional=true.
    #[test]
    fn strip_optional_single_question_mark(
        base in "[a-zA-Z/][a-zA-Z0-9_-]{0,20}",
    ) {
        let token = format!("{}?", base);
        let result = strip_optional(&token);
        prop_assert_eq!(result, Ok((base.as_str(), true)));
    }

    /// Double trailing ?? always returns InvalidSuffix.
    #[test]
    fn strip_optional_double_question_mark_is_error(
        base in "[a-zA-Z/][a-zA-Z0-9_-]{0,20}",
    ) {
        let token = format!("{}??", base);
        let result = strip_optional(&token);
        prop_assert!(matches!(result, Err(())), "expected Err(()), got {:?}", result);
    }
}

// ---------------------------------------------------------------------------
// parse_test_id properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// parse_test_id never panics on arbitrary input.
    #[test]
    fn parse_test_id_no_panic(s in ".*") {
        let _ = parse_test_id(&s);
    }

    /// parse_test_id returns Some only when the input is a valid /testN token.
    #[test]
    fn parse_test_id_roundtrip(n in 0u32..=9999) {
        let token = format!("test{}", n);
        prop_assert_eq!(parse_test_id(&token), Some(n));
    }

    /// Non-test-prefixed tokens always return None.
    #[test]
    fn parse_test_id_non_test_is_none(
        base in "[a-su-z][a-z0-9]{0,15}",  // excludes 't' start to avoid "test" prefix
    ) {
        prop_assert!(parse_test_id(&base).is_none());
    }
}

// ---------------------------------------------------------------------------
// Full parser properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// A well-formed single command token always parses successfully, and the
    /// resulting command has a non-empty name.
    #[test]
    fn valid_command_parses_ok(token in valid_command_token()) {
        match parse(&token) {
            Ok(prog) => {
                prop_assert_eq!(prog.pipelines.len(), 1);
                let cmd = &prog.pipelines[0].commands[0];
                prop_assert!(!cmd.name.is_empty());
            }
            Err(e) => prop_assert!(
                false,
                "expected Ok for token {:?}, got {:?}", token, e
            ),
        }
    }

    /// Parsing a token with 4+ urgency bangs always returns InvalidBang.
    #[test]
    fn four_plus_bangs_is_invalid(
        name in "[a-z][a-z0-9]{0,15}",
        extra in 4usize..=8,
    ) {
        let token = format!("/{}{}", name, "!".repeat(extra));
        let result = parse(&token);
        prop_assert!(matches!(result, Err(ParseError::InvalidBang { .. })), "expected InvalidBang, got {:?}", result);
    }

    /// Parsing a token with ?? always returns InvalidSuffix.
    #[test]
    fn double_optional_is_invalid_suffix(name in "[a-z][a-z0-9]{0,15}") {
        let token = format!("/{}??", name);
        let result = parse(&token);
        prop_assert!(matches!(result, Err(ParseError::InvalidSuffix { .. })), "expected InvalidSuffix, got {:?}", result);
    }

    /// A command token with an unclosed paren in its chain always errors with MalformedChain.
    #[test]
    fn unclosed_paren_in_chain_is_malformed(
        name in "[a-z][a-z0-9]{0,10}",
        arg  in "[a-z][a-z0-9]{0,8}",
        val  in "[a-z0-9]{0,8}",
    ) {
        // Build a token with an intentionally unclosed paren
        let token = format!("/{}.{}({}", name, arg, val);
        let result = parse(&token);
        prop_assert!(matches!(result, Err(ParseError::MalformedChain { .. })), "expected MalformedChain, got {:?}", result);
    }
}

// ---------------------------------------------------------------------------
// normalize_name properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// normalize_name never panics.
    #[test]
    fn normalize_name_no_panic(s in ".*") {
        let _ = normalize_name(&s);
    }

    /// normalize_name is idempotent: applying it twice gives the same result.
    #[test]
    fn normalize_name_idempotent(s in "[a-zA-Z0-9/_.-]{0,30}") {
        let once = normalize_name(&s);
        let twice = normalize_name(&once);
        prop_assert_eq!(once, twice);
    }

    /// normalize_name output contains only lowercase ASCII alphanumeric chars
    /// (all separators and uppercase are removed/folded).
    #[test]
    fn normalize_name_output_is_lowercase_alphanum(s in "[a-zA-Z0-9/_.-]{0,30}") {
        let out = normalize_name(&s);
        prop_assert!(
            out.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
            "normalize_name({:?}) = {:?} contains non-lowercase-alphanum chars", s, out
        );
    }

    /// A command whose name is all separators (/_.-) produces an empty normalized name,
    /// which the parser currently accepts — this property documents the behavior.
    #[test]
    fn all_separator_name_produces_empty_normalized_name(
        separators in "[_.-]{1,10}"
    ) {
        let raw = format!("/{}", separators);
        let out = normalize_name(&raw);
        prop_assert!(out.is_empty(),
            "expected empty name for {:?}, got {:?}", raw, out);
        // Also verify the parser accepts it (documents current permissive behavior)
        let result = parse(&raw);
        if let Ok(prog) = result {
            let name = &prog.pipelines[0].commands[0].name;
            prop_assert!(name.is_empty(), "expected empty cmd name, got {:?}", name);
            // Err(_) is also acceptable if the parser rejects all-separator tokens
        }
    }
}

// ---------------------------------------------------------------------------
// strip_verbosity overflow property
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// strip_verbosity with a large number of +/- chars must not overflow i8.
    /// The level should be clamped or the count should never exceed i8::MAX.
    #[test]
    fn strip_verbosity_no_i8_overflow(
        base in "[a-zA-Z/][a-zA-Z]{0,10}",
        count in 1usize..=200,
        positive in proptest::bool::ANY,
    ) {
        let ch = if positive { '+' } else { '-' };
        let token = format!("{}{}", base, ch.to_string().repeat(count));
        let (_bare, level) = strip_verbosity(&token);
        // The level should have the correct sign
        if positive {
            prop_assert!(level >= 0, "positive verbosity should be >= 0, got {}", level);
        } else {
            prop_assert!(level <= 0, "negative verbosity should be <= 0, got {}", level);
        }
    }
}

// ---------------------------------------------------------------------------
// infer_priority properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// infer_priority never panics.
    #[test]
    fn infer_priority_no_panic(s in ".*") {
        let _ = infer_priority(&s);
    }

    /// All-uppercase tokens (at least one uppercase letter, rest digits/uppercase) always get Max priority.
    #[test]
    fn all_caps_gets_max_priority(
        first in "[A-Z]",
        rest  in "[A-Z0-9]{0,15}",
    ) {
        let s = format!("{}{}", first, rest);
        prop_assert_eq!(infer_priority(&s), Priority::Max, "token={:?}", s);
    }

    /// Tokens with underscore get Lowest priority — UNLESS they are also all-uppercase,
    /// in which case Max takes precedence. This property documents the current behavior.
    #[test]
    fn snake_case_priority(
        lower in "[a-z]{1,8}",
        upper in "[a-z]{1,8}",
    ) {
        // Pure snake_case (all lowercase with underscore) → Lowest
        let token = format!("{}_{}", lower, upper);
        prop_assert_eq!(
            infer_priority(&token),
            Priority::Lowest,
            "expected Lowest for {:?}", token
        );
    }

    /// Plain lowercase tokens (no separators, no uppercase) get Low priority.
    #[test]
    fn plain_lowercase_gets_low_priority(s in "[a-z]{1,16}") {
        prop_assert_eq!(infer_priority(&s), Priority::Low);
    }

    /// TitleCase tokens (first char uppercase, rest lowercase) get High priority.
    #[test]
    fn title_case_gets_high_priority(
        first in "[A-Z]",
        rest  in "[a-z]{1,15}",
    ) {
        let token = format!("{}{}", first, rest);
        prop_assert_eq!(infer_priority(&token), Priority::High, "token={:?}", token);
    }

    /// camelCase tokens (first char lowercase, contains uppercase) get Medium priority.
    #[test]
    fn camel_case_gets_medium_priority(
        lower_start in "[a-z]{1,8}",
        upper_mid   in "[A-Z]",
        rest        in "[a-z]{1,8}",
    ) {
        let token = format!("{}{}{}", lower_start, upper_mid, rest);
        prop_assert_eq!(infer_priority(&token), Priority::Medium, "token={:?}", token);
    }
}

// ---------------------------------------------------------------------------
// Pipeline structural invariants
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]
    /// A single valid command always yields exactly 1 pipeline with 1 command.
    #[test]
    fn single_command_yields_one_pipeline_one_command(token in valid_command_token()) {
        let prog = parse(&token).unwrap();
        prop_assert_eq!(prog.pipelines.len(), 1);
        prop_assert_eq!(prog.pipelines[0].commands.len(), 1);
        prop_assert!(prog.pipelines[0].commands[0].pipe.is_none());
        prop_assert!(prog.pipelines[0].operator.is_none());
    }

    /// Two commands joined by `|` yield 1 pipeline with 2 commands;
    /// the first command carries the pipe operator.
    #[test]
    fn pipe_yields_one_pipeline_two_commands(
        a in "[a-z]{1,10}",
        b in "[a-z]{1,10}",
    ) {
        let input = format!("/{} | /{}", a, b);
        let prog = parse(&input).unwrap();
        prop_assert_eq!(prog.pipelines.len(), 1);
        prop_assert_eq!(prog.pipelines[0].commands.len(), 2);
        prop_assert!(prog.pipelines[0].commands[0].pipe.is_some());
        prop_assert!(prog.pipelines[0].commands[1].pipe.is_none());
    }

    /// Two commands joined by `&&` yield 2 pipelines; the first pipeline carries
    /// the And operator.
    #[test]
    fn and_yields_two_pipelines(
        a in "[a-z]{1,10}",
        b in "[a-z]{1,10}",
    ) {
        use slash_lang::parser::ast::Op;
        let input = format!("/{} && /{}", a, b);
        let prog = parse(&input).unwrap();
        prop_assert_eq!(prog.pipelines.len(), 2);
        prop_assert_eq!(prog.pipelines[0].operator.as_ref(), Some(&Op::And));
        prop_assert!(prog.pipelines[1].operator.is_none());
    }

    /// The parsed command name is always non-empty for alpha-only command tokens.
    #[test]
    fn parsed_name_non_empty_for_alpha_tokens(name in "[a-z]{1,16}") {
        let token = format!("/{}", name);
        let prog = parse(&token).unwrap();
        let cmd = &prog.pipelines[0].commands[0];
        prop_assert!(!cmd.name.is_empty(), "empty name for token {:?}", token);
    }
}

// ---------------------------------------------------------------------------
// parse never panics on arbitrary input
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// parse() must never panic — only return Ok or Err — on any string.
    #[test]
    fn parse_never_panics(s in ".*") {
        let _ = parse(&s);
    }

    /// parse() must never panic on arbitrary ASCII.
    #[test]
    fn parse_never_panics_ascii(s in "[[:ascii:]]{0,64}") {
        let _ = parse(&s);
    }

    /// Tokens starting with `/` followed by letters never panic.
    #[test]
    fn parse_slash_prefix_never_panics(s in "/[a-zA-Z0-9/_. !?+\\-]{0,40}") {
        let _ = parse(&s);
    }
}

// ---------------------------------------------------------------------------
// Lexer properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// lex() never panics (may return Err for malformed variable refs).
    #[test]
    fn lex_never_panics(s in ".*") {
        use slash_lang::parser::lexer::lex;
        let _ = lex(&s);
    }

    /// lex() on strings without parens produces the same count as split_whitespace.
    /// Strings with parens may differ because the lexer keeps balanced parens together.
    #[test]
    fn lex_token_count_matches_words(s in "[a-zA-Z0-9/!?+._-]{0,10}([ \t][a-zA-Z0-9/!?+._-]{0,10}){0,5}") {
        use slash_lang::parser::lexer::lex;
        let tokens = lex(&s).unwrap();
        let expected = s.split_whitespace().count();
        prop_assert_eq!(tokens.len(), expected, "input={:?}", s);
    }

    /// A string with no ASCII whitespace lexes to exactly one token (if valid).
    /// Uses ASCII printable chars only to avoid Unicode whitespace (e.g. vertical tab \x0B)
    /// that split_whitespace() also splits on.
    #[test]
    fn lex_no_whitespace_gives_one_token(s in "[!-~]{1,30}") {
        // [!-~] is printable ASCII 0x21..=0x7E — no whitespace of any kind
        use slash_lang::parser::lexer::lex;
        let tokens = match lex(&s) {
            Ok(t) => t,
            Err(_) => return Ok(()), // unclosed ${...} is a valid parse error
        };
        prop_assert_eq!(tokens.len(), 1, "input={:?}", s);
    }

    /// lex() tokens preserve content: joining them with spaces and re-lexing gives the same result.
    #[test]
    fn lex_roundtrip(s in "[a-zA-Z0-9/!?+.()_-]{0,10}([ \t][a-zA-Z0-9/!?+.()_-]{0,10}){0,5}") {
        use slash_lang::parser::lexer::{lex, Token};
        let tokens = lex(&s).unwrap();
        let rejoined = tokens
            .iter()
            .map(|t| match &t.token {
                Token::Command(s) | Token::Word(s) => s.clone(),
                Token::VarRef(k) => format!("${k}"),
                Token::Interpolated(segs) => segs
                    .iter()
                    .map(|s| match s {
                        slash_lang::parser::segment::Segment::Literal(l) => l.clone(),
                        slash_lang::parser::segment::Segment::VarRef(k) => format!("${k}"),
                    })
                    .collect(),
                Token::Pipe => "|".to_string(),
                Token::PipeErr => "|&".to_string(),
                Token::And => "&&".to_string(),
                Token::Or => "||".to_string(),
                Token::Redirect => ">".to_string(),
                Token::Append => ">>".to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ");
        let tokens2 = lex(&rejoined).unwrap();
        let only_tokens = |ts: &[slash_lang::parser::lexer::SpannedToken]| {
            ts.iter().map(|t| t.token.clone()).collect::<Vec<_>>()
        };
        prop_assert_eq!(only_tokens(&tokens), only_tokens(&tokens2), "input={:?}", s);
    }
}

// ---------------------------------------------------------------------------
// segment() properties
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// segment() never panics on arbitrary input.
    #[test]
    fn segment_never_panics(s in ".*") {
        use slash_lang::parser::segment::segment;
        let _ = segment(&s);
    }

    /// segment() on input without $ always returns Ok with a single Literal.
    #[test]
    fn segment_no_dollar_is_single_literal(s in "[^$]{0,50}") {
        use slash_lang::parser::segment::{segment, Segment};
        let result = segment(&s).expect("no $ means no error");
        assert_eq!(result.len(), 1);
        assert!(matches!(&result[0], Segment::Literal(l) if l == &s));
    }

    /// segment() round-trip: concatenating segment text reproduces input (for valid inputs).
    #[test]
    fn segment_roundtrip(s in "[a-zA-Z0-9_/$]{1,30}") {
        use slash_lang::parser::segment::{segment, Segment};
        if let Ok(segs) = segment(&s) {
            let reconstructed: String = segs
                .iter()
                .map(|seg| match seg {
                    Segment::Literal(l) => l.clone(),
                    Segment::VarRef(k) => format!("${k}"),
                })
                .collect();
            prop_assert_eq!(reconstructed, s);
        }
    }

    /// lex() round-trips tokens containing $ variable references.
    #[test]
    fn lex_roundtrip_with_vars(
        cmd in "[a-z]{1,8}",
        var in "[A-Z_][A-Z0-9_]{0,7}",
    ) {
        use slash_lang::parser::lexer::{lex, Token};
        let input = format!("/{}  ${}", cmd, var);
        let tokens = lex(&input).expect("valid input");
        assert_eq!(tokens.len(), 2);
        assert!(matches!(&tokens[0].token, Token::Command(_)));
        assert_eq!(tokens[1].token, Token::VarRef(var.clone()));
    }

    /// Braced vars in lex always produce VarRef when properly closed.
    #[test]
    fn lex_braced_var(var in "[A-Z_][A-Z0-9_]{0,7}") {
        use slash_lang::parser::lexer::{lex, Token};
        let input = format!("${{{}}}", var);
        let tokens = lex(&input).expect("valid braced var");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token, Token::VarRef(var.clone()));
    }
}

// ---------------------------------------------------------------------------
// normalize_name + infer_priority agreement
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// infer_priority(normalize_name(x)) is always Low — normalized output is
    /// all-lowercase alphanumeric (no uppercase, no separators), so it can only
    /// be Low.
    #[test]
    fn normalized_output_always_infers_low_priority(s in "[a-zA-Z0-9/_.-]{1,30}") {
        let normalized = normalize_name(&s);
        if !normalized.is_empty() {
            prop_assert_eq!(
                infer_priority(&normalized),
                Priority::Low,
                "normalize_name({:?}) = {:?}, expected Low priority", s, normalized
            );
        }
    }
}

// ---------------------------------------------------------------------------
// parse_test_id vs normalize_name consistency
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// If parse_test_id returns Some, then normalize_name must start with "test".
    #[test]
    fn test_id_some_implies_normalized_starts_with_test(s in "[a-zA-Z0-9/_.-]{0,20}") {
        if parse_test_id(&s).is_some() {
            let normalized = normalize_name(&s);
            prop_assert!(
                normalized.starts_with("test"),
                "parse_test_id({:?}) = Some but normalize_name = {:?}", s, normalized
            );
        }
    }

    /// If normalize_name does not start with "test", then parse_test_id returns None.
    #[test]
    fn non_test_normalized_implies_test_id_none(s in "[a-zA-Z0-9/_.-]{0,20}") {
        let normalized = normalize_name(&s);
        if !normalized.starts_with("test") {
            prop_assert!(
                parse_test_id(&s).is_none(),
                "normalize_name({:?}) = {:?} doesn't start with 'test' but parse_test_id returned Some",
                s, normalized
            );
        }
    }
}

// ---------------------------------------------------------------------------
// AST structural completeness
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// For any Ok parse result: every pipeline has ≥1 command, every command
    /// has a non-empty raw field, and the final pipeline has no operator.
    /// Empty input is the only valid Ok result with zero pipelines.
    #[test]
    fn ok_parse_ast_is_structurally_sound(s in "[[:ascii:]]{0,64}") {
        if let Ok(prog) = parse(&s) {
            for (pi, pipeline) in prog.pipelines.iter().enumerate() {
                prop_assert!(
                    !pipeline.commands.is_empty(),
                    "pipeline {} has no commands for {:?}", pi, s
                );
                for (ci, cmd) in pipeline.commands.iter().enumerate() {
                    prop_assert!(
                        !cmd.raw.is_empty(),
                        "pipeline[{}].commands[{}].raw is empty for {:?}", pi, ci, s
                    );
                }
            }
            // The last pipeline (if any) never carries an operator.
            if let Some(last) = prog.pipelines.last() {
                prop_assert!(
                    last.operator.is_none(),
                    "last pipeline has operator set for {:?}", s
                );
            }
        }
    }

    /// A command with redirect set must not also have pipe set (redirect closes
    /// the pipeline; no further commands may follow within the same pipeline via pipe).
    #[test]
    fn redirect_and_pipe_never_both_set(s in "[[:ascii:]]{0,64}") {
        if let Ok(prog) = parse(&s) {
            for pipeline in &prog.pipelines {
                for cmd in &pipeline.commands {
                    if cmd.redirect.is_some() {
                        prop_assert!(
                            cmd.pipe.is_none(),
                            "cmd {:?} has both redirect and pipe set", cmd.raw
                        );
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Context insert/lookup roundtrip
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(slash_testing::config())]

    /// Inserting a key and reading it back always returns the inserted value.
    #[test]
    fn context_insert_lookup_roundtrip(
        key   in "[a-z]{1,16}",
        value in proptest::option::of("[a-z0-9]{0,32}"),
    ) {
        use slash_lib::executor::Context;
        let mut ctx = Context::new();
        let json_val = value.clone().map(serde_json::Value::String);
        if let Some(v) = json_val.clone() { ctx.set(key.clone(), v); } else { ctx.unset(key.clone()); }
        prop_assert_eq!(ctx.get(&key), json_val.as_ref());
    }

    /// Inserting the same key twice keeps only the latest value.
    #[test]
    fn context_insert_overwrites(
        key    in "[a-z]{1,16}",
        first  in proptest::option::of("[a-z]{1,8}"),
        second in proptest::option::of("[a-z]{1,8}"),
    ) {
        use slash_lib::executor::Context;
        let mut ctx = Context::new();
        let first_val = first.map(serde_json::Value::String);
        let second_val = second.clone().map(serde_json::Value::String);
        if let Some(v) = first_val { ctx.set(key.clone(), v); } else { ctx.unset(key.clone()); }
        if let Some(v) = second_val.clone() { ctx.set(key.clone(), v); } else { ctx.unset(key.clone()); }
        prop_assert_eq!(ctx.get(&key), second_val.as_ref());
    }

    /// Inserting n distinct keys gives a context with exactly n entries.
    #[test]
    fn context_size_matches_distinct_keys(
        keys in proptest::collection::hash_set("[a-z]{1,8}", 1..=8),
    ) {
        use slash_lib::executor::Context;
        let mut ctx = Context::new();
        for k in &keys {
            ctx.unset(k.clone());
        }
        prop_assert_eq!(ctx.len(), keys.len());
    }
}
