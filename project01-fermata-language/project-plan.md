---
project: project01-fermata-language
status: historical-unaccepted
depends-on: []
blocks: ['project02-interactive-framework']
related: ["Fermata source at e369143", "0.1.0 at bb02e61"]
---

# Fermata language

[Ledger](ledger.md) · [Migration and provenance](../artifacts/migration.md) · [Commit index](../artifacts/changes.md)

## Historical objective and boundary

Write a score in concise Fermata Lisp and compile it to MusicXML usable by notation software. A typed score also supports XML import and structural S-expressions. The [inception document](artifacts/inception.md) establishes that musical goal. Its tentative sequence put the REPL second, followed by macros, Rust code generation and import. The [language bootstrap](artifacts/language-bootstrap.md) and shipped changes instead establish the numbering below. The schema workflow has its own local phases.

The IR was the first library building block. XML emission made it possible to take a constructed score to notation software. The Phase 5 CLI let a musician start with Fermata source. The runtime moved to [Project02](../project02-interactive-framework/project-plan.md), consuming that compiler without a release dependency. The bootstrap mentions music theory macros. The later interactive roadmap excludes language extensions. Neither macros nor Rust code generation are established as delivered here.

## Roadmap at e369143

| Phase | Capability and destination | Input | Historical evidence |
|---|---|---|---|
| [1 · Music IR](arc01-music-ir/arc-plan.md) | Map the schema into a typed Rust score in `src/ir/` for both XML directions and the compiler. | MusicXML schema | Analysis to types · 23cd052 |
| [2 · MusicXML emitter](arc02-musicxml-emitter/arc-plan.md) | Produce ordered partwise MusicXML from typed scores in `src/musicxml/`, including divisions and notation. | IR | M1–5 changes · 1462693 through a77028f |
| [3 · MusicXML parser](arc03-musicxml-parser/arc-plan.md) | Read partwise XML back into IR, retaining diagnostics and the documented round-trip expectations. | IR and emitter | M1–5 changes · 0cdbc93 through 6cfda8e, checklist unsigned |
| [4 · IR S-expression reader and printer](arc04-sexpr-read-print/arc-plan.md) | Read and print the structural representation in `src/sexpr/` and connect it to typed IR. | IR | M1–4 changes, M5 printing later in 4ce30b5, full inverse unknown |
| [5 · Fermata language and compiler](arc05-language-compiler/arc-plan.md) | Compile musician-facing forms to IR and expose the result via CLI and library. | Reader, IR and XML pipeline | M1–5 through dcd1a60, then CLI redesign, import and API |

The [interactive bootstrap](../project02-interactive-framework/artifacts/interactive-bootstrap.md) declares all five phases complete, even though the older quick start describes Phase 4 as both checked and next. The phase labels describe historical intent. The record does not establish a lossless round trip across every layer, external notation compatibility or every original acceptance check.

## Authority

Part I covers historical reconstruction only. The Operator retains scope, execution and acceptance decisions. Codex assembled these records. The default Two-Contributor Workflow separates CDC planning and independent review from CC implementation. No current CC assignment or acceptance is implied. A future default slice review uses `cdc-verification.md`. No historical independent gate, composition sign-off or Operator acceptance was recovered.

## Version History

2026-12-28 · v1.0 · Part I reconstruction from inception, both bootstraps, milestone records and Git at `e369143`. No historical gate was adjudicated.
