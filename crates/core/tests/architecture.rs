//! Tests that `slash-core` preserves its parser-and-executor dependency boundary.

fn declares_dependency(manifest: &str, dependency: &str) -> bool {
    manifest.lines().map(str::trim).any(|line| {
        line.split_once('=')
            .is_some_and(|(name, _)| name.trim() == dependency)
    })
}

#[test]
fn core_stays_parser_executor_only() {
    let core_manifest = include_str!("../Cargo.toml");
    let core_modules = include_str!("../src/lib.rs");

    for dependency in ["crux", "crux-runtime", "tokio"] {
        assert!(
            !declares_dependency(core_manifest, dependency),
            "slash-core must not depend on {dependency}"
        );
    }

    assert!(!core_modules.contains("pub mod crux_agent;"));
    assert!(!core_modules.contains("pub mod plan;"));
}
