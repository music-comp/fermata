# M3 · Chords, tuplets, grace notes, ties and slurs — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `(chord :q c4 e4 g4)` produces 3 notes; 2nd and 3rd have `:chord t` | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1040 | open | |  |
| S002 | Chords support `:arpeggiate up\|down` | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1041 | open | |  |
| S003 | `(tuplet 3:2 ...)` adds time-modification to all child notes | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1042 | open | |  |
| S004 | Tuplet start/stop notations added to first/last notes | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1043 | open | |  |
| S005 | `(grace c4)` produces grace note content | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1044 | open | |  |
| S006 | `(grace c4 :slash)` adds slash attribute | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1045 | open | |  |
| S007 | Slurs support `start`/`stop`/`continue` and number | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1046 | open | |  |
| S008 | All tests pass | Check the stated result against the compiler examples and tests | correctness-grade | V0024 L1047 | open | |  |
