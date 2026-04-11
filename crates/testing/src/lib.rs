use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};

// ---------------------------------------------------------------------------
// Harness profiles
// ---------------------------------------------------------------------------

/// Named test profiles. Select via `PROPTEST_PROFILE` env var.
///
/// ```
/// PROPTEST_PROFILE=thorough cargo nextest run
/// PROPTEST_PROFILE=ci       cargo nextest run
/// PROPTEST_PROFILE=quick    cargo nextest run
/// ```
#[derive(Debug, Clone, Copy)]
pub enum Profile {
    /// 32 cases — fast feedback during active development.
    Quick,
    /// 256 cases — default for local runs.
    Default,
    /// 2048 cases — deeper coverage before merging.
    Thorough,
    /// 512 cases, no failure persistence — reproducible CI runs.
    Ci,
}

impl Profile {
    pub fn from_env() -> Self {
        match std::env::var("PROPTEST_PROFILE")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "quick" => Self::Quick,
            "thorough" => Self::Thorough,
            "ci" => Self::Ci,
            _ => Self::Default,
        }
    }

    pub fn cases(self) -> u32 {
        match self {
            Self::Quick => 32,
            Self::Default => 256,
            Self::Thorough => 2048,
            Self::Ci => 512,
        }
    }

    pub fn max_shrink_iters(self) -> u32 {
        match self {
            Self::Quick => 128,
            Self::Default => 512,
            Self::Thorough => 2048,
            Self::Ci => 512,
        }
    }
}

/// Build a `ProptestConfig` for the current `PROPTEST_PROFILE`.
///
/// `PROPTEST_CASES` still overrides the case count (proptest's own env var).
pub fn config() -> ProptestConfig {
    let profile = Profile::from_env();

    let cases = std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| profile.cases());

    let persistence: Option<Box<dyn proptest::test_runner::FailurePersistence>> =
        match profile {
            Profile::Ci => None,
            _ => Some(Box::new(FileFailurePersistence::WithSource(
                "proptest-regressions",
            ))),
        };

    ProptestConfig {
        cases,
        max_shrink_iters: profile.max_shrink_iters(),
        failure_persistence: persistence,
        ..ProptestConfig::default()
    }
}

// ---------------------------------------------------------------------------
// Reusable strategies
// ---------------------------------------------------------------------------

/// ASCII lowercase alpha-only identifier — no digits, no special chars.
pub fn ident() -> impl Strategy<Value = String> {
    "[a-z]{1,16}".prop_map(|s| s)
}

/// A well-formed slash-command token: `/name[chain][?][+/-][!]`
///
/// Suffix order matches the parser's strip order (outer → inner):
///   urgency `!` outermost, then verbosity `+/-`, then optional `?`.
pub fn valid_command_token() -> impl Strategy<Value = String> {
    (
        ident(),
        proptest::option::of("[a-z]{1,8}"),
        proptest::option::of("[a-z]{0,8}"),
        0usize..=1usize,
        0i8..=3i8,
        0usize..=3usize,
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
