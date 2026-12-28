# Fermata language — historical ledger

[Plan and change evidence](project-plan.md) · [Source key](../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| P001 | Map the schema into a typed Rust score in `src/ir/` for both XML directions and the compiler. | [Inspect phase evidence](arc01-music-ir/ledger.md) | serious | V0006 § Implementation Phases · 1 | open | | Historical claim in V0027 §2 |
| P002 | Produce ordered partwise MusicXML from typed scores in `src/musicxml/`, including divisions and notation. | [Inspect phase evidence](arc02-musicxml-emitter/ledger.md) | serious | V0006 § Implementation Phases · 2 | open | | Historical claim in V0027 §2 |
| P003 | Read partwise XML back into IR, retaining diagnostics and the documented round-trip expectations. | [Inspect phase evidence](arc03-musicxml-parser/ledger.md) | serious | V0006 § Implementation Phases · 3 | open | | Historical claim in V0027 §2 |
| P004 | Read and print the structural representation in `src/sexpr/` and connect it to typed IR. | [Inspect phase evidence](arc04-sexpr-read-print/ledger.md) | serious | V0006 § Implementation Phases · 4 | open | | Historical claim in V0027 §2 |
| P005 | Compile musician-facing forms to IR and expose the result via CLI and library. | [Inspect phase evidence](arc05-language-compiler/ledger.md) | serious | V0006 § Implementation Phases · 5 | open | | Historical claim in V0027 §2 |
| P006 | Compile human-readable Fermata Lisp into MusicXML | Trace the score example through the compiler and emitter | serious | D0001 L23 | open | |  |
