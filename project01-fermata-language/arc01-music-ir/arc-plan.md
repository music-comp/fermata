# Music IR

Map the schema into a typed Rust score in `src/ir/` for both XML directions and the compiler.

The [analysis workflow](artifacts/schema-workflow.md) starts from the W3C schema. Its internal phases 0–5 are analysis steps. The optional test corpus and final discussion are not independently documented here.

## Historical sequence

| Slice | Input | Change or output |
|---|---|---|
| [slice01 · Categorise schema elements and warnings](slice01-schema-triage/slice-plan.md) | MusicXML schemas | fe967ea |
| [slice02 · Map ten element groups to S-expressions](slice02-chunk-mapping/slice-plan.md) | Triage | ce0f98a |
| [slice03 · Review mappings for correctness and Rust viability](slice03-chunk-review/slice-plan.md) | Chunk mappings | 133c79b |
| [slice04 · Reconcile naming, references and coverage across chunks](slice04-ir-assembly/slice-plan.md) | Mappings and reviews | 30c7b6e |
| [slice05 · Implement typed score, part, measure and notation modules](slice05-ir-types/slice-plan.md) | Assembly | 23cd052 |

Triage studied 4.1 while the implementation targets MusicXML 4.0. The assembly report claims tier coverage and lists 27 outstanding questions. The ten reviews are design inputs, not acceptance.

[Arc ledger](ledger.md) · [Diff and date index](../../artifacts/changes.md) · [Project roadmap](../project-plan.md)

## Supporting records

- [schema-workflow](artifacts/schema-workflow.md)

## Version History

2026-12-28 · v1.0 · Part I reconstruction from the retained milestones and change history at `e369143`. No historical gate was adjudicated.
