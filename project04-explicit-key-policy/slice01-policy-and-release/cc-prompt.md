# CC assignment · Explicit key policy end to end

Initial implementation pass for Project04/Slice01, issued 2026.12.30. Read this file from disk and confirm the active assignment in `slice-plan.md`. Source `/Users/oubiwann/lab/music-comp/fermata`, branch `project04-explicit-key-policy`, baseline `b696b59`. Approved CC selection: OpenAI Luna 6 High; CDC OpenAI Sol 6.1 High; primary Sofie oversight. Requested settings are not proof of actual backend identity. Duncan authorized the whole local Project04 and release preparation, then a pause before publishing. No additional agents, remote writes, merges, publication or other-repository mutations. Local commits are authorized with both trailers in source AGENTS.md.

You own implementation, tests, README/user docs; oversight owns AGENTS/version manifests/lock, full gates, packaging and external smoke. CDC is the only planning writer. Do not touch other owners' paths or stage their edits. Return through oversight to CDC; your checks are attested pending CDC review. Deliver a usable candidate commit, not a sketch.

## Required reading and intake

Skill root `K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`; expand K as a path, not a command to export system variables. Installed guidance governs at its current on-disk state.

| Order | Material | Scope / reason |
|---|---|---|
| 1 | Root `AGENTS.md`, planning `AGENTS.md`, this prompt, sibling `slice-plan.md` and `ledger.md`, parent `project-plan.md` | Required-full; authority, ownership, active behavior, rows before edits |
| 2 | `K/collaboration-framework/SKILL.md`; `K/project-management/guides/README.md`; `K/engineering-methods/guides/07-implementation-prompt-authoring.md` **Required reading and CC intake**; `K/engineering-methods/guides/01-engineering-methodology.md` **Notes for Codex**, **Roles and Shared Invariants**, **Two-Contributor Workflow**, **Autonomous Mode** | First two required-full, named sections complete; role and intake contract before edits |
| 3 | `K/rust-guidelines/SKILL.md`, `guides/11-anti-patterns.md` AP-01 through AP-20, `guides/01-core-idioms.md`, `guides/02-api-design.md` API-08, `guides/05-type-design.md` TD-07, `guides/14-cli-tools/02-argument-parsing.md` | Entry/core/CLI required-full; named other sections required-section; API and CLI conventions before edits |
| 4 | `K/testing/SKILL.md`, `guides/01-testing-discipline.md`, `guides/03-validation-gates.md`; `K/work-verification/guides/05-independent-verification.md` | Required-full; behavior proof and honest evidence before checks |
| 5 | Actual baseline files/symbols in recipe, current `tests/cli_import.rs` and `tests/cli_output.rs`, relevant existing unit tests around changed paths, Makefile and `make help` | Complete affected function/test bodies and callers; source inspection before dependent edits |
| 6 | Sibling mdbook-fermata planning `project01-first-release/arc01-working-example/arc-plan.md`, **Proposed Fermata API** | Reference-only provenance; this packet contains binding behavior, no sibling mutations |

Record actual source/dirty state and reading extents, recover any omitted/truncated required text using contiguous bounded reads, then write a brief source-cited contract readback in `/private/tmp/fermata-p04.M5JWC05B/cc/return.md` before dependent edits. Include the easily missed structural-import flag-presence rule and diagnostic validation path. No structured dataset query is prescribed. Hashes or grep hits do not establish full prose reading. Missing normative material blocks affected work. A coherent intake permits implementation without another permission question.

## Binding design

Add public non-exhaustive `KeyPolicy` with `DefaultToCMajor` default and `ExplicitOnly`, deriving usual Debug/Clone/Copy/PartialEq/Eq/Default traits. Expose at crate root and make it usable for `fermata::lang::compile_with_key_policy(source, policy)`; a single definition/re-export is sufficient. Exact root signature:

```rust,ignore
pub fn compile_with_key_policy(
    score: &Score,
    options: CompileOptions,
    key_policy: KeyPolicy,
) -> CompileResult<String>
```

Language signature returns the same `CompileResult<ScorePartwise>` as current `lang::compile`. Preserve every current public signature and behavior, including `CompileOptions { target }` construction, root `compile`/`compile_to`, language `compile`/`compile_str`/score/part entrypoints and defaults. Do not add a field to CompileOptions or make it non-exhaustive. Both root targets MusicXml and Sexpr use the same selected-policy IR.

ExplicitOnly suppresses only the first-measure C-major fallback. Preserve explicit opening C major/A minor/G major, later key order/changes, divisions, time and clef defaults. A missing key makes no assertion and does not cancel a previous key. Handle synthesized opening attributes and existing partial opening attributes, empty score/part, and independent parts. No AST/source syntax change or renderer/dependency/MSRV bump.

CLI `compile` and editable `import` accept `--key-policy explicit-only|default-to-c-major`; omitted flag is existing default. CLI output-target support stays as today: do not add structural compilation or LilyPond. The library's two output targets remain mandatory. Import `--format structural` never compiles; explicitly supplied policy (either value, including the default) with structural format must fail clearly before writing the destination. Distinguish flag presence with Option at the CLI boundary, then resolve omission only in the editable path. Preserve current editable import comparison/unsupported-data checks exactly; policy affects only rebuilding under the chosen compiler settings.

## Source-grounded recipe and rationale

