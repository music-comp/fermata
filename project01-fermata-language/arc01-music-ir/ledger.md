# Music IR — historical ledger

[Plan and change evidence](arc-plan.md) · [Source key](../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result. Child entries index scope only. Composition and any review of findings remain unverified.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A001 | Categorise schema elements and warnings | [Inspect milestone checks](slice01-schema-triage/ledger.md) | correctness-grade | V0001 | open | | See slice for attested scope |
| A002 | Map ten element groups to S-expressions | [Inspect milestone checks](slice02-chunk-mapping/ledger.md) | correctness-grade | V0002 | open | | See slice for attested scope |
| A003 | Review mappings for correctness and Rust viability | [Inspect milestone checks](slice03-chunk-review/ledger.md) | correctness-grade | V0003 | open | | See slice for attested scope |
| A004 | Reconcile naming, references and coverage across chunks | [Inspect milestone checks](slice04-ir-assembly/ledger.md) | correctness-grade | V0004 | open | | See slice for attested scope |
| A005 | Implement typed score, part, measure and notation modules | [Inspect milestone checks](slice05-ir-types/ledger.md) | correctness-grade | V0005 | open | | See slice for attested scope |
| A006 | All Rust types implemented in `src/ir/` | Compare the phase output and examples with the bootstrap | serious | V0006 L292 | open | |  |
| A007 | Matches MusicXML 4.0 structure | Compare the phase output and examples with the bootstrap | serious | V0006 L294 | open | |  |
| A008 | Derives `Debug, Clone, PartialEq` | Compare the phase output and examples with the bootstrap | serious | V0006 L295 | open | |  |
