# Slice01 · Policy and release

**Closed and independently accepted at fe073a5.** Source baseline `b696b59` on `project04-explicit-key-policy`. Deliver one usable additive policy across public compilation, CLI compilation and editable import, with local 0.3.1 readiness under the [project contract](../project-plan.md). [Ledger](ledger.md) is acceptance authority; [CC prompt](cc-prompt.md) supplies the executable recipe and discriminating tests.

CC mutations are restricted to `crates/fermata/src/lib.rs`, `src/lang/{mod,compiler,score,part}.rs`, `src/main.rs`, `src/import.rs` relative to that crate, affected existing/new tests under `crates/fermata/tests/`, and shipped `README.md`/existing user docs. Oversight owns `AGENTS.md`, `Cargo.toml`, crate manifest and `Cargo.lock`, final release notes/packaging and external smoke. CC must request any additional path before mutation. CDC owns planning exclusively. Serialize implementation writes and oversight writes/gates; independent checks run against pinned archive copies with distinct targets.

Binding design: non-exhaustive `KeyPolicy::{DefaultToCMajor, ExplicitOnly}`, default first variant, root `compile_with_key_policy(&Score, CompileOptions, KeyPolicy)` and language `compile_with_key_policy(&str, KeyPolicy)`. Existing public entrypoints, `CompileOptions { target }` literals and default outputs remain. Policy reaches both IR output targets through score/part fallback. An omitted key means no assertion, not a cancellation. CLI compile and editable import expose `--key-policy explicit-only|default-to-c-major`; omission means compatibility default. Explicitly supplying either flag value with structural import is rejected clearly before output; structural import itself never compiles. Preserve exact existing import comparison and span-aware diagnostic path. No new dependency or renderer/MSRV bump.

Artifacts: CDC retains useful CC intake/readback, per-row command evidence and proposed closing report in existing canonical close records when returned. CC cannot write planning; temporary return files/logs live under `/private/tmp/fermata-p04.M5JWC05B/cc/`. CDC temporary review logs under `/private/tmp/fermata-p04.M5JWC05B/cdc/`; distilled independent command results belong in `cdc-verification.md`. Oversight requested audience release notes, housed in `artifacts/release-notes.md` for the release handoff; this supplies the concrete need for that supporting file. No routine source/archive copies on planning.

## Assignment history

| Date | Assignment | Predecessor / purpose | State |
|---|---|---|---|
| 2026.12.30 | `cc-prompt.md` | Initial end-to-end implementation, return through oversight to CDC | accepted |

Current accepted assignment: `cc-prompt.md`. Five refinement-pass limit; preserve all issued prompts and failed observations. Structural/API/scope uncertainty pauses affected work for oversight/Operator. Routine in-scope implementation proceeds without additional permission.

## Author readiness

CDC inspected actual b696b59 `lib::compile`, `compiler::compile`/`with_source`, `score::compile_fermata_score`, `part::compile_fermata_part`/`ensure_first_measure_has_attributes`, `main::{cmd_compile,cmd_import}`, `import::editable`, and current CLI fixture tests. Recipe preserves span validation and existing IR fidelity checks, changes the fallback owner once, and distinguishes explicit flag presence from default value. Rust AP-02/AP-09/AP-10, API-08 and TD-07 support borrowed inputs, fallible errors and named extensible policy; software-design boundaries guidance keeps structural import outside compilation. Exact IR key lists, explicit controls, later-change/part separation, legacy equality, diagnostics and real process tests make the recipe falsifiable. Required reads are bounded and source paths are local; source/guide ranges omitted by tool truncation were recovered. CC must provide its own intake/readback before edits. No unresolved public behavior or API decision remains.

## Closing outcome

2026.12.30 · All nine slice rows independently accepted at fe073a5. See closing-report.md, cdc-verification.md and cdc-retrospective.md. No implementation review refinement was needed. Pre-edit intake gap remains recorded with corrective post-hoc read-only review. Parent composition P004 independently accepted by primary oversight; P005 alone remains pending.
