# M2 · Pitch and duration syntax, notes and rests — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | Pitch parsing handles all cases: `c4`, `f#5`, `bb3`, `cn4`, `c+4`, `cx4` | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1161 | open | |  |
| S002 | Duration parsing handles all aliases: `:q`, `:quarter`, `:crotchet`, `:minim` | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1162 | open | |  |
| S003 | Dotted durations work: `:q.`, `:h..` | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1163 | open | |  |
| S004 | Extended durations work: `:512`, `:1024` | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1164 | open | |  |
| S005 | `(note c4 :q)` compiles to valid IR Note | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1165 | open | |  |
| S006 | `(rest :h)` compiles to valid IR Rest Note | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1166 | open | |  |
| S007 | Optional kwargs work: `:voice`, `:staff`, `:stem` | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1167 | open | |  |
| S008 | Articulation/ornament shorthands work: `:staccato`, `:trill` | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1168 | open | |  |
| S009 | All unit and integration tests pass | Check the stated result against the compiler examples and tests | correctness-grade | V0023 L1169 | open | |  |
