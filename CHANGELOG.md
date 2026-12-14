# Changelog — initial history..HEAD

This repository has no prior release tag, so the initial changelog covers the full
Git history through `HEAD`.

## 0.3.1 — 2026-12-14

## Fixes

- `obfsck` dependency switched from git to crates.io (`obfsck` 0.2.0, now
  published there); fresh resolution (e.g. `cargo install --path`) no longer
  breaks when the git repo's version moves on from the locked rev

## 0.3.0 — 2026-12-14

Milestone A ("Harden") of the harden-then-host design: Slash programs fail
loudly and locatably instead of silently. Breaking changes to `ParseError`,
`lex()`, `ExecutionError`, `CommandOutput`, `MethodDef`, and
`CommandRegistry::register` — see the PR #62 description for the full list.

## Features

- parser byte spans on all tokens, commands, and errors (`669de97`, `e1993b7`, `e9cb5da`)
- `ParseLimits`/`parse_with_limits` resource bounds; empty programs, empty
  command names, and trailing operators rejected at parse time (`2fa0bf3`, `7d584c1`, `bc33554`)
- structured `ExecutionError` variants with `Display`; `/exec` propagates real exit codes (`1baf7e0`)
- method validation (`takes_value`, `Cardinality`) and fallible `register()` (`1baf7e0`)
- pipefail pipeline semantics, optional-terminal context return, `MetadataPolicy` port (`b63b55f`)
- CLI `--diagnostics=json` single-line JSON parse/execution diagnostics (`987b968`)
- CLI `--help`/`-h` and complete usage text (`ee98ff7`)
- `/exec` behind opt-in `exec` cargo feature (default off; CLI enables it) (`5b90cf4`)

## Fixes

- `/echo.text()` marked repeated so documented multi-`.text()` usage works (`62d6784`)
- source-coordinate spans for classify and limit errors; braced redirect varrefs (`4038d5b`)
- CI: install `protoc` for taskit, pin taskit rev, `taskit check ci`; cargo-rail-ci updated to v0.32 plan contract (`ffd7403`, `e3a1504`)

## Other

- rename `slash-cmd` crate to `slash` (`b24bf92`)
- dependency bumps: openssl, rustls, rustls-webpki, quinn-proto, serde_with (`789fa07`)
- apply cargo-rail unify, commit `.config/rail.toml`, restore unify gate (`34ad9af`)
- harden-then-host design doc and 2026-12-14 builtin-policy amendment (`e98e299`, `dc1b288`)
- CLI usage docs completed; identity-pipeline examples replaced (`630e93c`, `328f8d9`)

## 0.2.0 — 2026-11-08

## Features

- add `--version` flag to the slash CLI (`5177661`)

## Fixes

- specify obfsck version for crates.io publishing (`f428475`)

## Refactoring

- restore direct parser-to-executor architecture already on `main` (published 0.1.0 predates it)

## Other

- docs: complete rustdoc examples, error docs, and TODO sweep (`d76db59`)
- docs: finalize handoff and normalize reference tables (`4d940b2`)
- docs: add crate guides and refresh handoff (`ea44849`)
- chore: checkpoint workspace and Rust documentation (`cf28e8a`)
- chore: initialize OPAVS phase workflow (`55bd1a5`)

## 0.1.0 — 2026-09-21

## Features

### General

- close SCL-014/015/016/018/019 — slashcrux context, obfsck feature gate, docs (`09db0b7`)
- add method validation to SlashCommand trait (SCL-014) (`6fdbce4`)
- add /obfsck builtin and --redact auto-redaction mode (`dd8efc5`)
- lazy env loading, .env + .slenv, dotenvx integration, secret detection (`0c2da58`)
- redesign executor as AI agent tool orchestration (`2487c33`)
- add CommandRegistry with builtin dispatch (`8e15db4`)
- implement ProcessRunner — spawn OS processes for slash commands (`c7e0848`)
- executor, Token enum, ParseError context, test quality (`430d626`)
- optional(?), verbosity(+/-), builder args, Execute trait (`4bf7b4e`)
- urgency as suffix on command token, not standalone prefix (`dc6c742`)
- structured parser errors (`de61177`)
- parse operators, pipelines, and redirection (`7fedd8b`)
- normalize command names and test suffix (`921bebe`)
- parse urgency tokens (`7bc5605`)
- infer priority from command shape (`4b35715`)
- define AST types (`d5ebef4`)
- add whitespace lexer (`003eb21`)

### builtins

- per-command typed method enums with TryFrom<&Arg> (SCL-014) (`b55d437`)

### core

- add Crux-traced slash_plan agent and slash_run orchestrator (`332a9d2`)
- wire slash-core into workspace (SCL-017) (`64becb4`)

### lang

- structural variable expansion in lexer and AST (`e2bea8c`)

## Fixes

### General

- clippy — use is_none_or instead of map_or (`b62ebe9`)
- update proptest_parser to use ExecutionContext API (set/unset/get/len) (`da18965`)
- update slashcrux to 0.1.2 (adds to_json()), fix slash-lib compile errors (`2aeb3b3`)
- harden parser validation and add proptest suite (`f40c37a`)

### ci

- specify package name when installing taskit from git (`94e4a62`)
- install taskit from GitHub (v0.7) instead of stale crates.io v0.1 (`37106d2`)
- install cargo-llvm-cov, cargo-deny, cargo-machete via taiki-e/install-action (`709de4e`)

### deps

- replace local crux path deps with git refs (v0.3.1) (`501815a`)
- remove unused deps from slash-core/slash-lib; add protocol lock (`0df721d`)

