//! Shared property-test configuration for the Slash workspace.
//!
//! [`config`] selects deterministic case and shrink limits from
//! `PROPTEST_PROFILE`, while preserving proptest's `PROPTEST_CASES` override.
//! Local runs persist minimized failures beside the test source; the `ci` profile
//! disables persistence to avoid writing regression artifacts in hosted runs.

use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};

// ---------------------------------------------------------------------------
// Profile case counts
// ---------------------------------------------------------------------------

const QUICK_CASES: u32 = 32;
const DEFAULT_CASES: u32 = 256;
const THOROUGH_CASES: u32 = 2048;
const CI_CASES: u32 = 512;
const QUICK_SHRINK: u32 = 128;
const DEFAULT_SHRINK: u32 = 512;
const THOROUGH_SHRINK: u32 = 2048;
const CI_SHRINK: u32 = 512;
// ---------------------------------------------------------------------------
// Harness profiles
// ---------------------------------------------------------------------------

/// Named test profiles. Select via `PROPTEST_PROFILE` env var.
///
/// ```text
/// PROPTEST_PROFILE=thorough cargo nextest run
/// PROPTEST_PROFILE=ci       cargo nextest run
/// PROPTEST_PROFILE=quick    cargo nextest run
/// ```
#[derive(Debug, Clone, Copy)]
pub(crate) enum Profile {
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
    pub(crate) fn from_env() -> Self {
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

    // qual:allow(dry) reason: "enum-to-constant mapping is clearest as match"
    pub(crate) fn cases(self) -> u32 {
        match self {
            Self::Quick => QUICK_CASES,
            Self::Default => DEFAULT_CASES,
            Self::Thorough => THOROUGH_CASES,
            Self::Ci => CI_CASES,
        }
    }

    // qual:allow(dry) reason: "enum-to-constant mapping is clearest as match"
    pub(crate) fn max_shrink_iters(self) -> u32 {
        match self {
            Self::Quick => QUICK_SHRINK,
            Self::Default => DEFAULT_SHRINK,
            Self::Thorough => THOROUGH_SHRINK,
            Self::Ci => CI_SHRINK,
        }
    }
}

/// Build a `ProptestConfig` for the current `PROPTEST_PROFILE`.
///
/// `PROPTEST_CASES` still overrides the case count (proptest's own env var).
///
/// # Examples
///
/// ```
/// use proptest::test_runner::Config;
///
/// let config: Config = slash_testing::config();
/// assert!(config.cases > 0);
/// ```
pub fn config() -> ProptestConfig {
    let profile = Profile::from_env();

    let cases = std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| profile.cases());

    let persistence: Option<Box<dyn proptest::test_runner::FailurePersistence>> = match profile {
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
