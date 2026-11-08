---
status: done
---

# Plan: Variable Expansion in the Tokenizer

Date: 2026-05-31

## Goal

Make the slash-lang parser structurally aware of variable references (`$KEY`,
`${KEY}`) without performing resolution — enabling better errors, static
analysis, and future interpolation syntax.

## Architecture

- Crates affected: `slash-lang`, `slash-lib`, `slash-core`, `slash-testing`
- New types: `Segment` enum, `segment()` function in `parser/segment.rs`
- Data flow: raw string -> `segment()` -> `Vec<Segment>` stored in AST ->
  resolved at execution by `SlenvLoader`

## Tech Stack

- Rust 2021 edition, `thiserror` for errors
- No new external dependencies

## Tasks

### Task 1: Add `Segment` type and `segment()` function

**Crate**: `slash-lang`
**File(s)**: `crates/lang/src/parser/segment.rs`
**Run**: `cargo nextest run -p slash-lang -- segment`

1. Write failing test:

   ```rust
   // crates/lang/tests/segment.rs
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
   ```

   Run: `cargo nextest run -p slash-lang -- segment`
   Expected: FAIL (module does not exist)

2. Implement:

   ```rust
   // crates/lang/src/parser/segment.rs
   use crate::parser::errors::ParseError;

   /// A fragment of an interpolated string.
   #[derive(Debug, Clone, PartialEq)]
   pub enum Segment {
       /// Literal text (no variable reference).
       Literal(String),
       /// A variable reference: `$KEY` or `${KEY}`.
       VarRef(String),
   }

   /// Parse a raw string into segments, recognizing `$KEY` and `${KEY}` patterns.
   ///
   /// Returns `ParseError` if `${` appears without a closing `}`.
   pub fn segment(input: &str) -> Result<Vec<Segment>, ParseError> {
       let mut segments: Vec<Segment> = Vec::new();
       let bytes = input.as_bytes();
       let len = bytes.len();
       let mut i = 0;
       let mut literal_start = 0;

       while i < len {
           if bytes[i] == b'$' && i + 1 < len {
               if bytes[i + 1] == b'{' {
                   // Braced variable reference.
                   let close = input[i + 2..]
                       .find('}')
                       .ok_or_else(|| ParseError::UnclosedVariable {
                           token: input.to_string(),
                           position: i,
                       })?;
                   // Flush preceding literal.
                   if i > literal_start {
                       segments.push(Segment::Literal(input[literal_start..i].to_string()));
                   }
                   let key = &input[i + 2..i + 2 + close];
                   segments.push(Segment::VarRef(key.to_string()));
                   i = i + 3 + close; // skip past '}'
                   literal_start = i;
                   continue;
               } else if bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_' {
                   // Bare variable reference.
                   let start = i + 1;
                   let mut end = start;
                   while end < len
                       && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
                   {
                       end += 1;
                   }
                   // Flush preceding literal.
                   if i > literal_start {
                       segments.push(Segment::Literal(input[literal_start..i].to_string()));
                   }
                   let key = &input[start..end];
                   segments.push(Segment::VarRef(key.to_string()));
                   i = end;
                   literal_start = i;
                   continue;
               }
           }
           i += 1;
       }

       // Flush trailing literal.
       if literal_start < len {
           segments.push(Segment::Literal(input[literal_start..].to_string()));
       }

       // Edge case: empty input.
       if segments.is_empty() {
           segments.push(Segment::Literal(String::new()));
       }

       Ok(segments)
   }
   ```

3. Register the module in `crates/lang/src/parser/mod.rs`:

   Add `pub mod segment;` alongside the other `pub mod` declarations (line 245
   area).

4. Re-export from `crates/lang/src/lib.rs` if needed (check existing exports).

5. Verify:

   ```text
   cargo nextest run -p slash-lang -- segment   → all green
   cargo clippy -p slash-lang -- -D warnings    → zero warnings
   ```

6. Run: `git branch --show-current`
   Commit: `git commit -m "feat(lang): add Segment type and segment() parser"`

---

### Task 2: Add `ParseError::UnclosedVariable` variant

**Crate**: `slash-lang`
**File(s)**: `crates/lang/src/parser/errors.rs`
**Run**: `cargo nextest run -p slash-lang`

