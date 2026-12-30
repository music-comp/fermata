# Slice01 closing report

2026.12.30. CC's proposed close, assembled by CDC with explicitly attributed oversight release evidence. Initial assignment `cc-prompt.md`; no implementation refinement prompt was needed. CC commit `e8a11b22f12474493897511457be59314fdc5f63`; final candidate `fe073a513738ad5d8650089828e1284a6bec4c88`. Both commits contain required trailers. Source branch is `project04-explicit-key-policy`; no merge or publication. Independent verdict is in [CDC verification](cdc-verification.md).

## Actual result and rows

An additive KeyPolicy now reaches the existing first-measure fallback through both public compiler surfaces. Existing callers/defaults and CompileOptions literals remain compatible. Real CLI compile and editable import use the chosen policy; structural import bypasses compilation and rejects explicitly supplied policy. The README teaches matching settings. A checked 0.3.1 crate is available locally.

| Row | Proposed disposition and evidence |
|---|---|
| S001 | Done. Public tests compile old/literal APIs and both targets; default and explicit-default outputs agree. New enum/functions documented. |
| S002 | Done. Typed tests cover synthesized/partial opening defaults, explicit C major/A minor/G major, later and mid-measure changes, independent parts and empty score/part. |
| S003 | Done. Exact debug/display diagnostic parity for syntax, pitch, duration, staff and tuplet failures. Source-aware validate=true path retained. |
| S004 | Done. Actual process tests exercise omission/default/explicit-only, matching round trips, files/stdin/stdout, destination writes, help and invalid values. |
| S005 | Done. Unsupported editable XML remains structurally inspectable. Both explicit policy values conflict with structural import without destination mutation. Existing exact fidelity comparison is unchanged; lossy inputs still reject. |
| S006 | Done. README and root doctest show opt-in APIs/CLI and external-setting requirement; strict documentation passes. Oversight executed all three audience release-note commands verbatim with the isolated installed binary and verified byte-identical XML, eight notes and zero keys. |
| S007 | Done. Oversight full gates and CDC independent default archive/crate suites pass. Newer-meter library lines 95.41%, native-meter lines 96.36%; render verified separately. Detailed scope below. |
| S008 | Done. Exact package checksum/VCS/source identity reconciled independently; extracted package tests pass. Oversight package/dry-run/install/render/consumer checks passed. |
| S009 | Done. [Independent verification](cdc-verification.md) accepts implementation/package; all nine rows accounted for and [slice retrospective](cdc-retrospective.md) complete. Corrective intake review found no material issue. Parent oversight composition stays separately in P004. |

## Changes and validation

CC named paths: README.md; `crates/fermata/src/{lib,main,import}.rs`; `crates/fermata/src/lang/{mod,compiler,score,part}.rs`; `crates/fermata/tests/{cli_import,key_policy}.rs`. Oversight named paths: AGENTS.md, Cargo.toml and Cargo.lock only. CDC planning paths are the Project04 open/close records, audience notes and planning AGENTS link. Source changes are confined to the authorized checkout.

CC ran the locked workspace baseline, cargo check, focused API/CLI tests, doctests and make lint on Rust 1.95.0. The first new fixture had one excess closing parenthesis, causing a focused-test failure; CC fixed the fixture and preserved the failed log before rerunning. No production bug was discovered in that attempt. CC results were attested, not independent.

Oversight checked exact final fe073a5 on Rust 1.95.0. Default has 4,101 library tests; all-features debug and release each have 4,100 library tests. Each population also passes 29 integration tests and 63 doctests, with 16 inherited ignored doctests. Strict all-features rustdoc, lint/format, dependency checks, locked Rust 1.85 default and Rust 1.87 render checks pass. No-default library line coverage is 96.36% under llvm-cov 0.6.21/Rust 1.95 and 95.41% under llvm-cov 0.9.4/Rust 1.100.1. Neither measurement claims render coverage.

Oversight package list, package verification, dry run, unpacked tests, render check, binary/32 inert controls, archived debug/release builds and isolated offline install pass. Dry-run upload was aborted as intended. CLI checks cover seven 0.3.0 parity cases, all 30 traditional major/minor fifths controls at opening and after an undeclared bar, exact round trips and failure/destination behavior. A scratch XPath initially inspected every measure instead of only the opening one; after inspecting XML oversight corrected the oracle to the exact per-measure matrix and reran debug/release/installed controls. No source repair resulted.

Temporary mdbook-fermata bf2e2bd with Verovioxide d592128 failed the no-key fixture under 0.3.0. The packaged 0.3.1 opt-in passed all three original tests and an XML/MIDI control for omitted/C major/A minor/G major, producing respectively zero key events, (0,major), (0,minor), (1,major). This is local compatibility evidence, not a sibling adoption or release. An unchanged external vendored Verovio NULL-to-bool warning was observed; no Fermata compiler warning is unresolved.

## Evidence and artifact inventory

CC return/intake/failed fixture log: `/private/tmp/fermata-p04.M5JWC05B/cc/return.md`, `api-test.log`, focused/doc/lint logs. Oversight originals: same temporary root `gate.log`, `release.log`, `newer.log`, corresponding `gate/` and `release/` logs, `consumer.log`, `install-key-series.log`, `packaged-policy.log`, and policy rechecks. CDC independent commands/results are preserved in the verification record. Temporary logs remain in the authorized scratch homes; these summaries retain significant distinct observations without copying transient builds into planning.

The only supporting planning artifact is [audience release notes](artifacts/release-notes.md), requested for the local-release handoff. Source commits, prompts, plans, ledgers and close/verification/retrospective documents are first-class records. The exact crate is retained as ignored source `target/package/fermata-0.3.1.crate` and in the named temporary package home, SHA256 `f5dcc0c290877543c29e87c7c4f5813996eceee11caf8c86b2a69b6897484bbd`, 478,834 bytes, 99 files.

## Intake deviation

CC's original “consulted” attestation did not establish complete pre-edit loading of all required guide sections or cli_output.rs. The clarified return identifies visible source ranges and discloses truncated/redirected guide reads. Oversight required corrective read-only review of the missing inputs. Later reading cannot retroactively repair that pre-edit obligation. CDC retains the deviation, checks actual code and meaningful behavior independently, and does not infer unread-source comprehension from test success. The subsequent return records bounded complete corrective guide/cli_output reads and source/test review with no material finding, no source/planning edit and honest post-hoc attestation. CDC inspected this actual return before accepting S009; no invented source churn or erased history.

## Bubble-up to the project

The slice supplies the entire one-slice project capability at fe073a5 and a usable local package. No arc exists and none is needed. No API, musical behavior, fidelity, coverage, feature or compatibility obligation was dropped. The source/CLI/package result is independently reproduced; final parent composition and Operator acceptance remain distinct. No new implementation scope emerged. The intake deviation and corrected scratch oracle are process observations for the retrospective. Publication, remote writes and merging remain held.
