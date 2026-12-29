# Diagnosis

Status: closed; current assignment `cc-prompt.md`, initial pass. Baseline: implementation `project03-hardening` at `a428412`, 2026.12.28. [Project authority and preflight](../../project-plan.md) and [arc contract](../arc-plan.md) govern. Diagnosis only: no source edits, staging or commits.

## Scope and outputs

Audit tracked source and relevant untracked first-party inputs, including hidden build/CI/package configuration. Account for generated/vendor/schema/fixture boundaries separately; do not treat planning archives, build output or dependencies as first-party implementation. Discover languages from actual contents. Expected principal language is Rust; additional actual languages/tool dialects receive their own report if warranted. Historical plans supply intent, not accepted truth.

| Population | Owner | Primary bounds / return |
|---|---|---|
| A | Luna CC context A | `crates/fermata/src/lang/**`, `ir/**`, `lib.rs`, inline tests; `/private/tmp/fermata-audit-A.md` |
| B | Luna CC context B | `crates/fermata/src/musicxml/**`, `sexpr/**`, inline tests; `/private/tmp/fermata-audit-B.md` |
| Runtime and packaging | Primary oversight context | `main.rs`, `show.rs`, `repl/**`, manifests, Make/scripts, CI, docs/examples/fixtures and executable checks; report return coordinated directly |
| Independent reconciliation | CDC | Review A/B witnesses, caller traces and inspected bounds; preserve disagreements; independently reproduce confirmed findings where feasible |
| Higher-scale gate | Primary oversight | Check CDC assembly and actual full population composition |

CC may inspect adjacent consumers and relevant design docs for meaning, while root findings stay with their owning population and duplicate IDs are reconciled. Only oversight runs workspace checks/builds to avoid target/cache ownership conflict. CC returns executable witness instructions and may use nonmutating source queries; any runtime probe must be agreed with oversight and isolated under `/private/tmp`.

Durable artifact home: `artifacts/workbench/`. Required dated files: `2026.12.28-audit-index.md`, `2026.12.28-audit-results-rust.md`, `2026.12.28-audit-modernization-synthesis.md`; add actual-language reports only when discovery requires them. These serve full-population coverage reconciliation, reviewer access to findings and the next-arc repair decisions. CC temporary return sections are imported by CDC with attribution; no competing canonical Rust reports. Preserve distinct observations without per-command artifact proliferation.

## Method, checks and exit

Follow `cc-prompt.md`: input-to-effect traces, alternate entrypoints, invalid/empty/boundary cases, numeric precision/overflow, diagnostics, multiplicity/order, round-trip promises, conversion loss and pre-parser guards. Review complexity, scattered rules, public APIs and test oracles; patterns/search hits alone are not defects. Keep separate source/concept/concern coverage and name unknowns with next action/owner. Findings carry stable IDs, consequence, competing explanation and falsifying check.

Oversight records exact native check commands, exits, selected tests and feature limits. Start with `make help`; inspect effects before build/test/lint/coverage/package checks. Source remains unchanged. Passing existing tests cannot establish total fidelity or untested error cases. Completion requires every [slice ledger](ledger.md) row dispositioned, CDC independent review and oversight composition review; evidence-only source inspection must retain its limits. No minimum finding count.

## Author readiness

CDC inspected actual workspace/package manifests, `lib.rs` public parse/compile/check path, module contracts, historical Project01/02 plans/ledgers and Arc04/05 rationale. Current API is a single crate, not the old multi-crate proposal. Author loaded audit 2.0.0 scope/findings/scales/concept/local/runtime/handoff guides, Rust 2.0.0 AP-01–20 plus selected core error/resource idioms, testing proof guides and design names/identity/units/shared-rules/boundaries. Exact witness conclusions remain evidence-dependent. Binding scope and mutation ownership are resolved; concrete report method and independent falsification route are in the prompt. No code repair recipe is appropriate to this evidence-only assignment.

## Assignment history

| Issued | Prompt | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| 2026.12.28 | `cc-prompt.md` | none | Initial bounded diagnosis, populations A and B selected by oversight at dispatch | accepted |

## Version history

2026.12.28 · v1.0 · Diagnosis opened. Requested model settings, writer ownership, artifact purpose and independent gates recorded before dispatch.

2026.12.28 · v1.1 · Independent oversight accepted bounded diagnosis; 42 roots and exact limits bubble to Arc02. See closing-report.md and cdc-retrospective.md.

Artifact retention at close: original CC returns and exact probe sources are preserved under artifacts because they support independent review/reproduction after temporary inputs expire; canonical reports stay compact.
