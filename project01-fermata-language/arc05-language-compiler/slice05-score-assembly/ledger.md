# M5 · Measures, parts, score assembly and initial CLI — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `(measure ...)` compiles to IR `Measure` with correct element ordering | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1750 | open | |  |
| S002 | Attributes (key, time, clef) gathered into single block at measure start | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1751 | open | |  |
| S003 | `(part "Name" ...)` compiles to `(Part, ScorePart)` pair | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1752 | open | |  |
| S004 | Part IDs auto-generated as P1, P2, etc. | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1753 | open | |  |
| S005 | `(score ...)` compiles to `ScorePartwise` with part-list | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1754 | open | |  |
| S006 | Title and composer propagate to Work and Identification | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1755 | open | |  |
| S007 | Convenience forms work: bare `(note ...)`, `(measure ...)`, `(part ...)` | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1756 | open | |  |
| S008 | `compile()` produces valid `ScorePartwise` IR | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1757 | open | |  |
| S009 | `compile_to_musicxml()` produces valid MusicXML string | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1758 | open | |  |
| S010 | CLI: `fermata compile input.ferm -o output.xml` works | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1759 | open | |  |
| S011 | CLI: `fermata check input.ferm` validates without emitting | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1760 | open | |  |
| S012 | "Twinkle Twinkle" round-trip test passes | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1761 | open | |  |
| S013 | Multi-part scores compile with matching IDs | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1762 | open | |  |
| S014 | Scores with dynamics, chords, tuplets, grace notes all compile | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1763 | open | |  |
| S015 | All tests pass | Check the stated result against the compiler examples and tests | correctness-grade | V0026 L1764 | open | |  |