### hooks

- use current taskit check commands (`5b3d13f`)
- skip llvm-cov in pre-push when Homebrew Rust lacks llvm-profdata (`1cfb2e5`)

## Refactoring

### General

- restore direct parser-to-executor architecture (`21457e0`)
- extract ArgResolver and OutputSink ports (SOLID DIP/SRP) (`a3e4ab1`)
- remove dead code and reduce pub surface (`3b3e9ef`)
- rustqual improvement loop — 44.1% → 96.5% (`8ba972b`)
- restructure as Cargo workspace (`aad1048`)

### env

- rename ALNUM_FRACTION to ALNUM_MIN_RATIO — fixes #40 (`73c2bc3`)

### executor

- rename CommandOutput::stdout to with_stdout — fixes #37 (`1b8cbdb`)

### lib

- selective re-exports from slash-core — fixes #38 (`367209a`)

### parser

- extract push_pipeline helper — fixes #39 (`e09978e`)

## Other

### docs

- finalize handoff and normalize reference tables (`4d940b2`)
- add crate guides and refresh handoff (`ea44849`)
- synchronize guides with current behavior (`68e6829`)
- clarify nightly fuzzing commands (`228a97f`)
- align optional context wording (`7fdb3e6`)
- document fuzzing workflow (`0595d31`)
- update handoff (`85df774`)
- update cargo-rail workflow badge [skip ci] (`2f312cb`)
- update handoff (`9a1d91c`)
- prune resolved handoff items — SCL-014/015/016/018/019 all closed (`8016feb`)
- fix handoff commit object tags (`cd08f3c`)
- update handoff (`6143e30`)
- add AGENTS.md for Codex CLI agent support (`4e92d2c`)
- initialize memory bank for slash workspace (`f3850f8`)
- add status: done frontmatter to all plans (`d5c4ab2`)
- update README for variable expansion (`8d72afe`)
- update handoff — EOD 2026-05-31 (`6b8fb45`)
- update handoff — EOD 2026-05-31 (`bbdaa5a`)
- update handoff — EOD 2026-04-24 (`94d3162`)
- migrate handoff to HANDOFF.<name>.<base>.yaml (`46f0104`)
- update handoff — identified plan_error_recovery test failure (`3ac443e`)
- update handoff — slashcrux architecture, SCL-017/018/019 opened (`45fe9c9`)
- update handoff (`d8a2227`)
- add README, LICENSE-APACHE, and crate readme metadata (SCL-011) (`0067906`)
- update handoff (`de487e4`)
- update handoff (`a44e057`)
- update handoff (`75fbaa8`)
- update handoff (`201a476`)
- add trace:: language tutorial (`a37a1c0`)
- add spec and design plan (`4275b8e`)

### docs(examples)

- add five runnable examples — pipeline, custom command, env resolution, output sink, execution plan (`667a4f7`)

### docs(memory-bank)

- update for sessions 15-16 — Crux integration, CI/xtask/docs infra (`e198dee`)

### test

- harden command discovery and inspection coverage (`f411c56`)
- verify parser and executor (`c0350d6`)

### test(core)

- add replay-oriented integration tests (Task 4) (`60bdeab`)

### test(lang)

- close testing gaps for variable expansion (`ebf500d`)

### chore

- initialize OPAVS phase workflow (`55bd1a5`)
- cargo rail unify — hoist serde, serde_json to workspace deps; rust-version 1.88.0 (`04b2491`)
- update taskit-protocol.lock for ArgResolver + OutputSink surfaces (`afa67a8`)
- add CI workflow, xtask, docs, and config; fix ChainParts exhaustive init (`ffd15ea`)
- annotate TODOs with GitHub issue numbers (#37-#40) (`25e421f`)
- set rust-version 1.85 workspace-wide; update handoff (`ae05217`)
- scaffold executor (`a96e9dd`)
- scaffold parser module (`8715cf4`)
- ignore .worktrees (`a8c54e8`)

### ci

- add fuzz job with 30s smoke-runs for fuzz_lex and fuzz_segment (`832a71d`)
- use explicit cargo-rail push ranges (`31b0df3`)
- fix planner gate — use scope_json key, guard grep with || echo (`4400ae9`)
- replace cargo-rail-action with direct plan output parsing (`d9be1e3`)
- fix YAML parse error — replace heredoc with printf to avoid bare < chars (`2820004`)
- fix badge updater — use tempfile for awk block to handle multiline (`a20603c`)
- replace python badge updater with awk+bash (`d1a4af3`)
- add cargo-rail targeted CI workflow (`fac5d8e`)

## Non-Conventional Commits

- handoff: log fuzz CI job (2026-07-08) (`1994b31`; reason: missing a canonical type and separator)
- Merge pull request #42 from 89jobrien/ci/cargo-rail-push-ranges (`265543c`; reason: missing a canonical type and separator)
- quality: raise rustqual score from 94.9% to 100.0% (`2624b71`; reason: missing a canonical type and separator)
- merge: issue #38 — selective re-exports in slash-lib (`66b627e`; reason: missing a canonical type and separator)
- merge: issue #40 — rename ALNUM_FRACTION to ALNUM_MIN_RATIO (`6403ef8`; reason: missing a canonical type and separator)
- merge: issue #39 — extract push_pipeline helper (`88d5409`; reason: missing a canonical type and separator)
- merge: issue #37 — rename CommandOutput::stdout to with_stdout (`051a714`; reason: missing a canonical type and separator)
- Merge pull request #1 from 89jobrien/claude/custom-coding-language-d7mqy (`4771935`; reason: missing a canonical type and separator)