1. Run focused baseline tests before refactoring; inspect ownership/output directories. Use separate CC target under the allowed temporary root. In `src/lib.rs`, add documented enum/new function and make existing `compile` delegate using default policy. Existing `compile_to` stays unchanged or delegates compatibly. Keep target serialization logic shared once.
2. In `src/lang/compiler.rs`, have legacy `compile` delegate to the additive function, which preserves `with_source(source, true, ...)` and `parse_score_with_context`. Do not implement it as public `parse` then AST compile: parse currently uses validate=false, losing source-aware semantic validation. Export through `lang/mod.rs`.
3. In `lang/score.rs` and `lang/part.rs`, keep public current functions as default wrappers and thread policy through internal counterparts to `ensure_first_measure_has_attributes`. Recommended visibility for internal policy helpers is `pub(crate)` unless the implementation actually needs a broader additive surface. Keep explicit score IDs and part order logic untouched. At the fallback owner, construct an empty key list for ExplicitOnly; retain the existing first-element merge/prepend logic and all other defaults. This addresses both fallback paths without duplicating policy in emitters or stripping keys afterward. Private helper names are local discretion.
4. In `src/main.rs`, use a CLI-local ValueEnum adapter to the library enum, avoiding clap in the public library API. Add the exact flag values to compile and import. Propagate resolved policy into the source-aware compiler and `import::editable`. Guard explicitly supplied policy with structural format before writing; use existing error/ExitCode conventions. `src/import.rs::editable` must rebuild via the new language API using selected policy, then keep `verify(xml, emitted)` unchanged. Structural branch still prints parsed IR directly. No new dependency is needed.
5. Extend public API/integration tests and existing real-process CLI helpers; add docs showing old default and matching explicit-only compile/import calls. Explain that imported source alone does not encode external policy. Maintain existing teaching examples and fidelity failures. Test incrementally, review AP-01 through AP-20, then commit named owned paths and return per-row evidence.

Applied guides: AP-02 (AVOID owned-reference input restrictions) supports &str/&Score; AP-09 (AVOID production unwrap) retains fallible CompileResult and CLI errors; AP-10 (AVOID bool policy) and API-08 (SHOULD named parameters) support KeyPolicy; TD-07 (SHOULD extensibility) applies to the new enum only, preserving existing struct literals. Software-design **Boundaries and knowledge** supports one fallback-policy owner and separate structural-import behavior. The rejected output-stripping approach would erase explicit keys and cannot preserve per-part/later state. CC may improve private mechanics within this contract and explain why; consequential observable changes need CDC/oversight resolution first.

## Test oracles and required checks

Use `test_<fn>_<scenario>_<expectation>` naming and typed IR/XML/structural decoding where structure matters. Tests should reject the old behavior and likely incomplete policy threading.

| Rows | Setup and action | Expected observation / bug rejected |
|---|---|---|
| S001 | Existing CompileOptions literal, old functions, default enum and explicit DefaultToCMajor; both root targets | Old and explicit-default outputs identical; old APIs still compile; non-exhaustive policy documented |
| S002 | No-attribute opening and `(time 3 4) (clef :bass)` opening without key; compile lang and both root targets | Opening keys empty only under ExplicitOnly; divisions=960, requested/default time and clef retained. Rejects partial-only or MusicXML-only fix |
| S002 | Explicit `(key c :major)`, `(key a :minor)`, `(key g :major)` controls; later changes followed by keyless measure; two differently keyed/undeclared parts, empty score/part | Exact fifths/modes 0 major, 0 minor, 1 major retained; later changes stay ordered and no cancellation/new inferred key; parts independent; empty structures succeed |
| S003 | Invalid syntax/pitch/duration and semantically invalid rhythmic or staff input through old lang compile and each policy | Same error text and source spans, not merely both Err; new route must retain validation=true |
| S004 | Real binary compile default/explicit-default/explicit-only, then editable import/recompile with same policy | Legacy outputs identical; no `<key>` for undeclared explicit-only XML; exact round trip under chosen policy; default import of keyless fixture still rejects when it previously did; file/stdin/stdout/destination work |
| S004 | Help and unknown key-policy value | Both values/help visible; invalid value fails clearly with empty output |
| S005 | Structural import with no policy, including XML unsupported by editable importer; both explicit policy values plus structural; pre-existing destination | Structural succeeds directly without compiler grammar validation; policy+structural fails clearly, no stdout/destination change |
| S005 | Existing editable-loss cases and explicit-only path: altered duration, unsupported note decoration or harmony | All reject with unchanged exact fidelity checking; policy is not permission for data loss |
| S006–S009 | Focused tests, source checks, then pinned candidate/archive/package review | Honest per-row evidence; no implied publication or independent acceptance |

From source root inspect `make help` and actual Makefile first. CC runs focused API/CLI tests, `make lint`, tests for changed paths and doctests; use `CARGO_TARGET_DIR=/private/tmp/fermata-p04.M5JWC05B/cc/target` and record exact toolchain. Coordinate full workspace tests with oversight to avoid overlapping mutable inputs. Oversight runs full make test/lint/coverage, strict docs, MSRV1.85 locked default/MSRV1.87 locked render and package checks, and external plugin smoke. CDC independently reruns actual archive/crate API/CLI checks in its own targets. Required library line coverage remains >=95%; coverage without default features proves no render claim. A missing/failing gate remains open and is returned, never waived. Do not write new generic verification machinery where existing tests and commands suffice.

Return `/private/tmp/fermata-p04.M5JWC05B/cc/return.md` with exact commit/dirty state, named paths, intake/readback, per-row proposed status, actual commands/exits/counts (including failures), coverage scope if run, AP checks with applicable IDs, deviations and unresolved findings. Include a proposed slice closing report there; CDC transcribes it with attribution after inspecting evidence. Preserve original evidence rather than overwriting failed observations. No planning mutations. Stop affected work for source mismatch, public-semantics ambiguity, scope/API/gate changes or five failed refinements; routine repairs within contract continue autonomously.