1. Write failing test (already covered by Task 1's `unclosed_brace_is_error`).

2. Implement — add variant to `ParseError`:

   ```rust
   // In crates/lang/src/parser/errors.rs, add:
   #[error("unclosed variable reference at position {position}: {token:?} (${{ requires a closing }})")]
   UnclosedVariable { token: String, position: usize },
   ```

3. Verify:

   ```text
   cargo nextest run -p slash-lang    → all green
   cargo clippy -p slash-lang -- -D warnings  → zero warnings
   ```

4. Run: `git branch --show-current`
   Commit: `git commit -m "feat(lang): add UnclosedVariable parse error"`

Note: Tasks 1 and 2 are co-dependent — implement together in one commit.

---

### Task 3: Add `Token::VarRef` and `Token::Interpolated` to lexer

**Crate**: `slash-lang`
**File(s)**: `crates/lang/src/parser/lexer.rs`
**Run**: `cargo nextest run -p slash-lang -- lex`

1. Write failing test:

   ```rust
   // crates/lang/tests/lexer_vars.rs
   use slash_lang::parser::lexer::{lex, Token};
   use slash_lang::parser::segment::Segment;

   #[test]
   fn standalone_var_becomes_varref_token() {
       let tokens = lex("/echo $FOO").unwrap();
       assert_eq!(tokens[0], Token::Command("/echo".into()));
       assert_eq!(tokens[1], Token::VarRef("FOO".into()));
   }

   #[test]
   fn interpolated_word_token() {
       let tokens = lex("/echo pre-$X-suf").unwrap();
       assert_eq!(tokens[0], Token::Command("/echo".into()));
       assert_eq!(
           tokens[1],
           Token::Interpolated(vec![
               Segment::Literal("pre-".into()),
               Segment::VarRef("X".into()),
               Segment::Literal("-suf".into()),
           ])
       );
   }

   #[test]
   fn plain_word_unchanged() {
       let tokens = lex("/echo hello").unwrap();
       assert_eq!(tokens[1], Token::Word("hello".into()));
   }

   #[test]
   fn unclosed_brace_in_word_is_error() {
       assert!(lex("/echo ${BAD").is_err());
   }
   ```

   Run: `cargo nextest run -p slash-lang -- lex`
   Expected: FAIL (new variants don't exist)

2. Implement — update `Token` enum and `classify()`:

   ```rust
   // crates/lang/src/parser/lexer.rs
   use crate::parser::errors::ParseError;
   use crate::parser::segment::{segment, Segment};

   #[derive(Debug, Clone, PartialEq)]
   pub enum Token {
       Command(String),
       Pipe,
       PipeErr,
       And,
       Or,
       Redirect,
       Append,
       Word(String),
       VarRef(String),
       Interpolated(Vec<Segment>),
   }

   pub fn lex(input: &str) -> Result<Vec<Token>, ParseError> {
       let raw_tokens = split_respecting_parens(input);
       raw_tokens.into_iter().map(|s| classify(&s)).collect()
   }

   fn classify(s: &str) -> Result<Token, ParseError> {
       match s {
           "|" => Ok(Token::Pipe),
           "|&" => Ok(Token::PipeErr),
           "&&" => Ok(Token::And),
           "||" => Ok(Token::Or),
           ">" => Ok(Token::Redirect),
           ">>" => Ok(Token::Append),
           _ if s.starts_with('/') => Ok(Token::Command(s.to_string())),
           _ if s.contains('$') => {
               let segments = segment(s)?;
               if segments.len() == 1 {
                   match segments.into_iter().next().unwrap() {
                       Segment::VarRef(key) => Ok(Token::VarRef(key)),
                       Segment::Literal(lit) => Ok(Token::Word(lit)),
                   }
               } else {
                   Ok(Token::Interpolated(segments))
               }
           }
           _ => Ok(Token::Word(s.to_string())),
       }
   }
   ```

   Note: `lex()` return type changes from mapping infallible `classify` to
   collecting `Result`s. The `split_respecting_parens` function is unchanged.

3. Update `token_str()` in `parser/mod.rs` to handle new variants:

   ```rust
   fn token_str(token: &Token) -> String {
       match token {
           Token::Command(s) | Token::Word(s) => s.clone(),
           Token::VarRef(k) => format!("${}", k),
           Token::Interpolated(segs) => segs
               .iter()
               .map(|s| match s {
                   Segment::Literal(l) => l.clone(),
                   Segment::VarRef(k) => format!("${}", k),
               })
               .collect(),
           Token::Pipe => "|".to_string(),
           Token::PipeErr => "|&".to_string(),
           Token::And => "&&".to_string(),
           Token::Or => "||".to_string(),
           Token::Redirect => ">".to_string(),
           Token::Append => ">>".to_string(),
       }
   }
   ```

4. Update `parser/mod.rs` match arms for `Token::VarRef` and
   `Token::Interpolated` — treat them as word-position tokens (same error path
   as `Token::Word` when not after a pipe):

   ```rust
   Token::Word(w) => { /* existing error logic */ }
   Token::VarRef(k) => {
       return Err(ParseError::MissingOperator {
           token: format!("${}", k),
           position: i,
       });
   }
   Token::Interpolated(segs) => {
       return Err(ParseError::MissingOperator {
           token: token_str(token),
           position: i,
       });
   }
   ```

5. Verify:

   ```text
   cargo nextest run -p slash-lang    → all green
   cargo clippy -p slash-lang -- -D warnings  → zero warnings
   ```

6. Run: `git branch --show-current`
   Commit: `git commit -m "feat(lang): add VarRef and Interpolated token variants"`

---

### Task 4: Change `Arg.value` and `Command.primary` to `Vec<Segment>`

**Crate**: `slash-lang`
**File(s)**: `crates/lang/src/parser/ast.rs`, `crates/lang/src/parser/chain.rs`,
`crates/lang/src/parser/mod.rs`
**Run**: `cargo nextest run -p slash-lang`

1. Write failing test:

   ```rust
   // crates/lang/tests/chain_vars.rs
   use slash_lang::parser::parse;
   use slash_lang::parser::segment::Segment;

   #[test]
   fn primary_with_var_ref() {
       let program = parse("/deploy($ENV)").unwrap();
       let cmd = &program.pipelines[0].commands[0];
       assert_eq!(
           cmd.primary,
           Some(vec![Segment::VarRef("ENV".into())])
       );
   }

   #[test]
   fn arg_value_with_var_ref() {
       let program = parse("/build.target($TARGET)").unwrap();
       let cmd = &program.pipelines[0].commands[0];
       assert_eq!(
           cmd.args[0].value,
           Some(vec![Segment::VarRef("TARGET".into())])
       );
   }

   #[test]
   fn plain_arg_value_is_literal() {
       let program = parse("/build.target(release)").unwrap();
       let cmd = &program.pipelines[0].commands[0];
       assert_eq!(
           cmd.args[0].value,
           Some(vec![Segment::Literal("release".into())])
       );
   }
   ```

   Run: `cargo nextest run -p slash-lang -- chain_vars`
   Expected: FAIL (type mismatch)

2. Implement — update `ast.rs`:

   ```rust
   // crates/lang/src/parser/ast.rs
   use crate::parser::segment::Segment;

   #[derive(Debug, Clone, PartialEq)]
   pub struct Arg {
       pub name: String,
       pub value: Option<Vec<Segment>>,
   }

   // In Command struct:
   pub primary: Option<Vec<Segment>>,
   ```

3. Update `chain.rs` — `parse_arg()` calls `segment()` on the value:

   ```rust
   use crate::parser::segment::{segment, Segment};

   fn parse_arg(seg: &str) -> Result<Arg, ()> {
       if let Some((name, rest)) = seg.split_once('(') {
           let value_str = rest.strip_suffix(')').ok_or(())?;
           let value = if value_str.is_empty() {
               None
           } else {
               Some(segment(value_str).map_err(|_| ())?)
           };
           Ok(Arg {
               name: name.to_string(),
               value,
           })
       } else {
           Ok(Arg {
               name: seg.to_string(),
               value: None,
           })
       }
   }
   ```

4. Update `parse_builder_chain()` — primary becomes `Option<Vec<Segment>>`:

   ```rust
   let primary = if primary_val.is_empty() {
       None
   } else {
       Some(segment(primary_val).map_err(|_| ())?)
   };
   ```

   Update `ChainParts`:

   ```rust
   pub struct ChainParts {
       pub name: String,
       pub primary: Option<Vec<Segment>>,
       pub args: Vec<Arg>,
   }
   ```

5. Update `parser/mod.rs` line 225 — `cmd.primary = parts.primary;` (unchanged,
   types now match).

6. Fix existing tests that use `.value.as_deref()` — change to segment
   comparisons:

   ```rust
   // Before: assert_eq!(cmd.args[0].value.as_deref(), Some("release"));
   // After:
   assert_eq!(
       cmd.args[0].value,
       Some(vec![Segment::Literal("release".into())])
   );
   ```

7. Verify:

   ```text
   cargo nextest run -p slash-lang    → all green
   cargo clippy -p slash-lang -- -D warnings  → zero warnings
   ```

8. Run: `git branch --show-current`
   Commit: `git commit -m "feat(lang): use Vec<Segment> for arg values and primary"`

---

### Task 5: Update `slash-lib` registry to resolve segments

**Crate**: `slash-lib`
**File(s)**: `crates/lib/src/registry.rs`
**Run**: `cargo nextest run -p slash-lib`

1. Write failing test:

   ```rust
   // In crates/lib/tests or inline — verify compilation first
   // The existing tests will fail because registry.rs calls
   // `self.env.resolve(p)` on what is now Vec<Segment>.
   ```

   Run: `cargo check -p slash-lib`
   Expected: FAIL (type error)

2. Implement — add `resolve_segments` helper to `SlenvLoader`:

   ```rust
   // crates/core/src/env.rs (or a shared location)
   use slash_lang::parser::segment::Segment;

   impl SlenvLoader {
       /// Resolve a sequence of segments into a single string.
       pub fn resolve_segments(&self, segments: &[Segment]) -> String {
           let mut result = String::new();
           for seg in segments {
               match seg {
                   Segment::Literal(lit) => result.push_str(lit),
                   Segment::VarRef(key) => {
                       if let Some(val) = self.lookup(key) {
                           warn_if_secret(key, &val);
                           result.push_str(&val);
                       } else {
                           // Unresolved — leave as $KEY
                           result.push('$');
                           result.push_str(key);
                       }
                   }
               }
           }
           result
       }
   }
   ```

3. Update `crates/lib/src/registry.rs`:

   ```rust
   // Before:
   let primary = cmd.primary.as_ref().map(|p| self.env.resolve(p));
   // After:
   let primary = cmd.primary.as_ref().map(|p| self.env.resolve_segments(p));

   // Before:
   value: a.value.as_ref().map(|v| self.env.resolve(v)),
   // After:
   value: a.value.as_ref().map(|v| self.env.resolve_segments(v)),
   ```

   Note: The resolved `Arg` passed to builtins needs to produce `String`
   values. Introduce a `ResolvedArg` type or keep the resolved command using
   plain strings for dispatch. Simplest: the registry resolves segments into
   strings before passing to `SlashCommand::execute()`.

4. Verify:

   ```text
   cargo nextest run -p slash-lib    → all green
   cargo clippy -p slash-lib -- -D warnings  → zero warnings
   ```

5. Run: `git branch --show-current`
   Commit: `git commit -m "feat(lib): resolve Segment vectors in command registry"`

---

### Task 6: Update `slash-core` registry to resolve segments

**Crate**: `slash-core`
**File(s)**: `crates/core/src/registry.rs`, `crates/core/src/env.rs`
**Run**: `cargo nextest run -p slash-core`

1. The `slash-core` registry has the same pattern as `slash-lib` (lines 55-63).
   Apply identical changes:

   ```rust
   let primary = cmd.primary.as_ref().map(|p| self.env.resolve_segments(p));
   // ...
   value: a.value.as_ref().map(|v| self.env.resolve_segments(v)),
   ```

2. Verify:

   ```text
   cargo nextest run -p slash-core    → all green
   cargo clippy -p slash-core -- -D warnings  → zero warnings
   ```

3. Run: `git branch --show-current`
   Commit: `git commit -m "feat(core): resolve Segment vectors in command registry"`

---

### Task 7: Update `slash-testing` proptest strategies

**Crate**: `slash-testing`
**File(s)**: `crates/testing/src/*.rs`
**Run**: `cargo nextest run -p slash-testing`

1. Update Arbitrary/proptest strategies for `Token`, `Arg`, and `Command` to
   include the new variants (`VarRef`, `Interpolated`, `Vec<Segment>`).

2. Add a strategy for `Segment`:

   ```rust
   fn arb_segment() -> impl Strategy<Value = Segment> {
       prop_oneof![
           "[a-z]{1,8}".prop_map(Segment::Literal),
           "[A-Z_][A-Z0-9_]{0,7}".prop_map(Segment::VarRef),
       ]
   }
   ```

3. Verify:

   ```text
   cargo nextest run -p slash-testing    → all green
   cargo clippy -p slash-testing -- -D warnings  → zero warnings
   ```

4. Run: `git branch --show-current`
   Commit: `git commit -m "feat(testing): update proptest strategies for variable segments"`

---

### Task 8: Update CLAUDE.md design constraints

**Crate**: (project root)
**File(s)**: `CLAUDE.md`
**Run**: n/a

1. Update the "Key design constraints" section. Change:

   > Tokenization is ASCII whitespace only — no quoting, no escaping, no
   > variable expansion.

   To:

   > Tokenization is ASCII whitespace only — no quoting, no escaping.
   > Variable references (`$KEY`, `${KEY}`) are recognized structurally at lex
   > time but not resolved until execution.

2. Run: `git branch --show-current`
   Commit: `git commit -m "docs: update design constraints for variable expansion"`

---

## Task dependency graph

```text
T1 + T2 (co-dependent, one commit)
  └── T3 (lexer uses Segment)
        ��── T4 (AST uses Segment)
              ├── T5 (slash-lib registry)
              ├── T6 (slash-core registry)
              └── T7 (slash-testing)
T8 (independent, can land anytime)
```

## Verification gate

After all tasks:

```text
cargo nextest run --workspace    → all green
cargo clippy --workspace --all-targets -- -D warnings  → zero warnings
cargo fmt --all -- --check       → clean
```
